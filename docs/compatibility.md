# Compatibility matrix

What rvt-open can and cannot do today, grouped by Revit release, file type, decoded element class, and IFC4 export detail. Every row here is checked against current source code. If a claim in this file disagrees with the source, the source wins and this file is wrong. For the shorter user-facing status summary, see [`docs/status.md`](status.md).

Scope sources:

- Version gates: [`src/basic_file_info.rs`](../src/basic_file_info.rs), [`src/streams.rs`](../src/streams.rs), [`src/walker.rs`](../src/walker.rs), [`tests/common/mod.rs`](../tests/common/mod.rs).
- File-type support: [`src/reader.rs`](../src/reader.rs), [`src/lib.rs`](../src/lib.rs), [`src/bin/*.rs`](../src/bin/).
- Decoder registry: [`src/elements/mod.rs`](../src/elements/mod.rs) `all_decoders()`.
- IFC emission: [`src/ifc/category_map.rs`](../src/ifc/category_map.rs), [`src/ifc/from_decoded.rs`](../src/ifc/from_decoded.rs), [`src/ifc/entities.rs`](../src/ifc/entities.rs).

## 1. Format versions supported

Integration corpus: Autodesk's public `rac_basic_sample_family` RFA, one file per Revit release 2016 through 2027, exercised by [`tests/samples.rs`](../tests/samples.rs) via `ALL_YEARS = [2016..=2027]` in [`tests/common/mod.rs`](../tests/common/mod.rs). Revit 2015 has no file in it; it is read from Autodesk's six 2015 sample projects, as 2027 projects are from its five 2027 ones (pinned in [`research/autodesk-sample-projects.tsv`](../research/autodesk-sample-projects.tsv) and read by Measure).

| Revit release | `BasicFileInfo` year | `Partitions/NN` marker | OLE + schema + metadata | Schema-directed walker (ADocument) |
|---|---|---|---|---|
| 2008 to 2014 | 2010 to 2014 stated; 2008 and 2009 the build year plus one | none in the corpus | partial, outside the 1.0 range: the container, streams, schema (no GUID lists before 2014) and `BasicFileInfo` on local closed-source files only | not measured |
| 2015 | 2015 | none in the corpus | partial: the container, streams, schema and `BasicFileInfo` on the sample projects; PartAtom and the preview are not measured | not measured |
| 2016 | 2016 | Partitions/58 | full | partial |
| 2017 | 2017 | Partitions/60 | full | partial |
| 2018 | 2018 | Partitions/61 | full | partial |
| 2019 | 2019 | Partitions/62 | full | partial |
| 2020 | 2020 | Partitions/63 | full | partial |
| 2021 | 2021 | Partitions/64 | full | partial |
| 2022 | 2022 | Partitions/65 | full | partial |
| 2023 | 2023 | Partitions/66 | full | partial |
| 2024 | 2024 | Partitions/67 | full | full |
| 2025 | 2025 | Partitions/68 | full | full |
| 2026 | 2026 | Partitions/69 | full | full |
| 2027 | 2027 | Partitions/70 | full; 325 schema fields carry a flag whose meaning is not measured | not measured |

Column definitions:

- **OLE + schema + metadata**: opens the CFB container, reads all 13 invariant streams, decompresses `Formats/Latest`, parses the whole page-stripped class schema (4,126 classes, 11,562 fields on the 2024 sample, all but 2 or 3 fields per release type-classified, 2027's flagged fields by their base type, and as zero-width in instances), extracts `BasicFileInfo` (version / build / GUID / path / locale), parses `PartAtom` XML, extracts the `RevitPreview4.0` PNG thumbnail, decodes `Contents`, and decodes the 167-byte `Global/PartitionTable` invariant. This column is `full` on every release from 2016 to 2027; on 2015 it is partial, as its row says.
- **Schema-directed walker**: `walker::read_adocument` locates the `ADocument` entry point in `Global/Latest` and walks all declared fields. Reliable on Revit 2024–2026. Returns `Ok(None)` on 2016–2023 when the entry-point detector can't find a high-confidence offset (see `walker.rs`). This is also the bridge the Layer-5b per-class decoders depend on at runtime against real files.

The same releases, with the support-matrix rows that rate their projects and family files, are the `releases` table of [`docs/support-matrix.json`](support-matrix.json), which `tests/support_matrix.rs` pins to `rvt::capability` and the family corpus.

On the 2015 and 2027 sample projects `rvt-info` reads every file, and their elements export experimentally ([`docs/status.md`](status.md)); 2015 has no family in the corpus, so its family-corpus columns are not measured. Before 2015, a public 2014 family is measured, and Revit 2008 to 2014 files open on local closed-source files only, outside the 1.0 range (2015 to 2027) (see the limitations below); after 2027 nothing is. The schema parser and compression path are likely to still work on near-future releases because the gzip and `Formats/Latest` framing have not changed in a decade, but nothing is claimed outside `[2015, 2027]` beyond that 2014 family.

## 2. File type support

All four extensions share the same Microsoft Compound File Binary container, the same stream layout, and the same schema. [`RevitFile::open`](../src/reader.rs) dispatches purely on the CFB magic `D0 CF 11 E0 A1 B1 1A E1`, not on the extension, so the same code path handles all four.

| Type | Extension | Read | IFC4 export |
|---|---|---|---|
| Project | `.rvt` | yes | partial: spatial tree/diagnostics; typed elements depend on decoded coverage |
| Family | `.rfa` | yes | a valid scaffold (IfcProject and spatial tree); a supported standalone Revit 2020 family's one visible positive revolution exports as an analytic solid, confirmed against Revit's own IFC; no other family geometry is exported or measured |
| Project template | `.rte` | same code, not measured: no `.rte` is in any corpus | not measured |
| Family template | `.rft` | same code, not measured: no `.rft` is in any corpus | not measured |

Notes:

- The 12-release family corpus is `.rfa` only. Project files are the synthetic `corpus/tier1/` projects, the licensed models of [`reference-models.md`](reference-models.md) and Autodesk's sample projects; no `.rte` or `.rft` file is measured, and nothing is claimed about `.rvt`-specific streams that do not appear in families (worksharing metadata, linked-model tables, transmission data beyond the already-decoded `TransmissionData`).
- The CLI binaries (`rvt-info`, `rvt-analyze`, `rvt-schema`, `rvt-history`, `rvt-diff`, `rvt-corpus`, `rvt-dump`, `rvt-doc`, `rvt-ifc`) accept any of the four extensions without special-casing.

## 3. Element class decode coverage

**81 classes are registered today, each through `SimpleDecoder`.** Counted directly from [`src/elements/mod.rs`](../src/elements/mod.rs) `all_decoders` (81 entries; no test pins the number, since the decoders' synthesized-byte tests were removed and the per-class decoder structs went with the unused typed views). Production `walker::iter_elements` prefers typed decoders for `MVP_TYPED_CLASSES`, merges ArcWall partition recovers, and merges partition MVP Level/Material / 2024/2025 element-record Wall/Door/Window/Column/Floor/BuildingPad instances and the product categories (furniture, casework, plumbing fixtures, specialty equipment, ceilings, curtain-wall mullions and panels, railings, wall sweeps, ducts, pipes and their fittings); other registered classes still use generic `decode_instance`. On the 76 files Measure reads (the family corpus 2014 to 2026, the reference models and Autodesk's sample projects 2015 to 2027), the `Global/Latest` schema path yields no production row: every element comes from `Partitions/*` records. Grouped by domain below.

**Partial on real project files:** ArcWall, Level and Material can surface from `Partitions/*` via fail-closed recovers. The 2024 rows read as an `ArcWallRectOpening` index do not: they name system elements, not openings. Schema-field Wall instances and typed Door/Window host binding from arbitrary projects remain unsolved (measured negative on the magnetar corpora). Floor/Room storey bind via Level ElementIds is idle (measured negative). See [`docs/status.md`](status.md).

Each decoder takes schema-directed instance bytes (from `walker::decode_instance`) and refuses a schema entry for any other class. Typed Rust views over the decoded fields exist for `Level` ([`level.rs`](../src/elements/level.rs)), `Wall` and `WallType` ([`wall.rs`](../src/elements/wall.rs)), `Floor` ([`floor.rs`](../src/elements/floor.rs)), `Door` and `Window` ([`openings.rs`](../src/elements/openings.rs)), `Room`, `Area` and `Space` as one `Zone` ([`zones.rs`](../src/elements/zones.rs)) and `Material` ([`styling.rs`](../src/elements/styling.rs)); `ParameterValue` reads the `AProperty*` carriers ([`parameters.rs`](../src/elements/parameters.rs)). Every other registered class decodes to the generic field list with no typed view. No test exercises the views' projections on synthesized bytes: those suites were deleted. Community-corpus open/scaffold checks do not exercise these typed projections on real project instance data.

### Structural (7)

`Column`, `StructuralColumn`, `Beam`, `StructuralFraming`, `StructuralFoundation`, `Rebar`, `ReferencePlane`.

### Architectural — host + opening (14)

`Wall`, `WallType`, `Floor`, `FloorType`, `Roof`, `RoofType`, `Ceiling`, `CeilingType`, `Door`, `Window`, `CurtainWall`, `CurtainGrid`, `CurtainMullion`, `CurtainPanel`.

### Architectural — circulation + zoning (7)

`Stair`, `StairType`, `Railing`, `RailingType`, `Room`, `Area`, `Space`.

### Furnishings + generic (6)

`Furniture`, `FurnitureSystem`, `Casework`, `Mass`, `GenericModel`, `FamilyInstance`.

### Datum + site + levels (6)

`Level`, `Grid`, `GridType`, `BasePoint`, `SurveyPoint`, `ProjectPosition`.

A project's site (`GeoLocation`, `GeoSite`) is read by `rvt::georeference`:
its latitude and longitude and where its internal coordinates sit in its
shared ones. `rvt-info --site` reports it (`RevitFile::site_location`), and
the IFC export writes it on `IfcSite` as Revit's export does.

### Styling (4)

`Material`, `FillPattern`, `LinePattern`, `LineStyle`.

### Project organization (7)

`Category`, `Subcategory`, `Phase`, `DesignOption`, `Workset`, `Revision`, `Symbol`.

### Drafting + views (4)

`View`, `Sheet`, `Schedule`, `ScheduleView`. (ReferencePlane is counted under Structural above because its primary consumer is layout, not drafting views.)

### Annotations (4)

`Dimension`, `Tag`, `TextNote`, `Annotation`.

### Parameters and value carriers (11)

- `ParameterElement`, `SharedParameter`.
- `AProperty`, `APropertyBoolean`, `APropertyInteger`, `APropertyEnum`, `APropertyDouble1`, `APropertyDouble3`, `APropertyFloat`, `APropertyFloat3`, `APropertyString` ([`parameters.rs`](../src/elements/parameters.rs)).
- The value-carrier classes are building blocks for parameter extraction: `ParameterValue` types a carrier's value and `StorageType` names its storage kind. Real-file parameter recovery still depends on the object-graph and partition-record linkage described in [`docs/status.md`](status.md). The Global/Latest AProperty carriers are still not joined to host elements; `rvt-elements` and Python's `decoded_elements` list each element's saved parameters from its native record instead, on Revit 2023 to 2027 files, with built-in parameters carrying their id only.

### MEP — mechanical / electrical / plumbing (11)

- Electrical: `ElectricalEquipment`, `ElectricalFixture`, `LightingFixture`, `LightingDevice`.
- Mechanical: `Duct`, `DuctFitting`, `MechanicalEquipment`.
- Plumbing: `Pipe`, `PipeFitting`, `PlumbingFixture`.
- Generic MEP: `SpecialtyEquipment`.

Group sum: 7 + 14 + 7 + 6 + 6 + 4 + 7 + 4 + 4 + 11 + 11 = **81**, matching `all_decoders().len()`.

## 4. IFC4 export coverage

The bridge [`ifc::build_ifc_model`](../src/ifc/from_decoded.rs) maps each decoded element to an `IfcEntity::BuildingElement`, and [`ifc::write_step`](../src/ifc/step_writer.rs) serialises the model as an IFC4 STEP file. A fixed spatial hierarchy (`IfcProject` → `IfcSite` → `IfcBuilding` → `IfcBuildingStorey`) always ships; per-element shape / material / property-set emission is per-class.

Column definitions:

- **IFC entity + placement**: a valid `IfcWall` / `IfcSlab` / … is constructed and wired to the storey via `IfcRelContainedInSpatialStructure`. Always yes for every Revit class that has a mapping in [`category_map.rs`](../src/ifc/category_map.rs); unknown classes fall back to `IfcBuildingElementProxy` rather than being dropped.
- **Extruded geometry**: an `IfcRectangleProfileDef` + `IfcExtrudedAreaSolid` + `IfcShapeRepresentation` + `IfcProductDefinitionShape` chain is emitted and attached to the element's `Representation` slot, iff the caller supplies an `Extrusion` via one of the helpers in [`from_decoded.rs`](../src/ifc/from_decoded.rs) (`wall_extrusion`, `slab_extrusion`). The helpers exist for the classes marked "yes"; they do not exist for the classes marked "no helper". The solid's `Position` is the project-level identity placement: the element translation is carried once, by the element's own `IfcLocalPlacement`, so a consumer composing `ObjectPlacement × Position` lands on the element instead of twice past it.
- **Material association**: an `IfcMaterial` + `IfcRelAssociatesMaterial` is emitted iff the caller populates `BuilderOptions.materials` and sets `ElementInput.material_index`. For compound hosts, `ElementInput.material_layer_set_index` routes through an `IfcMaterialLayerSet` + `IfcMaterialLayerSetUsage` chain; for profile-driven members, `material_profile_set_index` routes through `IfcMaterialProfileSet` + `IfcMaterialProfileSetUsage`. Precedence order is `profile_set > layer_set > single material` — whichever is set wins.
- **Property set**: an `IfcPropertySet` + `IfcPropertySingleValue` + `IfcRelDefinesByProperties` is emitted for each `PropertySet` the caller puts in `ElementInput.property_sets`, typically from a dedicated helper (`wall_property_set`, `window_property_set`). Both helpers write a set of rvt-open's naming (`RvtWall`, `RvtWindow`): IFC reserves the `Pset_` prefix and each standard set's properties for buildingSMART's definitions. Quantity-typed properties route through `IfcQuantityArea` / `IfcQuantityVolume` / `IfcQuantityCount` / `IfcQuantityTime` / `IfcQuantityWeight`, with Imperial-to-SI conversion done at emission time (square-feet → m², cubic-feet → m³, pounds → kg).
- **Opening / fill**: for doors / windows, iff the caller sets `host_element_index` and `extrusion` on the opening, the writer emits `IfcOpeningElement` + `IfcRelVoidsElement` (host → opening) + `IfcRelFillsElement` (opening → door/window).

| Revit class | IFC entity | Placement + storey | Extrusion helper | Material assoc | Property set | Opening / fill |
|---|---|---|---|---|---|---|
| Level | IfcBuildingStorey | built-in | n/a | n/a | n/a | n/a |
| Grid | IfcGrid | yes | no helper | n/a | n/a | n/a |
| Wall | IfcWall (NOTDEFINED) | yes | yes (`wall_extrusion`) | yes | yes (`wall_property_set`) | n/a |
| CurtainWall | IfcCurtainWall | yes | no helper | no helper | no helper | n/a |
| Door | IfcDoor (DOOR) | yes | caller-supplied | yes | no helper | yes |
| Window | IfcWindow (WINDOW) | yes | caller-supplied | yes | yes (`window_property_set`) | yes |
| Floor | IfcSlab (FLOOR) | yes | yes (`slab_extrusion`) | yes | no helper | n/a |
| Roof | IfcRoof | yes | no helper | yes | no helper | n/a |
| Ceiling | IfcCovering (CEILING) | yes | no helper | yes | no helper | n/a |
| Stair | IfcStair | yes | no helper | yes | no helper | n/a |
| Railing | IfcRailing | yes | no helper | yes | no helper | n/a |
| Ramp | IfcRamp | yes | no helper | yes | no helper | n/a |
| Column | IfcColumn (COLUMN) | yes | no helper | yes | no helper | n/a |
| StructuralColumn | IfcColumn (COLUMN) | yes | no helper | yes | no helper | n/a |
| StructuralFraming | IfcBeam (BEAM); in the production export (`rvt-ifc`), of stored usage 8 or 12, IfcMember (12 with BRACE), and on a Revit 2026 save, of usage 4 JOIST and of usage 5 IfcMember PURLIN: `build_ifc_model` maps by class alone | yes | no helper | yes | no helper | n/a |
| StructuralFoundation | IfcFooting; a floor of the category is `IfcSlab` (`BASESLAB`), and on saves of 2024 to 2027 so is a family instance of it, and a wall foundation is `IfcFooting` `STRIP_FOOTING`; on saves of 2015 to 2023 a wall foundation is `IfcFooting` `STRIP_FOOTING` too, from its native record, and a family instance stays `IfcFooting`, as Revit 2015's export writes it | yes | no helper | yes | no helper | n/a |
| Rebar | IfcReinforcingBar | yes | no helper | yes | no helper | n/a |
| Room | IfcSpace (SPACE) | yes | no helper | n/a | no helper | n/a |
| Area | IfcSpace | yes | no helper | n/a | no helper | n/a |
| Space | IfcSpace | yes | no helper | n/a | no helper | n/a |
| Furniture | IfcFurniture | yes | no helper | yes | no helper | n/a |
| FurnitureSystem | IfcSystemFurnitureElement | yes | no helper | yes | no helper | n/a |
| Casework | IfcFurniture | yes | no helper | yes | no helper | n/a |
| LightingFixture | IfcLightFixture | yes | no helper | yes | no helper | n/a |
| LightingDevice | IfcBuildingElementProxy | yes | no helper | yes | no helper | n/a |
| ElectricalEquipment | IfcBuildingElementProxy | yes | no helper | yes | no helper | n/a |
| ElectricalFixture | IfcBuildingElementProxy | yes | no helper | yes | no helper | n/a |
| MechanicalEquipment | IfcBuildingElementProxy | yes | no helper | yes | no helper | n/a |
| Duct | IfcDuctSegment | yes | no helper | yes | no helper | n/a |
| DuctFitting | IfcDuctFitting | yes | no helper | yes | no helper | n/a |
| Pipe | IfcPipeSegment | yes | no helper | yes | no helper | n/a |
| PipeFitting | IfcPipeFitting | yes | no helper | yes | no helper | n/a |
| PlumbingFixture | IfcSanitaryTerminal | yes | no helper | yes | no helper | n/a |
| SpecialtyEquipment | IfcBuildingElementProxy | yes | no helper | yes | no helper | n/a |
| Mass | IfcBuildingElementProxy | only with an "Export to IFC As" value | no helper | n/a | no helper | n/a |
| GenericModel | IfcBuildingElementProxy | yes | no helper | n/a | no helper | n/a |
| (unknown class) | IfcBuildingElementProxy | yes | n/a | n/a | n/a | n/a |

Notes:

- The `PredefinedType` values in the IFC-entity column are the mapping's, not the IFC4 enum's closest reading. Where a recorded edge shows what the authoring witness chose, the table follows it: Revit's own export of the 2024 Core Interior project writes `.NOTDEFINED.` on all 360 walls, `.SPACE.` on all 116 spaces, `.DOOR.` on all 132 doors and `.WINDOW.` on all 6 windows, so those are the values rvt-open writes, but for a wall, which takes its own or its type's "IFC Predefined Type" where that is an `IfcWallTypeEnum` enumerator. On Revit 2024 and later an element whose partitions hold different values for one of Revit's export parameters takes its current copy's (the BIM4LCA permit files edit a wall's, a wall type's or a space's value after the first save). `Area` / `Space` / `GenericModel` stay `$` — no edge records the witness's answer for them, and inventing one would be a claim.
- "Yes (mapped; decoder pending)" rows: the class has a category-map entry and would pass through the bridge if a decoder existed, but no `ElementDecoder` for the class is registered in `all_decoders()` today, so the bridge never sees a decoded instance to map. See §3 MEP note.
- `Rebar` and Revit's Structural Beam Systems have a category-map entry or an IFC mapping and no reader produces them from a file. The files hold them as frames (346 `Rebar` frames on each of Autodesk's `rst_basic` samples of 2020 to 2027, 3 placed Furniture Systems frames on each `rac_basic`, 16 beam-system frames on each `rst_basic` and 1 on each `rac_advanced`), but no Revit export measured holds a reinforcing bar, and the one export of a project with a beam system omits it along with all its framing, so neither is added. Furniture Systems are read and written as `IfcSystemFurnitureElement` with no `PredefinedType`, the class of Revit's own IFC4 export of the 2018 `rac_basic`, on the evidence of one project and 3 elements.
- A foundation family instance's `IfcSlab` `PredefinedType` in Revit's own exports appears to follow the exporter's age. A forum user's export of Autodesk's `rac_basic`, whose header names Revit 2017 and exporter 17.4.0.0 (pinned in [`research/rac-basic-2018-export.tsv`](../research/rac-basic-2018-export.tsv)), writes the project's 22 pile caps and piles as `IfcSlab` `FLOOR`, and so, as reported publicly by a user who keeps the files, does Revit 2020 an isolated footing; Revit 2024 writes such instances as `BASESLAB`. The project's one foundation slab, a floor, is `BASESLAB` in the older export too. Autodesk's exporter source falls back to `FLOOR` where Revit's class table, which is not in that source, gives a slab no type, so the older table most likely had none for these; when it changed is not known. rvt-open does not write `FLOOR` for a foundation: it writes `BASESLAB` on saves of 2024 to 2027 (on a 2027 save, on the type only), as Revit 2024 does, and keeps `IfcFooting` for a family instance on saves of 2015 to 2023.
- The units slot is populated via `BuilderOptions.units` (typically from `RvtDocExporter::build_unit_list`) and emits as `IfcUnitAssignment`. Classifications (OmniClass / Uniformat from `PartAtom`) emit as `IfcClassification` + `IfcClassificationReference`.
- The STEP writer is deterministic under `write_step_with_options(model, StepOptions { timestamp })` — a fixed `timestamp` produces byte-identical output across runs. Unicode escaping is ISO-10303-21-correct (BMP `\X2\HHHH\X0\`, supplementary `\X4\HHHHHHHH\X0\`, backslash doubled, control chars `\X\HH`).
- A committed sample IFC output lives at [`tests/fixtures/synthetic-project.ifc`](../tests/fixtures/synthetic-project.ifc), built from synthesized inputs by [`tests/ifc_synthetic_project.rs`](../tests/ifc_synthetic_project.rs) (`DUMP_IFC=1` regenerates it). No IFC schema check runs on the committed file itself: `tests/json_schema_contracts.rs` only compares it with the structural fixture through `rvt-ifc-compare` and validates that report against its schema. `tools/check-local.sh --ifcopenshell` runs the schema-arity check on fresh exports of the tier-1 projects, and CI validates fresh exports of the tier-1 and real projects ([`validation-evidence.md`](validation-evidence.md)).

## 5. Known limitations

- **Typed elements come from the partition element records only.** Revit 2023 to 2025 projects export typed elements from their element records, measured against Revit's own exports, and 2015 to 2022, 2026 and 2027 ones do experimentally ([`docs/status.md`](status.md)). No test exercises the 81 registered schema decoders or their typed views (the synthesized-byte suites were deleted), and schema-field walls and opening-index doors and windows stay unsupported.
- **A file that kept an older release's schema is read as that release, unmeasured here.** A project saved by Revit 2024 to 2027 can carry the schema of a release it passed through. The readers take that release when the file's schema matches one measured (a 2024 to 2027 element-record marker, or a 2015 to 2023 release's class tags) and it is older than the saving release (`RevitFile::layout_release`); a schema that matches none still reads nothing. No local file carries an older release's schema, so the counts are a field report's, not this repository's.
- **Read and export only**. rvt-open reads Revit files; it does not create or change them.
- **Before Revit 2015, only local closed-source files, outside the 1.0 range (2015 to 2027)**. Revit 2015 is read from Autodesk's six 2015 sample projects, and their elements export experimentally. Of Revit 2014, a public family file (Stertil, pinned in `research/public-families.tsv`) opens and its schema and ElemTable read. Revit 2008 to 2013 files open, and 2011 to 2014 projects export their elements experimentally, measured on local files that are closed source and cannot be published: the only same-model pair is a 2013 copy of Autodesk's `rac_advanced` sample against its 2015 copy. Revit 2008 to 2010 projects export their elements experimentally too, with no copy of the same model to check them against.
- **No IFC2X3 or IFC4.3 export**. The STEP writer targets IFC4 only. The category map is structured to make a future IFC2X3 / IFC4.3 swap a table replacement, but it has not been swapped.
- **No encrypted or password-protected files**. Revit's "Protected" models use a wrapper format this library does not attempt to strip. CFB open will succeed on the outer container but inner streams will be gibberish.
- **Links are listed, not followed**. `.rvt` projects can carry references to external `.rvt` / `.ifc` / `.dwg` / `.rcp` / image and PDF files. `rvt::links` and `rvt-info --links` list every link and import with what the Manage Links dialog shows (text: each placement's origin and x axis; `--json`: each placement's whole transform), from the `TransmissionData` stream and the model's own link objects, measured against Revit's API on the public samples (Autodesk 2018 to 2027, Snowdon Towers, BIM4LCA). No public sample holds a point cloud, topography link, coordination model, PDF or linked image, so those are read by their classes but not measured. The status read is the saved status, the load state the file recorded when it was last saved; the authoring tool shows the status it finds when it opens the file, which can differ (on 2 of the 57 Revit links measured against Revit's API the two differ). The library does not open the linked files itself.
- **MEP geometry**. Pipes are drawn as their cylinders where both ends are proven (all 69 of RE1's, Revit 2025, and all 12 of the BIM4LCA office's, Revit 2024, are Revit's, radius, axis ends and length to 0.00001 ft). Ducts, fittings and the other MEP elements keep their element record's bounding box, and the export diagnostics say so ([evidence page, "What does not work yet"](evidence.md#what-does-not-work-yet)).
- **Annotation geometry**. The 4 annotation classes (`Dimension`, `Tag`, `TextNote`, `Annotation`) decode as generic field lists, with no typed view, and do not yet render 2D annotation graphics into IFC presentation layers. Drawn sheets therefore export as `IfcAnnotation` shells without the witness-line / leader / dimension-string geometry that a plotted sheet would need.
- **Schema-directed walker is partial on 2016–2023**. See §1. The stream layout and entry-point heuristics differ pre-2024; `read_adocument` returns `Ok(None)` when it can't find a high-confidence offset instead of returning possibly-wrong fields.
- **Geometry is exact only where its bytes are decoded**. On Revit 2024 and 2025 projects, walls, floors, columns, roofs, ceilings, stairs, rooms and pipes are drawn from their records, measured against Revit's own exports ([evidence page, "What rvt-open reads from real projects"](evidence.md#what-rvt-open-reads-from-real-projects)). Beams, tread landings (a monolithic landing stays its box) and a sketch's arcs on Revit 2025 are drawn from their records too, but held to the same project's 2024 save alone, which cannot catch an error that save shares: none of the 28 Revit 2025 models read (the 24 R2025 sample models and RE1's four) holds a beam or a tread landing, and none of the 25 counted with Revit's own 2025 exports (the 24 R2025 sample models and RE1 Architecture) holds a floor, ceiling or roof sketch with an arc, so no Revit export checks them. On Revit 2026 and 2027 projects beams, stair runs, tread landings (a monolithic landing stays its box) and the floors, ceilings and slabs drawn from sketch lines, with shaft voids cut from floors and ceilings, are drawn from their records too (held to the same project's 2024 and 2025 saves, which cannot catch an error those saves share, and not scored against Revit's export of a 2026 or 2027 file, except one stair flight); roofs keep the record-box solve as on `main`, without their slope, so a sloped roof can still be a level block. Elsewhere a body is the element record's bounding box, and the export diagnostics say so. Every family instance that would be a box is drawn from the mesh Revit saved for display by default on Revit 2014 to 2027, where the whole mesh decodes (`--no-saved-meshes` keeps the boxes), and so, on Revit 2024 to 2027, is a wall that embeds a curtain wall where Revit has raised its base; `--family-extrusions` (opt-in, implies `--saved-meshes`) then draws an instance whose family's extrusions reproduce its mesh as extruded profiles, writing every arc as the arc, whatever its radius. The Extrusion helpers in [`from_decoded.rs`](../src/ifc/from_decoded.rs) remain the bridge for caller-supplied dimensions.
- **Saved graphics resource limit**. IFC export reads up to 1,000,000 field values per saved-graphics graph by default. A positive `rvt-ifc --saved-mesh-graph-values <count>` or `ExportOptions::with_saved_mesh_limits` sets the per-graph limit for that export. A graph over the limit keeps its usual fallback. The selected scope and the other reading limits still apply.
- **Parcel of unparsed streams**. `Global/DocumentIncrementTable`, `Global/History`, `Global/ContentDocuments`, and `Partitions/NN` chunks beyond the first are enumerated and decompressed but their internal framing is only partially reverse-engineered (see recon report §Q6 and §Q7).
