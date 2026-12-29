//! An element's saved parameter values, named by the definitions the file
//! holds, with a family instance's type values after its own.
//!
//! Each value comes from the element's own native record
//! ([`crate::native_metadata::SavedMetadata`]): its typed parameter sets
//! (`m_pParamValueSet*`), the family parameter slots of its own
//! `FamilyParams` (`FamilyInstance.m_pInstParams`, `FamilySymbol.m_pParams`)
//! that a definition resolves, and the native fields validated as built-in
//! parameters. A parameter is named only by its definition's `m_caption`:
//! a family, shared, project or global parameter. A built-in parameter's
//! negative id is named, given its spec and its group from
//! [`crate::builtin_parameters`]; one the catalog does not know
//! keeps its id and no name.
//!
//! A family instance's list is its own values, then its type's
//! (`m_masterSymbolId`) type parameters it does not hold itself. A wall,
//! floor, ceiling or roof gets its type's the same way, through the field
//! its record names its type in ([`SYSTEM_TYPE_LINKS`]). A family
//! parameter whose definition says it is an instance parameter
//! (`m_instanceParam`) is taken only from the instance: the type's slot for
//! it is the family's default, not the instance's value.
//!
//! Values are as saved, in Revit's internal units (feet, square and cubic
//! feet, radians), not evaluated: a formula's or a reporting parameter's
//! saved value is what is read. Lengths, areas, volumes and angles also get
//! the SI value. A Yes/No value is a boolean. An ElementId value that names a
//! material or a family type also gets that element's name.
//!
//! Revit 2015 to 2027, as [`crate::native_document::extract`] reads them.

use crate::RevitFile;
use crate::graph_value::Fv;
use crate::native_document::{self, Options};
use crate::native_parameter_definitions::Definition;
use anyhow::Result;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Where a parameter is defined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterKind {
    /// Revit's own: a negative BuiltInParameter id, named from
    /// [`crate::builtin_parameters`].
    BuiltIn,
    /// A loaded family's parameter (`ParamElemFamily`).
    Family,
    /// A shared parameter (`ParamElemExternal`).
    Shared,
    /// A global parameter (`ParamElemGlobal`).
    Global,
    /// A project parameter, or any other definition owner.
    Project,
    /// A positive id the file holds no definition for.
    Undefined,
}

/// Whether a value is the element's own or its type's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterLevel {
    Instance,
    Type,
}

/// One saved parameter value of an element.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ElementParameter {
    /// The definition's caption, or a built-in parameter's name; `None` for
    /// an undefined id or a built-in one not in the catalog.
    pub name: Option<String>,
    pub parameter_id: i64,
    /// A built-in parameter's `BuiltInParameter` enum name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builtin: Option<&'static str>,
    pub kind: ParameterKind,
    /// `String`, `Integer`, `Double` or `ElementId`.
    pub storage_type: String,
    pub spec_type_id: Option<String>,
    pub group_type_id: Option<String>,
    /// The parameter group's label, as Revit names its property set
    /// (`Constraints`, `Identity Data`; `Other` for no group); `None` where
    /// not known.
    pub group: Option<String>,
    /// The saved value, in internal units; a Yes/No value as a boolean.
    pub value: Fv,
    pub si_value: Option<f64>,
    pub si_unit: Option<&'static str>,
    /// The name of what an ElementId value names: a material, a family
    /// type, a category, or any element with a name entry (a level, a
    /// phase, a type).
    pub target_name: Option<String>,
    /// The family of the family type an ElementId value names.
    pub target_family: Option<String>,
    /// The value as text with its unit: SI for a length (m), area (m²),
    /// volume (m³) and angle (°), `Yes`/`No`, an enumeration's text, the
    /// name an ElementId names.
    pub display_value: Option<String>,
    pub level: ParameterLevel,
    /// The record the value was read from: the element, or its type.
    pub source_element_id: i64,
    pub source_class: String,
}

