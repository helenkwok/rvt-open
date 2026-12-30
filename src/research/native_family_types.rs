//! A family file's own types and their parameter values, read from its
//! records.
//!
//! A family document's own family is a `Family` record
//! that no `FamilySurrogate` names (a nested family is named by one) and
//! whose `Family.m_name` is empty. Its graph holds a `FamilyTypeTable` whose
//! `m_pairs` list `{name, params}`: one entry per type, named, whose
//! `params` is a `FamilyParams` with one slot per parameter, as a
//! `FamilyInstance`'s or `FamilySymbol`'s, and one more entry named `" "`,
//! a copy of the type the family was saved with, which `m_idx` indexes.
//! A family with no named type holds the `" "` entry alone: that is its one
//! type, which Revit's `PartAtom` names after the family. Where even that
//! entry is missing, the one type's values are the family's own
//! `m_familyParams`.
//! The family's `FamilySymbol` records are not its types: they are its
//! nested families' types.
//!
//! A slot's value is read from the field its definition's storage type
//! names (`m_value`, `m_int`, `m_str`, `m_elemId`), as
//! [`crate::native_parameter_definitions::Registry::resolve_slot`] reads a
//! family instance's. A built-in slot has no definition in the file, so its
//! value is read only for the lengths that function knows
//! ([`FAMILY_SLOT_LENGTHS`]); any other slot is counted in
//! [`FamilyType::unresolved_parameter_ids`].
//!
//! Values are as saved, not evaluated: a formula's saved value is read.
//! `tests/family_types.rs` holds them to each family's `PartAtom` type table,
//! the text Revit wrote at save.

use crate::RevitFile;
use crate::graph_value::Fv;
use crate::native_document::{self, Options};
use crate::native_element_parameters::{
    ElementParameter, ParameterLevel, display_value, parameter,
};
use crate::native_metadata::identifier;
use crate::native_parameter_definitions::{Definition, FAMILY_SLOT_LENGTHS};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// One type of the family, as its `FamilyTypeTable` holds it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FamilyType {
    /// The type's name (`0610 x 0915mm`); `None` for the one type of a
    /// family that has no named type, which Revit names after the family.
    pub name: Option<String>,
    /// Whether it is the type the family was saved with (`m_idx`).
    pub current: bool,
    /// Its parameter values, in the table's order, named by the family's
    /// definitions; `level` is `type` for a type parameter and `instance`
    /// for an instance parameter, whose value here is the type's default.
    pub parameters: Vec<ElementParameter>,
    /// The ids of its slots whose storage type is not known: built-in ones,
    /// and those of a definition that gives none.
    pub unresolved_parameter_ids: Vec<i64>,
}

/// [`read`]'s result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FamilyTypes {
    /// The element id of the family's own `Family` record.
    pub family_id: i64,
    pub types: Vec<FamilyType>,
    /// The other `Family` records that may be the family's own and did not
    /// decode, one line each.
    pub warnings: Vec<String>,
}

/// A `Family` record's type table, as read in the extraction.
struct Candidate {
    id: i64,
    table: Fv,
    /// The `FamilyParams` its `m_familyParams` points to.
    own: Option<Fv>,
    definitions: BTreeMap<i64, Definition>,
}

/// The bytes of text the types of one family may hold together. A name, a
/// spec or a material's name is saved once and repeated for every slot that
/// takes it, so a small file could otherwise ask for far more than it holds.
/// Real families hold a few hundred bytes a value.
const TEXT_BUDGET: usize = 256 * 1024 * 1024;

