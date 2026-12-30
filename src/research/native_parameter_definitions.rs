//! Parameter definitions recovered through native owner-to-definition edges.
//! Registry scope is one document/content namespace. Captions never identify a
//! parameter, and unknown definition classes never select a family value slot.
use crate::graph_value::Fv;
use crate::native_metadata::{FamilyParameterSlots, identifier};
use crate::native_parameters::ObjectGraph;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Definition {
    pub parameter_id: i64,
    pub source_object: usize,
    pub definition_class: String,
    pub owner_class: String,
    pub caption: String,
    pub type_id: Option<String>,
    pub spec_type_id: Option<String>,
    pub group_type_id: Option<String>,
    pub spec_evidence: &'static str,
    pub unit_type_id: Option<String>,
    pub unit_format_fields: Option<Fv>,
    pub unit_resolution: String,
    pub shared_guid: Option<String>,
    pub is_shared: Option<bool>,
    pub storage_type: Option<String>,
    pub storage_evidence: &'static str,
    pub definition_fields: Fv,
    pub owner_fields: BTreeMap<String, Fv>,
}

/// Return None for records that do not own a definition. Missing or ambiguous
/// graph edges and mismatching IDs are errors, not caption-based fallbacks.
pub fn project(graph: &ObjectGraph) -> Result<Option<Definition>> {
    let root = graph
        .objects
        .first()
        .ok_or_else(|| anyhow::anyhow!("empty native graph"))?;
    let Some(pointer) = root.fields.get("m_pParamDef") else {
        return Ok(None);
    };
    if pointer["pointer_token"].as_u64() == Some(0) {
        return Ok(None);
    }
    let offset = pointer["offset"]
        .as_u64()
        .ok_or_else(|| anyhow::anyhow!("definition pointer offset absent"))?
        as usize;
    let edges: Vec<_> = graph
        .edges
        .iter()
        .filter(|e| e.source_object_index == 0 && e.pointer_offset == offset)
        .collect();
    ensure!(
        edges.len() == 1,
        "definition pointer must have exactly one edge"
    );
    let source_object = edges[0].target_object_index;
    let definition = graph
        .objects
        .get(source_object)
        .ok_or_else(|| anyhow::anyhow!("definition edge outside graph"))?;
    let parameter_id = identifier(&root.fields["m_id"])?;
    ensure!(
        identifier(&definition.fields["m_paramElemId"])? == parameter_id,
        "definition owner ID mismatch"
    );
    let caption = definition.fields["m_caption"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("definition caption absent"))?
        .to_owned();
    let type_id = |name: &str| -> Result<Option<String>> {
        definition
            .fields
            .get(name)
            .map(|v| {
                v["m_typeId"]
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| anyhow::anyhow!("invalid definition {name}"))
            })
            .transpose()
    };
    // Exact concrete classes, not inheritance: MaterialBrowse derives from
    // ParamDefString but its value is an ElementId. A FamType parameter's
    // value is the ElementId of a family type of its `m_categoryId`.
    let storage = match definition.class_name.as_str() {
        "ParamDefString" => Some("String"),
        "ParamDefValue" => Some("Double"),
        "ParamDefInt" | "ParamDefYesNo" => Some("Integer"),
        "ParamDefMaterialBrowse" | "ParamDefFamType" => Some("ElementId"),
        _ => None,
    };
    let saved_spec = type_id("m_specTypeId")?;
    let class_spec = match definition.class_name.as_str() {
        "ParamDefString" => Some("autodesk.spec:spec.string-2.0.0"),
        "ParamDefInt" => Some("autodesk.spec:spec.int64-2.0.0"),
        "ParamDefYesNo" => Some("autodesk.spec:spec.bool-1.0.0"),
        "ParamDefMaterialBrowse" => Some("autodesk.spec.aec:material-1.0.0"),
        _ => None,
    };
    if let (Some(saved), Some(expected)) = (&saved_spec, class_spec) {
        ensure!(
            saved == expected,
            "definition class and serialized specification disagree"
        );
    }
    let spec_evidence = if saved_spec.is_some() {
        "serialized_spec_type_id"
    } else if class_spec.is_some() {
        "validated_concrete_definition_class"
    } else {
        "unresolved"
    };
    let spec_type_id = saved_spec.or_else(|| class_spec.map(str::to_owned));
    let shared_guid = root
        .fields
        .get("m_externalParamKey")
        .map(|v| {
            let bytes = v["m_guidValue"]["m_guid"]["guid_bytes"]
                .as_array()
                .ok_or_else(|| anyhow::anyhow!("shared GUID bytes absent"))?;
            ensure!(bytes.len() == 16, "shared GUID length invalid");
            let mut b = [0u8; 16];
            for (i, v) in bytes.iter().enumerate() {
                b[i] = u8::try_from(
                    v.as_u64()
                        .ok_or_else(|| anyhow::anyhow!("invalid GUID byte"))?,
                )?;
            }
            Ok::<_, anyhow::Error>(crate::native_extensible_storage::guid_string(b))
        })
        .transpose()?;
    let owner_fields = [
        "m_bindingIds",
        "m_instanceParam",
        "m_famId",
        "m_description",
        "m_userModifiable",
        "m_hideWhenNoValue",
    ]
    .into_iter()
    .filter_map(|name| root.fields.get(name).map(|v| (name.to_owned(), v.clone())))
    .collect();
    Ok(Some(Definition {
        parameter_id,
        source_object,
        definition_class: definition.class_name.clone(),
        owner_class: root.class_name.clone(),
        caption,
        type_id: type_id("m_typeId")?,
        spec_type_id,
        spec_evidence,
        unit_type_id: None,
        unit_format_fields: None,
        unit_resolution: if matches!(storage, Some("String" | "Integer" | "ElementId")) {
            "not_applicable"
        } else {
            "unresolved"
        }
        .into(),
        group_type_id: type_id("m_groupTypeId")?,
        shared_guid,
        is_shared: match root.class_name.as_str() {
            "ParamElemExternal" => Some(true),
            "ParamElemFamily" => Some(false),
            _ => None,
        },
        storage_type: storage.map(str::to_owned),
        storage_evidence: if storage.is_some() {
            "validated_concrete_definition_class"
        } else {
            "unsupported_definition_class"
        },
        definition_fields: definition.fields.clone(),
        owner_fields,
    }))
}