/// [`read`]'s result.
#[derive(Debug, Default)]
pub struct ElementParameters {
    /// The requested elements' parameters, by element id.
    pub elements: BTreeMap<u64, Vec<ElementParameter>>,
    /// Family slots that no definition resolves (mostly built-ins, whose
    /// storage type is not known), counted for each element listed: its
    /// own and its type's.
    pub unresolved_family_slots: usize,
    /// Instance parameters a family instance holds no value for, whose
    /// type holds the family's default, counted for each element listed.
    pub instance_parameters_without_value: usize,
    /// For each requested element with a record: its record's class and the
    /// ElementIds its record's own fields that name a type hold (`m_typeId`,
    /// `m_masterSymbolId`, `m_WallAttributesId`, ...).
    pub named_ids: BTreeMap<u64, (String, Vec<i64>)>,
    /// For each requested element with an `ElementHeader`: the design
    /// option it holds (`m_designOptionId`, -1 for the main model), whether
    /// or not its body saves a Design Option parameter.
    pub header_design_options: BTreeMap<u64, i64>,
    /// For each requested element with an `ElementHeader`: its category
    /// (`m_categroryId`, a `BuiltInCategory` or a subcategory's ElementId).
    pub header_categories: BTreeMap<u64, i64>,
    /// With [`read_with_records`]: the objects (class and fields) of each
    /// requested element's record whose root class the caller keeps.
    pub records: BTreeMap<u64, Vec<(String, Fv)>>,
}

impl ElementParameters {
    /// An element's parameters as the JSON entries `rvt-elements` and
    /// Python's `decoded_elements()` list, none for an id not read.
    pub fn json_entries(&self, id: Option<u32>) -> Vec<Value> {
        id.and_then(|id| self.elements.get(&u64::from(id)))
            .into_iter()
            .flatten()
            .filter_map(json_entry)
            .collect()
    }
}

/// `parameter` as the JSON entry `docs/schemas/decoded-elements.schema.json`
/// describes.
pub(crate) fn json_entry(parameter: &ElementParameter) -> Option<Value> {
    let mut value = serde_json::to_value(parameter).ok()?;
    // `scope` names what `level` does, as APS lists instance and
    // type properties.
    let scope = value.get("level").cloned();
    if let (Some(object), Some(scope)) = (value.as_object_mut(), scope) {
        object.insert("scope".into(), scope);
    }
    Some(value)
}

/// What one record contributes.
#[derive(Default)]
struct RecordParameters {
    class_name: String,
    own: Vec<ElementParameter>,
    /// Family parameter ids the record's slots hold that are instance
    /// parameters (on a type: defaults).
    instance_defaults: BTreeSet<i64>,
    unresolved_slots: usize,
    master_symbol: Option<i64>,
    /// The ElementIds the record's own type fields hold.
    named_ids: Vec<i64>,
}

/// The ElementIds held by the fields of `fields` (a record's root object)
/// whose name says they name a type.
fn type_field_ids(fields: &Fv) -> Vec<i64> {
    let Some(fields) = fields.as_object() else {
        return Vec::new();
    };
    fields
        .iter()
        .filter(|(name, _)| {
            let name = name.to_ascii_lowercase();
            name.contains("type") || name.contains("attr") || name.contains("symbol")
        })
        .filter_map(|(_, value)| crate::native_json::identifier_i64(value))
        .filter(|&id| id > 0)
        .collect()
}

/// The system-family element records that name their type, as (element
/// record class, the field naming the type, the type record's class).
pub const SYSTEM_TYPE_LINKS: [(&str, &str, &str); 7] = [
    ("SWall", "m_WallAttributesId", "BasicWallType"),
    ("ArcWall", "m_WallAttributesId", "BasicWallType"),
    ("FaceWall", "m_typeId", "BasicWallType"),
    ("Floor", "m_floorAttributesId", "FloorAttributes"),
    ("Ceiling", "m_ceilingAttributesId", "CompoundCeilingType"),
    ("ProfileRoof", "m_roofAttributesId", "RoofAttributes"),
    ("Roof", "m_roofAttributesId", "RoofAttributes"),
];

/// Read the saved parameters of `ids` (ElemTable element ids). Elements
/// with no native record, or whose record does not decode, get none, as
/// does every element of a file from before Revit 2015.
pub fn read(file: &mut RevitFile, ids: &BTreeSet<u64>) -> Result<ElementParameters> {
    read_defined(file, ids, None)
}

