"""A window's false IsExternal is put down to Revit's type cache only where the export shows it.

Runs the property set scorer on small IFC files written here. A parameter named IsExternal on a window
comes before the exporter's cache, so two windows of one type can hold true and false of their own.
Needs IfcOpenShell, as tools/ci/requirements-ifc.txt installs it.
"""

import subprocess
import sys
from pathlib import Path

import ifcopenshell
import ifcopenshell.guid
import pytest

SCORER = Path(__file__).resolve().parents[2] / "tools" / "re" / "psets_vs_ifc.py"
WINDOW = ("IfcWindow", "IfcWindowType", "Pset_WindowCommon")
PROXY = ("IfcBuildingElementProxy", "IfcBuildingElementProxyType", "Pset_BuildingElementProxyCommon")


def write(path, values, kind=WINDOW, on_type=None, wall=True, own=None):
    """An IFC4 file of one type's elements, tagged 1, 2, ..., with IsExternal `values`. A window fills
    an opening of a wall that is external where `wall`. `own`: Revit's own parameter sets are shown, with the value among them where "value"."""
    entity, type_entity, pset_name = kind
    f = ifcopenshell.file(schema="IFC4")
    metre = f.create_entity("IfcSIUnit", UnitType="LENGTHUNIT", Name="METRE")
    units = f.create_entity("IfcUnitAssignment", Units=[metre])
    f.create_entity("IfcProject", GlobalId=ifcopenshell.guid.new(), UnitsInContext=units)

    def root(name, **fields):
        return f.create_entity(name, GlobalId=ifcopenshell.guid.new(), **fields)

    def pset(name, value, prop="IsExternal"):
        nominal = None if value is None else f.create_entity("IfcBoolean", value)
        flag = f.create_entity("IfcPropertySingleValue", prop, None, nominal)
        return root("IfcPropertySet", Name=name, HasProperties=[flag])

    def give(product, *args):
        root("IfcRelDefinesByProperties", RelatedObjects=[product], RelatingPropertyDefinition=pset(*args))

    sets = None if on_type is None else [pset(pset_name, on_type)]
    element_type = root(type_entity, Name="T", Tag="100", HasPropertySets=sets)
    host = root("IfcWall", Tag="200")
    give(host, "Pset_WallCommon", wall)
    elements = []
    for tag, value in enumerate(values, 1):
        element = f.create_entity(entity, GlobalId=f"{tag:022}", Tag=str(tag))
        elements.append(element)
        give(element, pset_name, value)
        if own:
            give(element, "Identity Data", True, "Mark")
        if own == "value":
            give(element, "Other", value)
        if entity == "IfcWindow":
            opening = root("IfcOpeningElement")
            root("IfcRelVoidsElement", RelatingBuildingElement=host, RelatedOpeningElement=opening)
            root("IfcRelFillsElement", RelatingOpeningElement=opening, RelatedBuildingElement=element)
    root("IfcRelDefinesByType", RelatedObjects=elements, RelatingType=element_type)
    f.write(str(path))


def score(tmp_path, values, kind=WINDOW, **revit):
    """The scorer's line on the elements' IsExternal, and whether it counts any apart, where rvt-open
    has every element external and Revit's export has `values` and a false type object."""
    ours, theirs = tmp_path / "ours.ifc", tmp_path / "revit.ifc"
    write(ours, [True] * len(values), kind)
    write(theirs, values, kind, on_type=False, **revit)
    run = subprocess.run([sys.executable, str(SCORER), str(ours), str(theirs)], capture_output=True, text=True)
    assert run.returncode == 0, run.stderr
    lines = run.stdout.splitlines()
    line = next(line.strip() for line in lines if line.strip().startswith(f"{kind[2]}.IsExternal: "))
    return line.split(": ", 1)[1], "elements after the first of a type" in run.stdout


@pytest.mark.parametrize(
    "case",
    [
        dict(values=[True, False], own="value"),
        dict(values=[True, False]),
        dict(values=[True, False], own="shown", wall=False),
        dict(values=[False, True], own="shown"),
        dict(values=[True, False], own="shown", kind=PROXY),
    ],
    ids=["own parameter", "Revit's sets not shown", "host not external", "before the first external one", "proxy"],
)
def test_a_false_the_cache_does_not_explain_is_scored(tmp_path, case):
    line, apart = score(tmp_path, **case)
    assert "equal 1, different 1," in line
    assert not apart


@pytest.mark.parametrize("beside", [False, True], ids=["in the export", "in the model's export with Revit's sets"])
def test_a_false_the_cache_gives_is_counted_apart(tmp_path, beside):
    values = [True, False, False]
    if beside:
        write(tmp_path / "revit.revit-sets.ifc", values, on_type=False, own="shown")
    line, apart = score(tmp_path, values, own=None if beside else "shown")
    assert line == "1, equal 1, different 0, missing 0"
    assert apart


def test_an_is_external_without_a_value_is_read(tmp_path):
    line, apart = score(tmp_path, [True, None], wall=None)
    assert "equal 1, different 1," in line
    assert not apart