/// The types of the family `file` is, or `None` where no record is the
/// family's own (a project, or a release whose records are not read). Where
/// a `Family` record that may be it does not decode: an error if no one record
/// is read as the family's own, and otherwise a line in
/// [`FamilyTypes::warnings`].
pub fn read(file: &mut RevitFile) -> Result<Option<FamilyTypes>> {
    if !native_document::NATIVE_RELEASES.contains(&file.layout_release()?) {
        return Ok(None);
    }
    let options = Options {
        selected_classes: ["Family", "FamilySurrogate", "FamilySymbol", "MaterialElem"]
            .into_iter()
            .map(String::from)
            .collect(),
        releases: native_document::NATIVE_RELEASES,
        // One record holds every type's slots, about eight values a slot: the
        // default 100,000 is a family of 400 types of 30 parameters.
        max_graph_values: 1_000_000,
        max_graph_objects: 1_000_000,
        ..Default::default()
    };
    // The `Family` records that did not decode, one of which may be the
    // family's own.
    let mut unread = BTreeMap::new();
    let mut candidates = Vec::new();
    let mut nested = BTreeSet::new();
    // The names an ElementId value can name: materials, then family types.
    let mut targets = BTreeMap::new();
    let mut family_names = BTreeMap::new();
    let mut symbols = BTreeMap::new();
    native_document::extract(file, &options, |record| {
        let Ok(id) = i64::try_from(record.identity.element_id) else {
            return Ok(());
        };
        let (Some(graph), Some(metadata)) = (&record.graph, &record.saved_metadata) else {
            if record.class_name.as_deref() == Some("Family") {
                let why = record.diagnostic.or(record.metadata_diagnostic);
                unread.insert(id, why.unwrap_or_default());
            }
            return Ok(());
        };
        let root = &graph.objects[0];
        let object = |class: &str| graph.objects.iter().find(|o| o.class_name == class);
        match root.class_name.as_str() {
            "FamilySurrogate" => {
                if let Some(family) = root.fields.get("m_elemId") {
                    nested.insert(identifier(family)?);
                }
            }
            "MaterialElem" => {
                if let Some(name) = object("Material")
                    .and_then(|material| material.fields.get("m_name"))
                    .and_then(Fv::as_str)
                {
                    let name = name.to_string();
                    targets.insert(id, Target { name, family: None });
                }
            }
            "FamilySymbol" => {
                let family = root.fields.get("m_familyId").map(identifier).transpose()?;
                if let Some(name) = object("SymbolInfo")
                    .and_then(|info| info.fields.get("m_name"))
                    .and_then(Fv::as_str)
                {
                    symbols.insert(id, (family, name.to_string()));
                }
            }
            "Family" => {
                let Some(name) = root.fields.get("m_name").and_then(Fv::as_str) else {
                    return Ok(());
                };
                if !name.is_empty() {
                    family_names.insert(id, name.to_string());
                } else if let Some(table) = object("FamilyTypeTable") {
                    let offset = root.fields["m_familyParams"]["offset"].as_u64();
                    let own = graph.edges.iter().find(|edge| {
                        edge.source_object_index == 0 && Some(edge.pointer_offset as u64) == offset
                    });
                    let own = own
                        .and_then(|edge| graph.objects.get(edge.target_object_index))
                        .filter(|object| object.class_name == "FamilyParams");
                    candidates.push(Candidate {
                        id,
                        table: table.fields.clone(),
                        own: own.map(|object| object.fields.clone()),
                        definitions: metadata
                            .parameter_definitions
                            .iter()
                            .map(|definition| (definition.parameter_id, definition.clone()))
                            .collect(),
                    });
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    let candidates = candidates.into_iter().map(|c| (c.id, c)).collect();
    let Some((family, warnings)) = own_family(candidates, &nested, &unread)? else {
        return Ok(None);
    };
    // An ElementId names a material by its name, and a nested family's type
    // by its own and its family's.
    for (id, (family, name)) in symbols {
        let family = family.and_then(|family| family_names.get(&family)).cloned();
        targets.insert(id, Target { name, family });
    }
    let types = types(
        family.id,
        &family.table,
        family.own.as_ref(),
        &family.definitions,
        &targets,
    )?;
    Ok(Some(FamilyTypes {
        family_id: family.id,
        types,
        warnings,
    }))
}

/// The one of `candidates`, `Family` records by element id, that no
/// `FamilySurrogate` names in `nested`, with a line for each record of `unread`
/// (the `Family` records that did not decode, with why) it does not name
/// either. `None` where there is not exactly one such candidate, and an error
/// instead where one of `unread` may then be the family's own.
pub fn own_family<T>(
    candidates: Vec<(i64, T)>,
    nested: &BTreeSet<i64>,
    unread: &BTreeMap<i64, String>,
) -> Result<Option<(T, Vec<String>)>> {
    let warnings: Vec<String> = unread
        .iter()
        .filter(|(id, _)| !nested.contains(id))
        .map(|(id, why)| format!("Family record {id} not read: {why}"))
        .collect();
    let mut own = candidates
        .into_iter()
        .filter(|(id, _)| !nested.contains(id));
    let (Some((_, family)), None) = (own.next(), own.next()) else {
        if let Some(warning) = warnings.first() {
            anyhow::bail!("{warning}");
        }
        return Ok(None);
    };
    Ok(Some((family, warnings)))
}

/// What an ElementId value names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    /// The family of a family type; `None` for a material.
    pub family: Option<String>,
}

/// The types that `table`, the fields of family `family_id`'s
/// `FamilyTypeTable`, holds; the one type `own`, the fields of the family's
/// own `FamilyParams`, holds where the table is empty.
pub fn types(
    family_id: i64,
    table: &Fv,
    own: Option<&Fv>,
    definitions: &BTreeMap<i64, Definition>,
    targets: &BTreeMap<i64, Target>,
) -> Result<Vec<FamilyType>> {
    let current = table["m_idx"].as_i64();
    let pairs = table["m_pairs"]
        .as_array()
        .context("family type table pairs absent")?;
    let lone;
    let pairs = match own {
        Some(own) if pairs.is_empty() => {
            lone = [Fv::from_pairs([
                ("name", Fv::from(" ")),
                ("params", own.clone()),
            ])];
            &lone[..]
        }
        _ => pairs,
    };
    let named = |pair: &Fv| pair["name"].as_str().is_some_and(|n| !n.trim().is_empty());
    // With no named type, the blank entry is the family's one type; with
    // named types, it is a copy of the saved one.
    let only_blank = !pairs.iter().any(named);
    let mut text = 0_usize;
    let mut result = Vec::new();
    for (index, pair) in pairs.iter().enumerate() {
        let name = pair["name"].as_str().context("family type name absent")?;
        if !named(pair) && !only_blank {
            continue;
        }
        let name = if named(pair) {
            text = text.saturating_add(name.len());
            ensure!(text <= TEXT_BUDGET, "family type text budget exceeded");
            Some(name.to_string())
        } else {
            None
        };
        let slots = pair["params"]["m_params"]
            .as_array()
            .context("family type slots absent")?;
        let mut parameters = Vec::new();
        let mut unresolved = Vec::new();
        for slot in slots {
            let parameter_id = identifier(&slot["m_paramId"])?;
            let definition = definitions.get(&parameter_id);
            let storage_type = match definition {
                Some(definition) => definition.storage_type.as_deref(),
                // As `Registry::resolve_slot` reads a type's built-in slot.
                None => (FAMILY_SLOT_LENGTHS.contains(&parameter_id)
                    && slot["m_instance"] == false
                    && slot["m_value"].as_f64().is_some_and(f64::is_finite))
                .then_some("Double"),
            };
            let Some(storage_type) = storage_type else {
                unresolved.push(parameter_id);
                continue;
            };
            let raw = match storage_type {
                "Double" => slot["m_value"].clone(),
                "Integer" => slot["m_int"].clone(),
                "String" => slot["m_str"].clone(),
                "ElementId" => Fv::from(identifier(&slot["m_elemId"])?),
                _ => {
                    unresolved.push(parameter_id);
                    continue;
                }
            };
            let mut value = parameter(
                parameter_id,
                storage_type,
                &raw,
                definition,
                family_id,
                "Family",
            );
            let instance = definition
                .and_then(|d| d.owner_fields.get("m_instanceParam"))
                .and_then(Fv::as_bool)
                == Some(true);
            value.level = if instance {
                ParameterLevel::Instance
            } else {
                ParameterLevel::Type
            };
            if storage_type == "ElementId" {
                if let Some(target) = raw.as_i64().and_then(|id| targets.get(&id)) {
                    value.target_name = Some(target.name.clone());
                    value.target_family.clone_from(&target.family);
                }
            }
            if value.si_value.is_none() && saved_as_length(definition) {
                value.si_value = raw.as_f64().map(|feet| feet * FOOT);
                value.si_unit = value.si_value.map(|_| "m");
            }
            value.display_value = display_value(&value);
            text = text.saturating_add(text_bytes(&value));
            ensure!(text <= TEXT_BUDGET, "family type text budget exceeded");
            parameters.push(value);
        }
        result.push(FamilyType {
            name,
            current: only_blank || current.is_some_and(|c| usize::try_from(c).ok() == Some(index)),
            parameters,
            unresolved_parameter_ids: unresolved,
        });
    }
    Ok(result)
}

/// The bytes of the texts `value` holds.
fn text_bytes(value: &ElementParameter) -> usize {
    [
        &value.name,
        &value.spec_type_id,
        &value.group_type_id,
        &value.group,
        &value.target_name,
        &value.target_family,
        &value.display_value,
    ]
    .into_iter()
    .flatten()
    .map(String::len)
    .chain(value.value.as_str().map(str::len))
    .fold(0, usize::saturating_add)
}

const FOOT: f64 = 0.3048;

/// Whether a definition saved before Revit 2021, which holds no spec id,
/// is a length: a `ParamDefValue` whose `m_unitType` is 0. No other code is
/// read.
fn saved_as_length(definition: Option<&Definition>) -> bool {
    definition.is_some_and(|d| {
        d.spec_type_id.is_none()
            && d.definition_class == "ParamDefValue"
            && d.definition_fields["m_unitType"].as_i64() == Some(0)
    })
}