/// [`read`], reading nothing where `filter` accepts the name of none of the
/// file's parameter definitions ([`native_document::Options::definition_filter`]).
pub fn read_defined(
    file: &mut RevitFile,
    ids: &BTreeSet<u64>,
    filter: Option<fn(&str) -> bool>,
) -> Result<ElementParameters> {
    read_selected(file, ids, filter, Types::Named, false, None)
}

/// [`read`], also keeping in [`ElementParameters::records`] the objects of
/// each requested element's record whose root class `keep` accepts.
pub fn read_with_records(
    file: &mut RevitFile,
    ids: &BTreeSet<u64>,
    keep: fn(&str) -> bool,
) -> Result<ElementParameters> {
    read_selected(file, ids, None, Types::Named, false, Some(keep))
}

/// The values of the parameters of `ids` whose definitions' captions
/// `accepts`, for a reader that uses nothing else: with their level, a
/// family instance's own first, and a type's after them where `inherits`
/// accepts the caption. `unresolved_family_slots` and
/// `instance_parameters_without_value` are not filled, nor `target_name` and
/// `target_family`, and an element may list parameters of other captions or
/// none at all.
///
/// A record is read only if it holds the id of a definition `accepts`
/// ([`native_document::Options::filtered_parameters_only`]), and the types
/// the elements name only if a definition `inherits` accepts: otherwise no
/// type value can be one the reader uses. On a Revit 2015 to 2023 file those
/// records, and the types, were most of the read.
pub fn read_property_values(
    file: &mut RevitFile,
    ids: &BTreeSet<u64>,
    accepts: fn(&str) -> bool,
    inherits: fn(&str) -> bool,
) -> Result<ElementParameters> {
    if !native_document::NATIVE_RELEASES.contains(&file.layout_release()?) || ids.is_empty() {
        return Ok(ElementParameters::default());
    }
    let options = Options {
        releases: native_document::NATIVE_RELEASES,
        definition_filter: Some(accepts),
        ..Default::default()
    };
    let inherited = native_document::definition_captions(file, &options, accepts)?
        .iter()
        .any(|caption| inherits(caption));
    if inherited {
        // A type's value can be one the reader uses: every record whose
        // value it may take is read.
        return read_selected(file, ids, Some(accepts), Types::Values, false, None);
    }
    read_selected(file, ids, Some(accepts), Types::None, true, None)
}

/// [`read_defined`] reading the records of `ids` alone: no type, family or
/// material record is selected, so an element gets no type value and an
/// ElementId value no target name. For elements with no type, such as Levels.
pub fn read_own_defined(
    file: &mut RevitFile,
    ids: &BTreeSet<u64>,
    filter: Option<fn(&str) -> bool>,
) -> Result<ElementParameters> {
    read_selected(file, ids, filter, Types::None, false, None)
}

/// Which records besides those of the selected ids a read selects by class.
enum Types {
    /// Types, for their values, and families and materials, which name
    /// ElementId values.
    Named,
    /// Types, for their values.
    Values,
    /// None.
    None,
}

