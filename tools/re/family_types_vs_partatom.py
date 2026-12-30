#!/usr/bin/env python3
"""Compare a family's types read from its records with its PartAtom table.

Reads the reports `rvt-info --json FAMILY.rfa` prints and, for each type of
`family_types` (the PartAtom stream's), finds the type of the same name in
`family_type_records` (the lone unnamed type for a family PartAtom lists one
type of), then compares each parameter PartAtom prints with the record's
value of the parameter of the same name:

  - a length in mm, feet, inches or feet and inches, an angle in degrees, a number:
    the record's value at PartAtom's precision;
  - a material or family type: the name the ElementId names, and
    `<By Category>` for the id -1;
  - a text: equal; a Yes/No: Yes for true.

Each parameter is counted as equal, different, not read (no record value
of that name: a built-in, whose slot no definition resolves) or not
compared (a unit this does not convert).

Usage: family_types_vs_partatom.py REPORT.json [REPORT.json ...]
"""
import json
import math
import re
import sys
from collections import Counter
from fractions import Fraction


# The units PartAtom names, of a length printed as a decimal number.
PER_METRE = {"mm": 1000, "'": 1 / 0.3048, '"': 12 / 0.3048}


def decimals(text):
    m = re.search(r"\.(\d+)", text)
    return len(m.group(1)) if m else 0


def feet_inches(text):
    m = re.fullmatch(r"(-?\d+)' - (\d+)(?: (\d+)/(\d+))?\"", text.strip())
    if not m:
        return None
    feet, inches = int(m.group(1)), Fraction(int(m.group(2)))
    if m.group(3):
        inches += Fraction(int(m.group(3)), int(m.group(4)))
    sign = -1 if text.strip().startswith("-") else 1
    return sign * (abs(feet) + inches / 12)


def label(record):
    """PartAtom writes a nested type `Family : Type`, and a type named as its
    family, or a material, by the name alone."""
    family, name = record["target_family"], record["target_name"]
    return f"{family} : {name}" if family and family != name else name


def compare(atom, rec):
    """'equal', 'different' or 'not compared', and why."""
    kind, units, text = atom.get("type_of_parameter"), atom.get("units"), atom["value"]
    value = rec["value"]
    if kind == "Length" and rec["si_value"] is not None:
        if units in PER_METRE:
            got = rec["si_value"] * PER_METRE[units]
            want = float(text)
            ok = abs(got - want) <= 0.5 * 10 ** -decimals(text) + 1e-9
            return ("equal" if ok else "different"), f"{got:.4f} {units} vs {text}"
        feet = feet_inches(text)
        if feet is not None:
            # Printed to the nearest 1/256 inch, or to 1/32 where it says so.
            near = 1 / 64 if text.strip().endswith('/32"') else 1 / 512
            ok = abs(float(value) - float(feet)) * 12 <= near + 1e-9
            return ("equal" if ok else "different"), f"{float(value):.5f} ft vs {text}"
    if kind == "Angle" and units == "°" and isinstance(value, (int, float)):
        got = math.degrees(value)
        want = float(text.rstrip("°"))
        ok = abs(got - want) <= 0.5 * 10 ** -decimals(text) + 1e-9
        return ("equal" if ok else "different"), f"{got:.4f} vs {text}"
    if kind == "Number" and isinstance(value, (int, float)) and not isinstance(value, bool):
        ok = abs(value - float(text)) <= 0.5 * 10 ** -decimals(text) + 1e-9
        return ("equal" if ok else "different"), f"{value} vs {text}"
    if kind == "Material" or (kind or "").startswith("Family type"):
        got = "<By Category>" if value == -1 else label(rec)
        return ("equal" if got == text else "different"), f"{got!r} vs {text!r}"
    if kind == "Text":
        return ("equal" if value == text else "different"), f"{value!r} vs {text!r}"
    if kind == "Yes/No":
        got = "Yes" if value in (True, 1) else "No"
        return ("equal" if got == text else "different"), f"{value!r} vs {text!r}"
    return "not compared", f"{kind} {units}: {value!r} vs {text!r}"


def compare_file(info):
    """The tally of one report, and a line for each type or value that differs."""
    atoms, records = info.get("family_types") or [], info.get("family_type_records") or []
    tally, lines = Counter(), []
    by_name = {t["name"]: t for t in records}
    lone = records[0] if len(records) == 1 and records[0]["name"] is None else None
    for atom in atoms:
        rec = by_name.get(atom["name"]) or (lone if len(atoms) == 1 else None)
        if rec is None:
            tally["type not read"] += 1
            lines.append(f"type {atom['name']!r} not read")
            continue
        tally["types"] += 1
        values = {}
        for p in rec["parameters"]:
            values.setdefault(p["name"], p)
        for parameter in atom["parameters"]:
            name = parameter.get("display_name") or parameter["name"]
            got = values.get(name) or values.get(parameter["name"])
            if got is None:
                outcome, why = "not read", ""
            else:
                outcome, why = compare(parameter, got)
            tally[outcome] += 1
            if outcome == "different":
                lines.append(f"{atom['name']!r} {name}: {why}")
    return tally, lines


def main(paths):
    total = Counter()
    for path in paths:
        with open(path, encoding="utf-8") as f:
            tally, lines = compare_file(json.load(f))
        for line in lines:
            print(f"{path}: {line}")
        print(path, dict(tally))
        total += tally
    print("total", dict(total))


if __name__ == "__main__":
    main(sys.argv[1:])