/// Built-in length parameters read from a family type's own slots
/// (`FamilySymbol.m_pParams`) with no definition record, in feet. Every
/// field of a built-in's slot is filled, so the field is the one whose value
/// Revit's own export shows: a door's or window's type Width (-1001301) and
/// Height (-1001300) are also the Revit API's on every door and window type
/// slot of the tiny reference models (fixtures-tiny-1, Revit 2018 to 2027);
/// the others are matched against Revit's IFC export of public samples with
/// Revit property sets. A slot flagged as an instance parameter holds the
/// family's default, not the type's value, and is not read. The Offset Width
/// and Offset Height slots (-1114211, -1114212) are not listed: read this way
/// their values are mostly not those Revit's export writes.
pub const FAMILY_SLOT_LENGTHS: &[i64] = &[
    -1_001_301, -1_001_300, -1_001_302, -1_001_304, -1_001_305, -1_001_306, -1_001_320, -1_005_193,
    -1_010_003, -1_150_126, -1_150_130, -1_154_647,
];
/// [`FAMILY_SLOT_LENGTHS`]'s rule for the built-ins whose slot holds another
/// real: a number or an angle.
pub const FAMILY_SLOT_NUMBERS: &[i64] =
    &[-1_005_432, -1_005_433, -1_010_505, -1_140_252, -1_150_107];
/// [`FAMILY_SLOT_LENGTHS`]'s rule for the built-ins whose slot holds a text.
pub const FAMILY_SLOT_TEXTS: &[i64] = &[
    -1_001_206, -1_002_500, -1_005_195, -1_005_198, -1_010_103, -1_010_105, -1_010_500, -1_010_501,
    -1_140_034,
];

/// Each (category, binding kind)'s matching binding keys, or the message
/// their match fails with.
type SealedBindings = BTreeMap<(i64, i64), std::result::Result<Vec<i64>, String>>;