fn read_selected(
    file: &mut RevitFile,
    ids: &BTreeSet<u64>,
    filter: Option<fn(&str) -> bool>,
    types: Types,
    filtered_only: bool,
    keep: Option<fn(&str) -> bool>,
) -> Result<ElementParameters> {
    if !native_document::NATIVE_RELEASES.contains(&file.layout_release()?) || ids.is_empty() {
        return Ok(ElementParameters::default());
    }
    let naming: &[&str] = match types {
        Types::Named => &["Family", "MaterialElem"],
        Types::Values | Types::None => &[],
    };
    // A values read takes its types from what its elements name, after them.
    let selected_classes = match types {
        Types::None | Types::Values => BTreeSet::new(),
        Types::Named => std::iter::once("FamilySymbol")
            .chain(naming.iter().copied())
            .chain(SYSTEM_TYPE_LINKS.iter().map(|link| link.2))
            .map(String::from)
            .collect(),
    };
    let options = Options {
        selected_ids: ids.clone(),
        selected_classes,
        releases: native_document::NATIVE_RELEASES,
        definition_filter: filter,
        // Channel 101 for each element's `ElementHeader`, which holds its
        // design option (`DESIGN_OPTION_ID`).
        channels: BTreeSet::from([101, 102]),
        filtered_parameters_only: filtered_only,
        ..Default::default()
    };
    let mut records: BTreeMap<i64, RecordParameters> = BTreeMap::new();
    let mut header_options: BTreeMap<i64, Fv> = BTreeMap::new();
    let mut header_categories: BTreeMap<u64, i64> = BTreeMap::new();
    let mut kept_records: BTreeMap<u64, Vec<(String, Fv)>> = BTreeMap::new();
    let mut materials: BTreeMap<i64, String> = BTreeMap::new();
    let mut families: BTreeMap<i64, String> = BTreeMap::new();
    let mut symbols: BTreeMap<i64, (Option<i64>, String)> = BTreeMap::new();
    // `records` is passed in, so the types its elements name can be read
    // from it between the two extractions.
    let mut visit =
        |records: &mut BTreeMap<i64, RecordParameters>, record: native_document::Record| {
            let Ok(id) = i64::try_from(record.identity.element_id) else {
                return Ok(());
            };
            if record.channel == 101 {
                let header = record
                    .graph
                    .as_ref()
                    .and_then(|graph| graph.objects.first())
                    .filter(|header| header.class_name == "ElementHeader");
                let field = |name: &str| {
                    header
                        .and_then(|header| header.fields.get(name))
                        .and_then(|value| crate::native_metadata::identifier(value).ok())
                };
                if let Some(option) = field("m_designOptionId") {
                    header_options.insert(id, Fv::from_i64(option));
                }
                // The field's name as the file's schema spells it.
                if let Some(category) = field("m_categroryId") {
                    header_categories.insert(record.identity.element_id, category);
                }
                return Ok(());
            }
            if let (Some(keep), Some(graph)) = (keep, &record.graph) {
                if ids.contains(&record.identity.element_id)
                    && graph
                        .objects
                        .first()
                        .is_some_and(|root| keep(&root.class_name))
                {
                    kept_records.insert(
                        record.identity.element_id,
                        graph
                            .objects
                            .iter()
                            .map(|o| (o.class_name.clone(), o.fields.clone()))
                            .collect(),
                    );
                }
            }
            let (Some(graph), Some(metadata)) = (&record.graph, &record.saved_metadata) else {
                return Ok(());
            };
            let root = &graph.objects[0];
            let string_field = |class: &str, field: &str| {
                graph
                    .objects
                    .iter()
                    .find(|object| object.class_name == class)
                    .and_then(|object| object.fields.get(field))
                    .and_then(Fv::as_str)
                    .map(str::to_string)
            };
            match root.class_name.as_str() {
                "MaterialElem" => {
                    if let Some(name) = string_field("Material", "m_name") {
                        materials.insert(id, name);
                    }
                }
                "Family" => {
                    if let Some(name) = string_field("Family", "m_name") {
                        families.insert(id, name);
                    }
                }
                "FamilySymbol" => {
                    let family = root
                        .fields
                        .get("m_familyId")
                        .and_then(|value| crate::native_metadata::identifier(value).ok());
                    if let Some(name) = string_field("SymbolInfo", "m_name") {
                        symbols.insert(id, (family, name));
                    }
                }
                _ => {}
            }
            let is_type = root.class_name == "FamilySymbol"
                || SYSTEM_TYPE_LINKS
                    .iter()
                    .any(|link| link.2 == root.class_name);
            if !ids.contains(&record.identity.element_id) && !is_type {
                return Ok(());
            }
            let definitions: BTreeMap<i64, &Definition> = metadata
                .parameter_definitions
                .iter()
                .map(|definition| (definition.parameter_id, definition))
                .collect();
            let class_name = root.class_name.clone();
            let entry = |parameter_id: i64, storage_type: &str, raw: &Fv| {
                parameter(
                    parameter_id,
                    storage_type,
                    raw,
                    definitions.get(&parameter_id).copied(),
                    id,
                    &class_name,
                )
            };
            let mut own = Vec::new();
            for set in &metadata.parameter_sets {
                for value in &set.parameters {
                    own.push(entry(
                        value.serialized_parameter_id,
                        &value.storage_type,
                        &value.raw_value,
                    ));
                }
            }
            let mut instance_defaults = BTreeSet::new();
            for value in &metadata.resolved_family_parameters {
                let is_instance = definitions
                    .get(&value.parameter_id)
                    .and_then(|definition| definition.owner_fields.get("m_instanceParam"))
                    .and_then(Fv::as_bool)
                    == Some(true);
                if is_instance {
                    instance_defaults.insert(value.parameter_id);
                }
                own.push(entry(
                    value.parameter_id,
                    &value.storage_type,
                    &value.raw_value,
                ));
            }
            for value in &metadata.raw_field_parameters {
                own.push(entry(
                    value.parameter_id,
                    &value.storage_type,
                    &value.raw_value,
                ));
            }
            // One value per parameter: the first source read keeps it.
            let mut seen = BTreeSet::new();
            own.retain(|value| seen.insert(value.parameter_id));
            // The owner's own FamilyParams, as `project_with_definitions` picks
            // it; a Family record's graph also holds its types' slots.
            let owner_object = match class_name.as_str() {
                "FamilySymbol" => Some("m_pParams"),
                "FamilyInstance" => Some("m_pInstParams"),
                _ => None,
            }
            .and_then(|field| root.fields.get(field))
            .and_then(|pointer| pointer["offset"].as_u64())
            .and_then(|offset| {
                graph.edges.iter().find(|edge| {
                    edge.source_object_index == 0 && edge.pointer_offset as u64 == offset
                })
            })
            .map(|edge| edge.target_object_index);
            let owner_slots = metadata
                .family_parameter_slots
                .iter()
                .filter(|slot| Some(slot.source_object) == owner_object)
                .count();
            records.insert(
                id,
                RecordParameters {
                    class_name: class_name.clone(),
                    own,
                    instance_defaults,
                    unresolved_slots: owner_slots
                        .saturating_sub(metadata.resolved_family_parameters.len()),
                    named_ids: type_field_ids(&root.fields),
                    master_symbol: std::iter::once(("FamilyInstance", "m_masterSymbolId"))
                        .chain(SYSTEM_TYPE_LINKS.iter().map(|link| (link.0, link.1)))
                        .find(|link| link.0 == class_name)
                        .and_then(|link| root.fields.get(link.1))
                        .and_then(|value| crate::native_metadata::identifier(value).ok()),
                },
            );
            Ok(())
        };
    native_document::extract(file, &options, |record| visit(&mut records, record))?;
    if let Types::Values = types {
        // Only the types the elements name give them values: reading every
        // FamilySymbol and system type was most of this read on a Revit 2015
        // to 2023 sample. A type record of no type class is skipped
        // by `visit`, as the class selection skipped it.
        let named: BTreeSet<u64> = records
            .values()
            .filter_map(|record| u64::try_from(record.master_symbol?).ok())
            .filter(|id| !ids.contains(id))
            .collect();
        if !named.is_empty() {
            let options = Options {
                selected_ids: named,
                ..options
            };
            native_document::extract(file, &options, |record| visit(&mut records, record))?;
        }
    }
    // Revit's Design Option is the ElementHeader's, not the body's saved
    // `m_designOptionId` (-4 on many elements, in an option or not: see
    // `native_metadata::DESIGN_OPTION_ID`). Without a header it is left out.
    for (id, record) in &mut records {
        record.own.retain_mut(|value| {
            if value.parameter_id != crate::native_metadata::DESIGN_OPTION_ID {
                return true;
            }
            match header_options.get(id) {
                Some(option) => {
                    value.value = option.clone();
                    true
                }
                None => false,
            }
        });
    }
    // Any other element an ElementId value names, by its name entry, and a
    // category by the name Revit shows.
    let names = file.memoised_element_names();
    let mut result = ElementParameters {
        header_categories: header_categories
            .into_iter()
            .filter(|(id, _)| ids.contains(id))
            .collect(),
        records: kept_records,
        ..Default::default()
    };
    for (&id, option) in &header_options {
        if let (Ok(id), Some(option)) = (u64::try_from(id), option.as_i64()) {
            if ids.contains(&id) {
                result.header_design_options.insert(id, option);
            }
        }
    }
    for &element_id in ids {
        let Some(record) = i64::try_from(element_id)
            .ok()
            .and_then(|id| records.get(&id))
        else {
            continue;
        };
        let mut values = record.own.clone();
        let named = (record.class_name.clone(), record.named_ids.clone());
        result.named_ids.insert(element_id, named);
        result.unresolved_family_slots += record.unresolved_slots;
        if let Some(symbol) = record.master_symbol.and_then(|id| records.get(&id)) {
            result.unresolved_family_slots += symbol.unresolved_slots;
            let held: BTreeSet<i64> = values.iter().map(|value| value.parameter_id).collect();
            for value in &symbol.own {
                if held.contains(&value.parameter_id) {
                    continue;
                }
                if symbol.instance_defaults.contains(&value.parameter_id) {
                    result.instance_parameters_without_value += 1;
                    continue;
                }
                let mut value = value.clone();
                value.level = ParameterLevel::Type;
                values.push(value);
            }
        }
        if record.class_name == "FamilySymbol" {
            for value in &mut values {
                value.level = ParameterLevel::Type;
            }
        }
        for value in &mut values {
            let Some(target) = value
                .value
                .as_i64()
                .filter(|_| value.storage_type == "ElementId")
            else {
                continue;
            };
            if let Some(name) = materials.get(&target) {
                value.target_name = Some(name.clone());
            } else if let Some((family, name)) = symbols.get(&target) {
                value.target_name = Some(name.clone());
                value.target_family = family.and_then(|family| families.get(&family)).cloned();
            } else if target < -1 {
                value.target_name =
                    crate::builtin_parameters::category_name(target).map(str::to_string);
            } else if let Some(entry) = u32::try_from(target)
                .ok()
                .and_then(|target| names.entries.get(&target))
            {
                value.target_name = Some(entry.name.clone());
            }
        }
        for value in &mut values {
            value.display_value = display_value(value);
        }
        result.elements.insert(element_id, values);
    }
    Ok(result)
}

