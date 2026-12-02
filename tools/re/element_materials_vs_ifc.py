#!/usr/bin/env python3
"""Compare each element's materials in an rvt-open IFC with Revit's own IFC.

For every element with a `Tag` in both files (openings excluded), reads the
material names IfcOpenShell resolves for it (`IfcMaterial`, or the
materials of an `IfcMaterialLayerSet(Usage)`, `IfcMaterialConstituentSet`,
`IfcMaterialProfileSet` or `IfcMaterialList`) and counts the elements
Revit gives materials, those rvt-open gives materials, and how many of those
are the same set.

Needs IfcOpenShell (the version tools/ci/requirements-ifc.txt pins).

Usage:

    python3 tools/re/element_materials_vs_ifc.py <rvt-open.ifc> <revit.ifc>

Elements that share a Tag with an element of another entity (a ramp's flight
shares its ramp's) are paired by Tag and entity on a line of their own, and
each such pair is listed with its material names on both sides.
"""

import collections
import sys

import ifcopenshell
import ifcopenshell.util.element as element_util


def material_names(material):
    if material is None:
        return set()
    if material.is_a("IfcMaterial"):
        return {material.Name}
    if material.is_a("IfcMaterialLayerSet"):
        return {layer.Material.Name for layer in material.MaterialLayers if layer.Material}
    if material.is_a("IfcMaterialConstituentSet"):
        return {c.Material.Name for c in material.MaterialConstituents or [] if c.Material}
    if material.is_a("IfcMaterialProfileSet"):
        return {p.Material.Name for p in material.MaterialProfiles if p.Material}
    if material.is_a("IfcMaterialList"):
        return {m.Name for m in material.Materials}
    return set()


def by_tag(path, shared=None, per_entity=None):
    """Tag -> (entity, material names) of the first element with that Tag; `shared`
    counts, by entity, the elements whose Tag an earlier element already holds, and
    `per_entity` maps (Tag, entity) to the material names of the first element of
    that entity with that Tag, whichever element comes first in the file (a ramp's
    flight shares its ramp's Tag)."""
    model = ifcopenshell.open(path)
    out = {}
    for element in model.by_type("IfcElement"):
        if element.is_a("IfcOpeningElement") or not element.Tag:
            continue
        key = (element.Tag, element.is_a())
        if per_entity is not None and key not in per_entity:
            material = element_util.get_material(element, should_skip_usage=True)
            per_entity[key] = material_names(material)
        if element.Tag in out:
            if shared is not None:
                shared[element.is_a()] += 1
            continue
        material = element_util.get_material(element, should_skip_usage=True)
        out[element.Tag] = (element.is_a(), material_names(material))
    return out


def main():
    ours_shared, revit_shared = collections.Counter(), collections.Counter()
    ours_entities, revit_entities = {}, {}
    ours = by_tag(sys.argv[1], ours_shared, ours_entities)
    revit = by_tag(sys.argv[2], revit_shared, revit_entities)
    with_revit = with_ours = same = 0
    differ = collections.Counter()
    missing = collections.Counter()
    # How a set differs, counts only: rvt-open's set inside Revit's, around
    # it, overlapping it or apart from it, and whose element is another entity.
    shapes = collections.Counter()
    for tag, (entity, theirs) in revit.items():
        if not theirs or tag not in ours:
            continue
        with_revit += 1
        mine = ours[tag][1]
        if not mine:
            missing[entity] += 1
            continue
        with_ours += 1
        if mine == theirs:
            same += 1
        else:
            differ[entity] += 1
            if mine < theirs:
                shapes["inside Revit's"] += 1
            elif mine > theirs:
                shapes["around Revit's"] += 1
            elif mine & theirs:
                shapes["overlapping"] += 1
            else:
                shapes["apart"] += 1
            if ours[tag][0] != entity:
                shapes["another entity in rvt-open"] += 1
    print(f"elements Revit gives materials: {with_revit}")
    print(f"of those, rvt-open gives materials: {with_ours}, the same set: {same}")
    print(f"different sets by Revit entity: {dict(differ.most_common())}")
    print(f"no materials from rvt-open, by Revit entity: {dict(missing.most_common())}")
    print("different sets, how: " + (", ".join(f"{k} {v}" for k, v in sorted(shapes.items())) or "none"))
    print(f"elements sharing an earlier element's Tag, not compared, rvt-open by entity: {dict(ours_shared.most_common())}")
    print(f"elements sharing an earlier element's Tag, not compared, Revit by entity: {dict(revit_shared.most_common())}")
    # A Tag that elements of more than one entity hold in either file (a ramp and
    # its flight) is paired by Tag and entity instead, each entity on both sides,
    # whichever of them each file lists first.
    def entities_of(table):
        found = collections.defaultdict(set)
        for tag, entity in table:
            found[tag].add(entity)
        return found
    ours_of, revit_of = entities_of(ours_entities), entities_of(revit_entities)
    mixed = {tag for found in (ours_of, revit_of) for tag, kinds in found.items() if len(kinds) > 1}
    paired = collections.Counter()
    listed = []
    for key, theirs in sorted(revit_entities.items()):
        if key[0] not in mixed or not theirs or key not in ours_entities:
            continue
        mine = ours_entities[key]
        how = "same" if mine == theirs else ("none from rvt-open" if not mine else "different")
        paired[(key[1], how)] += 1
        listed.append(f"  {key[1]} {key[0]}: Revit {sorted(theirs)}, rvt-open {sorted(mine)}")
    print("sharing a Tag, paired by Tag and entity, where Revit gives materials: "
          + (", ".join(f"{entity} {how} {n}" for (entity, how), n in sorted(paired.items())) or "none"))
    for line in listed:
        print(line)


if __name__ == "__main__":
    main()