#[derive(Debug, Default, Serialize)]
pub struct Registry {
    pub definitions: BTreeMap<i64, Definition>,
    pub unit_formats: BTreeMap<String, Fv>,
    pub builtin_definitions: BTreeMap<i64, BuiltinDefinition>,
    pub builtin_catalog_provenance: Option<Fv>,
    pub bindings: BTreeMap<i64, Binding>,
    pub family_categories: BTreeMap<i64, i64>,
    pub symbol_families: BTreeMap<i64, i64>,
    /// Each (category, binding kind)'s matching bindings, by key, or the
    /// message the match fails with, made once the registry is complete
    /// ([`Registry::seal_bindings`]): every record of a category matched
    /// every binding again and rebuilt each definition's backlinks, records ×
    /// bindings × backlinks.
    #[serde(skip)]
    sealed: Option<SealedBindings>,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Binding {
    pub binding_id: i64,
    pub parameter_id: i64,
    pub category_id: i64,
    pub elem_or_symbol: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltinDefinition {
    pub parameter_id: i64,
    pub caption: String,
    pub storage_type: String,
    pub spec_type_id: String,
    pub group_type_id: String,
    pub is_shared: bool,
    #[serde(default)]
    pub unit_type_id: Option<String>,
    #[serde(default)]
    pub unit_format_fields: Option<Fv>,
    #[serde(default)]
    pub unit_resolution: String,
    #[serde(default)]
    pub definition_evidence: String,
    #[serde(default)]
    pub caption_locale: String,
}
/// The fields of a `Family` graph that [`Registry::ingest_binding_context`]
/// reads, with `m_id`, which the check of a record against its identity reads.
pub const FAMILY_BINDING_FIELDS: &[&str] = &["m_id", "m_categoryId"];
/// [`FAMILY_BINDING_FIELDS`] for a `FamilySymbol` graph.
pub const SYMBOL_BINDING_FIELDS: &[&str] = &["m_id", "m_familyId"];

/// The fields of a record of `class` that the definitions pass builds
/// ([`crate::native_document::Options::graph_fields`]): the two lists above for
/// a `Family` and a `FamilySymbol`, whose graphs the pass reads only through
/// [`Registry::ingest_binding_context`]; `None` for every other class, which
/// is built whole.
pub fn binding_context_fields(class: &str) -> Option<&'static [&'static str]> {
    match class {
        "Family" => Some(FAMILY_BINDING_FIELDS),
        "FamilySymbol" => Some(SYMBOL_BINDING_FIELDS),
        _ => None,
    }
}

impl Registry {
    /// Retain only the native links needed to resolve category bindings. All IDs
    /// must come from the same current document namespace as the definitions.
    ///
    /// The definitions pass builds only [`FAMILY_BINDING_FIELDS`] of a `Family`
    /// graph and [`SYMBOL_BINDING_FIELDS`] of a `FamilySymbol` graph,
    /// and this is the only reader of either: a field read here must be added
    /// to the list, or it reads as absent.
    pub fn ingest_binding_context(&mut self, graph: &ObjectGraph) -> Result<()> {
        // What the seal matched may change: a later match reads afresh.
        self.sealed = None;
        let root = graph
            .objects
            .first()
            .ok_or_else(|| anyhow::anyhow!("empty binding context"))?;
        let id = identifier(&root.fields["m_id"])?;
        match root.class_name.as_str() {
            "ParamBinding" => {
                let binding = Binding {
                    binding_id: id,
                    parameter_id: identifier(&root.fields["m_paramId"])?,
                    category_id: identifier(&root.fields["m_categoryId"])?,
                    elem_or_symbol: identifier(&root.fields["m_elemOrSymbol"])?,
                };
                ensure!(
                    self.bindings
                        .get(&id)
                        .is_none_or(|previous| previous == &binding),
                    "conflicting parameter bindings"
                );
                self.bindings.insert(id, binding);
            }
            "Family" => {
                let category = identifier(&root.fields["m_categoryId"])?;
                ensure!(
                    self.family_categories
                        .get(&id)
                        .is_none_or(|previous| *previous == category),
                    "conflicting family categories"
                );
                self.family_categories.insert(id, category);
            }
            "FamilySymbol" => {
                let family = identifier(&root.fields["m_familyId"])?;
                ensure!(
                    self.symbol_families
                        .get(&id)
                        .is_none_or(|previous| *previous == family),
                    "conflicting symbol family references"
                );
                self.symbol_families.insert(id, family);
            }
            _ => anyhow::bail!("unsupported parameter binding context class"),
        }
        Ok(())
    }
    pub fn matching_bindings(&self, graph: &ObjectGraph) -> Result<Vec<&Binding>> {
        let root = graph
            .objects
            .first()
            .ok_or_else(|| anyhow::anyhow!("empty binding owner"))?;
        let (family, kind) = match root.class_name.as_str() {
            "FamilySymbol" => (identifier(&root.fields["m_familyId"])?, 2),
            "FamilyInstance" => {
                let symbol = identifier(&root.fields["m_masterSymbolId"])?;
                let Some(family) = self.symbol_families.get(&symbol) else {
                    return Ok(Vec::new());
                };
                (*family, 1)
            }
            _ => return Ok(Vec::new()),
        };
        let Some(&category) = self.family_categories.get(&family) else {
            return Ok(Vec::new());
        };
        match &self.sealed {
            Some(sealed) => match sealed.get(&(category, kind)) {
                Some(Ok(keys)) => Ok(keys.iter().map(|key| &self.bindings[key]).collect()),
                Some(Err(message)) => Err(anyhow::anyhow!("{message}")),
                None => Ok(Vec::new()),
            },
            None => Ok(self
                .bindings_matching(category, kind)?
                .into_iter()
                .map(|key| &self.bindings[&key])
                .collect()),
        }
    }
    /// Seal the registry once every definition and binding is in: each
    /// (category, kind) a binding names is matched once, and
    /// [`Registry::matching_bindings`] reads the answer.
    pub fn seal_bindings(&mut self) {
        let kinds: BTreeSet<(i64, i64)> = self
            .bindings
            .values()
            .map(|b| (b.category_id, b.elem_or_symbol))
            .collect();
        let sealed = kinds
            .into_iter()
            .map(|(category, kind)| {
                let found = self
                    .bindings_matching(category, kind)
                    .map_err(|error| error.to_string());
                ((category, kind), found)
            })
            .collect();
        self.sealed = Some(sealed);
    }
    /// The keys of the bindings of `category` and `kind`, each checked
    /// against its definition's backlinks, in key order.
    fn bindings_matching(&self, category: i64, kind: i64) -> Result<Vec<i64>> {
        let mut result = Vec::new();
        for (key, binding) in self
            .bindings
            .iter()
            .filter(|(_, b)| b.category_id == category && b.elem_or_symbol == kind)
        {
            let Some(definition) = self.definitions.get(&binding.parameter_id) else {
                continue;
            };
            let Some(ids) = definition
                .owner_fields
                .get("m_bindingIds")
                .and_then(Fv::as_array)
            else {
                continue;
            };
            let backlinks = ids.iter().map(identifier).collect::<Result<Vec<_>>>()?;
            ensure!(
                backlinks.contains(&binding.binding_id),
                "parameter binding lacks definition backlink"
            );
            result.push(*key);
        }
        Ok(result)
    }
    /// Enable independently witnessed built-in schema facts only for the exact
    /// qualified schema. Captions are catalog English, not file-localized text.
    pub fn enable_builtin_catalog(&mut self, _schema_sha256: &str) -> Result<()> {
        // built-in definition catalog is not shipped: its provenance
        // (bytes of a named file, not a running Revit) is not established.
        // Without it no built-in definition is enabled, as for any schema the
        // catalog did not qualify.
        Ok(())
    }
    /// Ingest project display units from the current UnitsElem. Values themselves
    /// remain in native internal units; this never numerically converts them.
    pub fn ingest_units(&mut self, graph: &ObjectGraph) -> Result<()> {
        let root = graph
            .objects
            .first()
            .ok_or_else(|| anyhow::anyhow!("empty units graph"))?;
        ensure!(
            root.class_name == "UnitsElem",
            "unit registry requires UnitsElem"
        );
        let pairs = root.fields["m_units"]["m_formatOptionsMap"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("native unit format map absent"))?;
        let mut formats = BTreeMap::new();
        for pair in pairs {
            let spec = pair["first"]["m_typeId"]
                .as_str()
                .ok_or_else(|| anyhow::anyhow!("native unit specification absent"))?;
            let format = pair
                .get("second")
                .ok_or_else(|| anyhow::anyhow!("native unit format absent"))?;
            ensure!(
                format["m_unitTypeId"]["m_typeId"].is_string(),
                "native display unit type absent"
            );
            ensure!(
                formats.insert(spec.to_owned(), format.clone()).is_none(),
                "duplicate native unit specification"
            );
        }
        ensure!(
            self.unit_formats.is_empty() || self.unit_formats == formats,
            "conflicting native unit registries"
        );
        // A second registry equal to the first changes nothing: a definition
        // inserted since was enriched against the same formats (`insert`), and
        // the built-in ones join after the walk. Enriching every definition
        // again for each `UnitsElem` record was records × definitions.
        if self.unit_formats == formats {
            return Ok(());
        }
        self.unit_formats = formats;
        for definition in self.definitions.values_mut() {
            enrich_unit(definition, &self.unit_formats);
        }
        for definition in self.builtin_definitions.values_mut() {
            if let Some(format) = self.unit_formats.get(&definition.spec_type_id) {
                definition.unit_type_id = format["m_unitTypeId"]["m_typeId"]
                    .as_str()
                    .map(str::to_owned);
                definition.unit_format_fields = Some(format.clone());
                definition.unit_resolution = "resolved_native_project_units".into();
            }
        }
        Ok(())
    }
    pub fn insert(&mut self, mut definition: Definition) -> Result<()> {
        // What the seal matched may change: a later match reads afresh.
        self.sealed = None;
        enrich_unit(&mut definition, &self.unit_formats);
        if let Some(existing) = self.definitions.get(&definition.parameter_id) {
            ensure!(
                existing == &definition,
                "conflicting native parameter definitions"
            );
        } else {
            self.definitions.insert(definition.parameter_id, definition);
        }
        Ok(())
    }
    /// Select a slot only from an independently recovered definition, or a
    /// type slot of one of [`FAMILY_SLOT_LENGTHS`], [`FAMILY_SLOT_NUMBERS`] or
    /// [`FAMILY_SLOT_TEXTS`]. This does not claim
    /// HasValue, evaluated formula values, or instance inheritance.
    pub fn resolve_slot(&self, slot: &FamilyParameterSlots) -> Option<ResolvedFamilyParameter> {
        let storage_type = if slot.parameter_id < 0 {
            match self.builtin_definitions.get(&slot.parameter_id) {
                Some(definition) => definition.storage_type.as_str(),
                None if slot.stored_instance_flag => return None,
                None if (FAMILY_SLOT_LENGTHS.contains(&slot.parameter_id)
                    || FAMILY_SLOT_NUMBERS.contains(&slot.parameter_id))
                    && slot.double_slot.as_f64().is_some_and(f64::is_finite) =>
                {
                    "Double"
                }
                None if FAMILY_SLOT_TEXTS.contains(&slot.parameter_id)
                    && slot.string_slot.as_str().is_some() =>
                {
                    "String"
                }
                None => return None,
            }
        } else {
            self.definitions
                .get(&slot.parameter_id)?
                .storage_type
                .as_deref()?
        };
        let raw_value = match storage_type {
            "Double" => slot.double_slot.clone(),
            "Integer" => slot.integer_slot.clone(),
            "String" => slot.string_slot.clone(),
            "ElementId" => slot.element_id_slot.into(),
            _ => return None,
        };
        Some(ResolvedFamilyParameter {
            source_object: slot.source_object,
            parameter_id: slot.parameter_id,
            storage_type: storage_type.into(),
            raw_value,
            stored_instance_flag: slot.stored_instance_flag,
            reporting: slot.reporting,
            definition_parameter_id: slot.parameter_id,
            has_value: true,
            has_value_evidence: "validated_present_family_parameter_slot",
            value_semantics: "serialized_not_evaluated",
        })
    }
}
fn enrich_unit(definition: &mut Definition, formats: &BTreeMap<String, Fv>) {
    if let Some(format) = definition
        .spec_type_id
        .as_ref()
        .and_then(|spec| formats.get(spec))
    {
        definition.unit_type_id = format["m_unitTypeId"]["m_typeId"]
            .as_str()
            .map(str::to_owned);
        definition.unit_format_fields = Some(format.clone());
        definition.unit_resolution = "resolved_native_project_units".into();
    }
}
#[derive(Debug, Serialize)]
pub struct ResolvedFamilyParameter {
    pub source_object: usize,
    pub parameter_id: i64,
    pub storage_type: String,
    pub raw_value: Fv,
    pub stored_instance_flag: bool,
    pub reporting: bool,
    pub definition_parameter_id: i64,
    pub has_value: bool,
    pub has_value_evidence: &'static str,
    pub value_semantics: &'static str,
}