pub(crate) fn parameter(
    parameter_id: i64,
    storage_type: &str,
    raw: &Fv,
    definition: Option<&Definition>,
    source_element_id: i64,
    source_class: &str,
) -> ElementParameter {
    let kind = match definition.map(|definition| definition.owner_class.as_str()) {
        _ if parameter_id < 0 => ParameterKind::BuiltIn,
        None => ParameterKind::Undefined,
        Some("ParamElemFamily") => ParameterKind::Family,
        Some("ParamElemExternal") => ParameterKind::Shared,
        Some("ParamElemGlobal") => ParameterKind::Global,
        Some(_) => ParameterKind::Project,
    };
    // A built-in parameter's spec only where the catalog saw the storage
    // type the file saves.
    let builtin = (kind == ParameterKind::BuiltIn)
        .then(|| crate::builtin_parameters::parameter(parameter_id))
        .flatten();
    let builtin_spec = builtin
        .filter(|b| b.storage_type.is_empty() || b.storage_type == storage_type)
        .map(|b| b.spec_type_id)
        .filter(|spec| !spec.is_empty())
        .map(str::to_string);
    let spec = definition
        .and_then(|definition| definition.spec_type_id.clone())
        .or(builtin_spec);
    let value = match (spec.as_deref(), raw.as_i64()) {
        (Some(spec), Some(n)) if spec.starts_with("autodesk.spec:spec.bool-") => Fv::Bool(n != 0),
        _ => raw.clone(),
    };
    let (si_value, si_unit) = match (spec.as_deref(), raw.as_f64()) {
        (Some(spec), Some(n)) if storage_type == "Double" => si(spec, n),
        _ => (None, None),
    };
    let group_type_id = definition
        .and_then(|definition| definition.group_type_id.clone())
        .filter(|group| !group.is_empty());
    let group = match (definition, builtin) {
        (Some(_), _) => crate::ifc::revit_property_sets::group_label(group_type_id.as_deref())
            .map(str::to_string),
        (None, Some(b)) if !b.group.is_empty() => Some(b.group.to_string()),
        _ => None,
    };
    ElementParameter {
        name: definition
            .map(|definition| definition.caption.clone())
            .or_else(|| builtin.map(|b| b.name.to_string())),
        parameter_id,
        builtin: builtin.map(|b| b.enum_name).filter(|n| !n.is_empty()),
        kind,
        storage_type: storage_type.to_string(),
        spec_type_id: spec,
        group_type_id,
        group,
        value,
        si_value,
        si_unit,
        target_name: None,
        target_family: None,
        display_value: None,
        level: ParameterLevel::Instance,
        source_element_id,
        source_class: source_class.to_string(),
    }
}

