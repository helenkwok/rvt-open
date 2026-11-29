"""What an IFC export writes for each ramp: the container IfcRamp and its parts.

Usage: ramp_export_shape.py RUNS IFC

For every IfcRamp and IfcRampFlight, and every IfcSlab a ramp aggregates: its Tag, GlobalId,
PredefinedType, whether it has a body (Representation) and which representation items, the
entities it aggregates, and the property sets on it. RUNS is a text file of `ramp <id> run ...`
lines, the runs read from each ramp's record (it may be empty); they are printed beside the ramp
whose Tag is `<id>`, so the two sides are on one line per ramp. Run it on rvt-open's export and on
Revit's own export of the same file to compare them.
"""

import collections
import sys

import ifcopenshell


def body(product):
    if product.Representation is None:
        return "no body"
    kinds = collections.Counter()
    for representation in product.Representation.Representations or []:
        for item in representation.Items or []:
            kinds[f"{representation.RepresentationIdentifier}:{item.is_a()}"] += 1
    return "body " + " ".join(f"{k}x{n}" for k, n in sorted(kinds.items()))


def sets(product):
    names = []
    for rel in getattr(product, "IsDefinedBy", None) or []:
        if rel.is_a("IfcRelDefinesByProperties"):
            names.append(rel.RelatingPropertyDefinition.Name or "?")
    return ",".join(sorted(names)) or "none"


def main():
    # A measurement run may append `--list` to a scorer's arguments.
    args = [a for a in sys.argv[1:] if a != "--list"]
    if len(args) != 2:
        print(__doc__)
        return 2
    runs = collections.defaultdict(list)
    for line in open(args[0], encoding="utf-8", errors="replace"):
        parts = line.split()
        if len(parts) > 3 and parts[0] == "ramp" and parts[2] == "run":
            runs[parts[1]].append(" ".join(parts[3:]))
    model = ifcopenshell.open(args[1])
    printed = set()
    for ramp in model.by_type("IfcRamp"):
        parts = [p for rel in ramp.IsDecomposedBy or [] for p in rel.RelatedObjects]
        kinds = collections.Counter(p.is_a() for p in parts)
        print(f"ramp shape: IfcRamp tag={ramp.Tag} guid={ramp.GlobalId} type={ramp.PredefinedType}"
              f" {body(ramp)} parts {dict(sorted(kinds.items())) or 'none'} psets {sets(ramp)}"
              f" record runs {len(runs.get(ramp.Tag, []))}")
        for run in runs.get(ramp.Tag, []):
            print(f"ramp shape:   record run {run}")
        for part in parts:
            if part.is_a("IfcRailing"):
                continue
            printed.add(part.id())
            print(f"ramp shape:   part {part.is_a()} tag={part.Tag} guid={part.GlobalId}"
                  f" type={getattr(part, 'PredefinedType', None)} name={part.Name!r} {body(part)} psets {sets(part)}")
    for flight in model.by_type("IfcRampFlight"):
        if flight.id() not in printed:
            print(f"ramp shape: IfcRampFlight not a part of a ramp tag={flight.Tag} guid={flight.GlobalId} {body(flight)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
