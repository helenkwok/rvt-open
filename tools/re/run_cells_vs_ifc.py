#!/usr/bin/env python3
"""Each stair run's style as rvt-open reads it against the PredefinedType
Revit's export gives its flight's type.

Takes `rvt-elements` JSON of a Revit file and Revit's IFC export of the same
file. A `StairsRun` row is `sketched` when it carries `m_stair_run_sketched`
(its native graph holds one run cell, a `StairsSketchedRunCell`), else
`shape <n>` from `m_stair_run_shape` (the treads' `m_runType`: 0 straight,
2 spiral), else `unread`. For every `IfcStairFlight` whose Tag is such a run,
it counts each (reading, PredefinedType of the `IfcStairFlightType` Revit
relates the flight to) and lists every flight that breaks the reading: a
sketched run under a named shape, or a shape under another value than the
one it names. Counts and Tags only.

Needs IfcOpenShell (the version tools/ci/requirements-ifc.txt pins).

Usage:

    rvt-elements --no-typed MODEL.rvt > elements.json
    python3 tools/re/run_cells_vs_ifc.py elements.json <revit-export.ifc>
"""

import collections
import json
import sys

import ifcopenshell

SKETCHED_FIELD = "m_stair_run_sketched"
SHAPE_FIELD = "m_stair_run_shape"
EXPECTED = {
    "sketched": {"NOTDEFINED", "USERDEFINED"},
    "shape 0": {"STRAIGHT"},
    "shape 2": {"SPIRAL"},
}


def reading(row):
    fields = {field.get("name"): field for field in row.get("fields") or ()}
    if SKETCHED_FIELD in fields:
        return "sketched"
    shape = fields.get(SHAPE_FIELD)
    if shape is not None:
        return f"shape {shape.get('value')}"
    return "unread"


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    rows = json.load(open(sys.argv[1], encoding="utf-8"))
    runs = {
        str(row["id"]): reading(row)
        for row in rows
        if row.get("class_name") == "StairsRun" and row.get("id") is not None
    }
    model = ifcopenshell.open(sys.argv[2])
    tally = collections.Counter()
    breaks = []
    unpaired = 0
    for flight in model.by_type("IfcStairFlight"):
        run = runs.get(str(flight.Tag))
        if run is None:
            unpaired += 1
            continue
        relating = None
        for rel in getattr(flight, "IsTypedBy", None) or ():
            relating = rel.RelatingType
        predefined = relating.PredefinedType if relating is not None else "untyped"
        tally[(run, predefined)] += 1
        if run in EXPECTED and predefined not in EXPECTED[run]:
            breaks.append((flight.Tag, run, predefined))
    print(f"runs read: {len(runs)}; Revit flights paired by Tag: {sum(tally.values())}, not paired: {unpaired}")
    for (run, predefined), n in sorted(tally.items()):
        print(f"  {run} -> {predefined}: {n}")
    print(f"flights that break the reading: {len(breaks)}")
    for tag, run, predefined in breaks:
        print(f"  Tag {tag}: {run} -> {predefined}")


if __name__ == "__main__":
    main()