/// `parameter`'s value as text with its unit (see
/// [`ElementParameter::display_value`]); `None` for a measure in a unit not
/// converted.
pub fn display_value(parameter: &ElementParameter) -> Option<String> {
    if let Fv::Bool(b) = parameter.value {
        return Some(if b { "Yes" } else { "No" }.into());
    }
    match parameter.storage_type.as_str() {
        "String" => parameter.value.as_str().map(str::to_string),
        "Integer" => {
            let n = parameter.value.as_i64()?;
            Some(
                crate::builtin_parameters::enum_text(parameter.parameter_id, n)
                    .map_or_else(|| n.to_string(), str::to_string),
            )
        }
        "Double" => match (parameter.si_value, parameter.si_unit) {
            (Some(v), Some("rad")) => Some(format!("{}°", trimmed(v.to_degrees(), 2))),
            (Some(v), Some(unit)) => Some(format!(
                "{} {}",
                trimmed(v, 3),
                match unit {
                    "m2" => "m²",
                    "m3" => "m³",
                    other => other,
                }
            )),
            _ if parameter
                .spec_type_id
                .as_deref()
                .is_none_or(|spec| spec.starts_with("autodesk.spec.aec:number-")) =>
            {
                parameter.value.as_f64().map(|v| trimmed(v, 6))
            }
            _ => None,
        },
        "ElementId" => match (&parameter.target_name, &parameter.target_family) {
            (Some(name), Some(family)) if family != name => Some(format!("{family} : {name}")),
            (Some(name), _) => Some(name.clone()),
            _ => parameter.value.as_i64().map(|id| id.to_string()),
        },
        _ => None,
    }
}

