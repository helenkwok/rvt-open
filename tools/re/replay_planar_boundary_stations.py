#!/usr/bin/env python3
"""One-sided edges of a public saved mesh, before and after the planar station split.

A planar face of a saved mesh is cut into triangles; where one triangle uses a
boundary point that lies on a longer edge of the next, that edge is one-sided
and the closed body has a crack. This exports the public RE1 Mechanical model
(research/witness-registry.json, `ifc-ecs-re1-mechanical.rvt`) with two builds
of rvt-ifc and counts, for its element 439148, the edges of each
IfcTriangulatedFaceSet that only one triangle uses (and, apart, those more
than two use), with vertices welded by position at 1e-7, 1e-9 and 1e-10 ft. It also lists every face set of the model
whose triangles differ between the two builds.

Usage: replay_planar_boundary_stations.py BASE_RVT_IFC HEAD_RVT_IFC RE1-Mechanical.rvt WORK_DIR
Install tools/ci/requirements-ifc.txt first. Prints one JSON object.
"""
import collections
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

import ifcopenshell
import ifcopenshell.util.unit as unit

ROOT = Path(__file__).resolve().parents[2]
ELEMENT_TAG = "439148"
WELDS_FT = (1e-7, 1e-9, 1e-10)


def pin():
    registry = json.loads((ROOT / "research/witness-registry.json").read_text())
    return next(a for a in registry["artifacts"] if a["id"] == "ifc-ecs-re1-mechanical.rvt")


def export(binary, source, out):
    env = dict(os.environ, SOURCE_DATE_EPOCH="0", RVT_MESH_WORKERS="1")
    subprocess.run([str(binary), str(source), "-o", str(out)], env=env, check=True,
                   stdout=subprocess.DEVNULL)
    return ifcopenshell.open(str(out))


def owner(model, face_set):
    for representation in model.get_inverse(face_set):
        for definition in model.get_inverse(representation):
            for product in model.get_inverse(definition):
                if hasattr(product, "GlobalId"):
                    return product
    return None


def face_sets(model):
    """Every triangulated face set, keyed by its owner's Tag and its place among them."""
    out = {}
    seen = collections.Counter()
    for face_set in model.by_type("IfcTriangulatedFaceSet"):
        product = owner(model, face_set)
        tag = getattr(product, "Tag", None) or "?"
        out[(tag, seen[tag])] = (tuple(map(tuple, face_set.Coordinates.CoordList)),
                                 tuple(map(tuple, face_set.CoordIndex)))
        seen[tag] += 1
    return out


def edges(coords, triangles, tolerance):
    """With vertices within `tolerance` taken as one: the edges only one triangle
    uses, and those more than two use or two use the same way round (a face set
    can hold more than one surface of the element, which share such edges)."""
    origin = coords[0]
    key = [tuple(round((x - o) / tolerance) for x, o in zip(p, origin)) for p in coords]
    usage = collections.Counter()
    for t in triangles:
        a, b, c = (key[i - 1] for i in t)
        if len({a, b, c}) < 3:
            raise ValueError("collapsed triangle")
        usage.update(((a, b), (b, c), (c, a)))
    one_sided = other = 0
    for a, b in {tuple(sorted(e)) for e in usage}:
        uses = usage[a, b], usage[b, a]
        one_sided += sum(uses) == 1
        other += uses not in ((1, 1), (1, 0), (0, 1))
    return dict(one_sided=one_sided, nonmanifold=other)


def main(base, head, source, work):
    expected = pin()
    if hashlib.sha256(source.read_bytes()).hexdigest() != expected["sha256"]:
        raise SystemExit("not the pinned RE1 Mechanical model")
    work.mkdir(parents=True, exist_ok=True)
    sides = {}
    for name, binary in (("base", base), ("head", head)):
        model = export(binary, source, work / f"{name}.ifc")
        feet = 0.3048 / unit.calculate_unit_scale(model)
        sides[name] = (face_sets(model), feet)
    (before, feet), (after, _) = sides["base"], sides["head"]
    if before.keys() != after.keys():
        raise SystemExit("the two exports hold different face sets")
    changed = sorted(k for k in before if before[k] != after[k])
    element = {}
    for key in sorted(k for k in before if k[0] == ELEMENT_TAG):
        rows = []
        for side in (before, after):
            coords, triangles = side[key]
            rows.append(dict(triangles=len(triangles),
                             edges={f"{w:g}": edges(coords, triangles, w * feet) for w in WELDS_FT}))
        element[f"{key[0]}#{key[1]}"] = dict(
            base=rows[0], head=rows[1], coordinates_identical=before[key][0] == after[key][0])
    print(json.dumps(dict(element_tag=ELEMENT_TAG, face_sets=len(before),
                          changed_face_sets=[f"{t}#{i}" for t, i in changed],
                          element=element), indent=1))


if __name__ == "__main__":
    if len(sys.argv) != 5:
        raise SystemExit(__doc__)
    # Executables stay as given, so `./rvt-ifc` is not looked up on PATH as `rvt-ifc`.
    base, head, source, work = sys.argv[1:]
    main(base, head, Path(source), Path(work))
