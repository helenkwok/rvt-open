#!/usr/bin/env python3
"""Each stair's runs and landings against the PredefinedType Revit's export
gives the stair, and the one rvt-open writes.

Takes the output of `examples/stair_runs.rs`, whose `run` lines give each run's
ElementId and the classes of the run cells its graph holds, and Revit's IFC
export. For every `IfcStair` in Revit's export it reads the flights and slabs
Revit aggregates under it, the cell class of each flight whose Tag is a run the
example printed, and the stair's PredefinedType (the occurrence's, or its
type's where the occurrence gives NOTDEFINED or none). Given rvt-open's export
of the same model as a third path, it adds the PredefinedType rvt-open writes
on the `IfcStair` with the same Tag. It counts each (Revit's type, rvt-open's
type, the runs' cells, the number of slabs) and, with `--list`, prints each
stair. Counts and Tags only.

A stair with no flight whose run was read (a floor or ladder Revit writes as
`IfcStair`, say) is counted apart: its shape is not read here.

Needs IfcOpenShell (the version tools/ci/requirements-ifc.txt pins).

Usage:

    cargo run --example stair_runs -- MODEL.rvt > runs.txt
    python3 tools/re/stair_shapes_vs_ifc.py runs.txt <revit.ifc> [<rvt-open.ifc>] [--list]
"""

import collections
import re
import sys

import ifcopenshell

SHORT = {
    "StairsStraightRunCell": "straight",
    "StairsSpiralRunCell": "spiral",
    "StairsSketchedRunCell": "sketched",
    "StairsWinderRunCell": "winder",
}


def stair_type(stair):
    occurrence = getattr(stair, "PredefinedType", None)
    if occurrence and occurrence != "NOTDEFINED":
        return occurrence
    for rel in getattr(stair, "IsTypedBy", None) or []:
        value = getattr(rel.RelatingType, "PredefinedType", None)
        if value:
            return value
    return occurrence or "-"


def parts(stair):
    out = []
    for rel in stair.IsDecomposedBy or []:
        out.extend(rel.RelatedObjects)
    return out


def main():
    paths = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    if len(paths) not in (2, 3):
        sys.exit(__doc__)
    cells = {}
    for line in open(paths[0], encoding="utf-8", errors="replace"):
        match = re.match(r"run (\d+) .* cells (\S+)", line)
        if match:
            cells[match.group(1)] = SHORT.get(match.group(2), match.group(2))
    # Each file is held for the whole read: IfcOpenShell frees entities with
    # their file.
    revit = ifcopenshell.open(paths[1])
    ours = None
    if len(paths) == 3:
        ours_file = ifcopenshell.open(paths[2])
        ours = {stair.Tag: stair_type(stair) for stair in ours_file.by_type("IfcStair") if stair.Tag}
    table = collections.Counter()
    unread = collections.Counter()
    rows = []
    for stair in revit.by_type("IfcStair"):
        flights = [p for p in parts(stair) if p.is_a("IfcStairFlight")]
        slabs = [p for p in parts(stair) if p.is_a("IfcSlab")]
        read = [cells[f.Tag] for f in flights if f.Tag in cells]
        theirs = stair_type(stair)
        mine = "?" if ours is None else ours.get(stair.Tag, "none")
        if not read:
            unread[(theirs, mine)] += 1
            rows.append((stair.Tag, theirs, mine, "unread" if flights else "no flights", len(slabs)))
            continue
        shape = "+".join(sorted(read)) + ("" if len(read) == len(flights) else f"+{len(flights) - len(read)} unread")
        key = (theirs, mine, shape, len(slabs))
        table[key] += 1
        rows.append((stair.Tag, *key))
    print("stairs with a run read, by Revit's type, rvt-open's, the runs' cells and the slabs Revit aggregates:")
    for (theirs, mine, shape, n), count in sorted(table.items()):
        print(f"  {count:4d}  Revit {theirs:<24} rvt-open {mine:<24} runs {shape:<28} slabs {n}")
    print("stairs with no run read here, by Revit's type and rvt-open's:")
    for (theirs, mine), count in sorted(unread.items()):
        print(f"  {count:4d}  Revit {theirs:<24} rvt-open {mine}")
    if "--list" in sys.argv[1:]:
        # Tag is optional in IFC: untagged stairs list last, as "-".
        for tag, theirs, mine, shape, n in sorted(rows, key=lambda r: (r[0] is None, str(r[0] or ""))):
            print(f"stair {tag or '-'} Revit {theirs} rvt-open {mine} runs {shape} slabs {n}")


if __name__ == "__main__":
    main()