/// `v` with at most `decimals` decimals, trailing zeros dropped.
fn trimmed(v: f64, decimals: usize) -> String {
    let text = format!("{v:.decimals$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    };
    if text == "-0" { "0".into() } else { text }
}

/// A value in Revit's internal units as SI, for the specs whose internal
/// unit is fixed: feet, square feet, cubic feet and radians.
fn si(spec: &str, value: f64) -> (Option<f64>, Option<&'static str>) {
    const FOOT: f64 = 0.3048;
    let Some(kind) = spec
        .strip_prefix("autodesk.spec.aec:")
        .and_then(|rest| rest.split('-').next())
    else {
        return (None, None);
    };
    match kind {
        "length" => (Some(value * FOOT), Some("m")),
        "area" => (Some(value * FOOT * FOOT), Some("m2")),
        "volume" => (Some(value * FOOT * FOOT * FOOT), Some("m3")),
        "angle" => (Some(value), Some("rad")),
        _ => (None, None),
    }
}

#[cfg(test)]
mod parameter_name_tests {
    use super::*;

    #[test]
    fn built_in_parameters_are_named_with_spec_group_and_display() {
        let p = parameter(
            -1_001_105,
            "Double",
            &Fv::from_value(&serde_json::json!(10.0)),
            None,
            1,
            "SWall",
        );
        assert_eq!(p.name.as_deref(), Some("Unconnected Height"));
        assert_eq!(p.builtin, Some("WALL_USER_HEIGHT_PARAM"));
        assert_eq!(p.group.as_deref(), Some("Constraints"));
        assert_eq!(p.si_unit, Some("m"));
        assert_eq!(display_value(&p).as_deref(), Some("3.048 m"));
        // A storage type other than the catalog's takes no spec.
        let p = parameter(
            -1_001_105,
            "Integer",
            &Fv::from_value(&serde_json::json!(3)),
            None,
            1,
            "SWall",
        );
        assert_eq!(p.spec_type_id, None);
        assert_eq!(trimmed(-0.0001, 3), "0");
    }
}
