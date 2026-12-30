"""The storey scorer, run on pairs of small IFC files: which storeys it takes as the same.

Needs IfcOpenShell, as tools/ci/requirements-ifc.txt installs it.
"""

import subprocess
import sys
from pathlib import Path

import ifcopenshell
import ifcopenshell.guid

SCORER = Path(__file__).resolve().parents[2] / "tools" / "re" / "storeys_vs_ifc.py"
LOW, HIGH, OTHER = (ifcopenshell.guid.new() for _ in range(3))
BY_GUID = "storeys matched by GlobalId"
SAME = "same storey as Revit's"
DIFFERENT = "a different storey from Revit's"


def write(path, storeys):
    """An IFC4 file of `storeys`, each (GlobalId, name, Tags of its walls), 3 apart in height."""
    model = ifcopenshell.file(schema="IFC4")
    for rank, (guid, name, tags) in enumerate(storeys):
        storey = model.create_entity("IfcBuildingStorey", GlobalId=guid, Name=name, Elevation=3.0 * rank)
        walls = [model.create_entity("IfcWall", GlobalId=ifcopenshell.guid.new(), Tag=tag) for tag in tags]
        model.create_entity(
            "IfcRelContainedInSpatialStructure",
            GlobalId=ifcopenshell.guid.new(),
            RelatedElements=walls,
            RelatingStructure=storey,
        )
    model.write(str(path))
    return str(path)


def score(tmp_path, ours, revit):
    """The lines the scorer prints for `ours` against `revit`, spaces collapsed."""
    files = [write(tmp_path / "ours.ifc", ours), write(tmp_path / "revit.ifc", revit)]
    run = subprocess.run([sys.executable, str(SCORER), *files], capture_output=True, text=True, check=True)
    return [" ".join(line.split()) for line in run.stdout.splitlines()]


def test_storeys_under_other_names_match_by_global_id(tmp_path):
    # Wall 3 is on the high storey here and on the low one in Revit's file.
    ours = [(LOW, "Level 1", ["1"]), (HIGH, "Level 2", ["2", "3"])]
    lines = score(tmp_path, ours, [(LOW, "Ground", ["1", "3"]), (HIGH, "First", ["2"])])
    assert f"2 {BY_GUID}, their names being others in Revit's export" in lines
    assert f"2 {SAME}" in lines
    assert f"1 {DIFFERENT}" in lines
    # The matched storey is ranked in Revit's list too.
    assert "1 IfcWall | - | +1" in lines


def test_a_name_that_revit_has_goes_before_the_global_id(tmp_path):
    # Each file's names are on the other's GlobalIds.
    lines = score(tmp_path, [(LOW, "A", ["1"]), (HIGH, "B", ["2"])], [(HIGH, "A", ["1"]), (LOW, "B", ["2"])])
    assert f"2 {SAME}" in lines
    assert not any(BY_GUID in line for line in lines)


def test_a_storey_with_neither_in_revit_stays_different(tmp_path):
    lines = score(tmp_path, [(OTHER, "Level 1", ["1"])], [(LOW, "Ground", ["1"])])
    assert f"1 {DIFFERENT}" in lines
    assert "1 IfcWall | - | not in Revit's" in lines
    assert not any(BY_GUID in line for line in lines)


def test_storeys_that_share_a_name_in_revit_stay_apart(tmp_path):
    # Revit's file calls two storeys "Floor", and has walls 1 and 2 the other way round.
    ours = [(LOW, "Level 1", ["1"]), (HIGH, "Level 2", ["2"]), (OTHER, "Level 3", ["3"])]
    lines = score(tmp_path, ours, [(LOW, "Floor", ["2"]), (HIGH, "Floor", ["1"]), (OTHER, "Roof", ["3"])])
    assert f"2 {DIFFERENT}" in lines
    # The storey whose name there is its own is still matched.
    assert f"1 {BY_GUID}, their names being others in Revit's export" in lines
    assert f"1 {SAME}" in lines
