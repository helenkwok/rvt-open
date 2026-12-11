#!/usr/bin/env python3
"""Pair each framing element of an rvt-open export with Revit's export's class by Tag.

Takes every `IfcBeam` and `IfcMember` with a numeric `Tag` in either export
(openings and other feature elements left out: an opening can carry a beam's
Tag), and counts the Tags by the class and `PredefinedType` rvt-open writes and
the class and `PredefinedType` Revit's export gives the same Tag (`absent`
where an export holds no element with that Tag, `shared-tag` where it holds
two or more). A `PredefinedType` that is unset, `NOTDEFINED` or `USERDEFINED`
on the occurrence is read from its type object. Then, for the members of each
export that are framing (their type object carries `Pset_MemberCommon`), it
counts which properties of `Pset_MemberCommon` and `Qto_MemberBaseQuantities`
they hold, and how many of them hold `Pset_ReinforcementBarPitchOfBeam`.

Usage:

    python3 tools/re/framing_usage_vs_ifc.py <rvt-open.ifc> <revit-export.ifc> [--list]

`--list` also prints each Tag whose class differs. Every line is counts, Tags
and IFC names only. Needs IfcOpenShell (the version
tools/ci/requirements-ifc.txt pins).
"""

import argparse
import collections

import ifcopenshell
import ifcopenshell.util.element

FRAMING = ("IfcBeam", "IfcMember")
SETS = ("Pset_MemberCommon", "Qto_MemberBaseQuantities")


def predefined(element):
    value = getattr(element, "PredefinedType", None)
    if value in (None, "NOTDEFINED", "USERDEFINED"):
        kind = ifcopenshell.util.element.get_type(element)
        value = getattr(kind, "PredefinedType", None) if kind else value
    return value or "-"


def by_tag(model):
    found = collections.defaultdict(list)
    for element in model.by_type("IfcElement"):
        if element.is_a("IfcFeatureElement"):
            continue
        tag = element.Tag
        if tag and str(tag).isdigit():
            found[str(tag)].append(element)
    return found


def label(found):
    if len(found) == 1:
        return f"{found[0].is_a()} {predefined(found[0])}"
    if found:
        return "shared-tag " + "+".join(sorted(e.is_a() for e in found))
    return "absent"


def framing_members(model):
    """The members whose type object carries `Pset_MemberCommon`."""
    out = []
    for element in model.by_type("IfcMember"):
        kind = ifcopenshell.util.element.get_type(element)
        if kind and "Pset_MemberCommon" in ifcopenshell.util.element.get_psets(kind):
            out.append(element)
    return out


def set_census(name, model):
    members = framing_members(model)
    print(f"framing members ({name}): {len(members)}")
    held = collections.Counter()
    pitch = 0
    for element in members:
        psets = ifcopenshell.util.element.get_psets(element, should_inherit=False)
        for set_name in SETS:
            for prop in psets.get(set_name, {}):
                if prop != "id":
                    held[f"{set_name}.{prop}"] += 1
        pitch += "Pset_ReinforcementBarPitchOfBeam" in psets
    for key, count in sorted(held.items()):
        print(f"framing members ({name})   {key}: {count}")
    print(f"framing members ({name})   Pset_ReinforcementBarPitchOfBeam: {pitch}")


def main():
    parser = argparse.ArgumentParser(
        description=__doc__.split("\n\n", 1)[0],
    )
    parser.add_argument("ours", help="rvt-open's export")
    parser.add_argument("theirs", help="Revit's export of the same model")
    parser.add_argument("--list", action="store_true", help="print each Tag whose class differs")
    args = parser.parse_args()
    listing = args.list
    ours_model, theirs_model = (ifcopenshell.open(path) for path in (args.ours, args.theirs))
    ours, theirs = by_tag(ours_model), by_tag(theirs_model)
    tags = {
        tag
        for found in (ours, theirs)
        for tag, elements in found.items()
        if any(e.is_a() in FRAMING for e in elements)
    }
    table = collections.Counter()
    differing = []
    for tag in tags:
        mine, revit = label(ours.get(tag, [])), label(theirs.get(tag, []))
        table[(mine, revit)] += 1
        if mine.split()[0] != revit.split()[0]:
            differing.append((tag, mine, revit))
    print("framing tags | count | rvt-open | revit")
    for (mine, revit), count in sorted(table.items()):
        print(f"framing tags | {count} | {mine} | {revit}")
    print(f"framing tags whose class differs: {len(differing)}")
    if listing:
        for tag, mine, revit in sorted(differing, key=lambda row: int(row[0])):
            print(f"framing tag {tag} | {mine} | {revit}")
    set_census("rvt-open", ours_model)
    set_census("revit", theirs_model)


if __name__ == "__main__":
    main()
