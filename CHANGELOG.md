# Changelog

All notable changes will be documented here. This project follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[semver](https://semver.org/spec/v2.0.0.html). Changes on `main` since the
last release are also in [`changelog.d/`](changelog.d/README.md), as
fragments a release moves into this file.

## [Unreleased]

## [0.2.0] — 2026-12-18

CLI archives for Linux (x86_64, arm64), macOS (Apple silicon, Intel) and
Windows (x86_64) and the browser package `rvt-open-wasm-v0.2.0.tar.gz`, each
with `SHA256SUMS` and a build provenance attestation.

### Added

- **Revit 2015 to 2023 curtain mullions and panels have their type and family, and
  the mullions their material.** On `rac_advanced` all 3,276
  mullions and 1,349 panels take the type and family of the 2024 save, and every
  mullion type the material its 2024 save's `m_renderStyleId` holds. Against
  Revit's own IFC2X3 exports (counted apart) the parts have Revit's `Name`,
  `ObjectType` and `Reference`: all 1,349 plates and 3,276 members of
  `rac_advanced` 2015 to 2020, the 67 plates and 206 members of Vitoria's `ALD26
  Before` and of the held-out `ALD26 Project`. A plate's type object carries the
  ElementId of a plate in Revit's export, not the type's, which is the exporter's
  convention. A panel takes the material of the Curtain Panels category's Object
  Styles where the category holds one, as Revit's export gives the 67 plates of
  `ALD26 Before`, and its type's `m_renderStyleId` otherwise.

- **Revit 2015 to 2023 curtain walls are `IfcCurtainWall`, with their mullions and
  panels under them, along their own axes, with `Span`, `Length` and `IsExternal`.**
  Over the 31 saves of 2015 to 2023 that have a 2024 save of
  the same project, the 511 walls this turns into curtain walls are all the 2024
  save's, and no mullion or plate lies under a wall that is not one; on
  `rac_advanced` all 34 curtain walls and, on 2023, all 4,661 of their parts'
  bodies are the 2024 save's. A door is set in no curtain wall. Against Revit's own
  exports, every one an IFC2X3 export (Measure run 42581222440, counts for the
  held-out model): `rac_advanced` 2015 to 2020 has 34 of 34 curtain walls and
  `Span` 3,241 equal, 11 different (about 7.5 mm, counted apart) and 24 missing of
  3,276; Vitoria's `ALD26 Before` has 5 of 9 curtain walls, the other 4 stay
  walls, and `Span` 206 of 206, and the held-out `ALD26 Project` 5 of 8 and 206 of
  206. **No curtain wall of these releases is scored against a Revit IFC4
  export**, and a later save cannot catch an error it shares.

- **Revit 2017 to 2023 steel beams are drawn as their type's I section.**
  On `rst_basic` 2019 to 2023 all 323 beams drawn along their lines are
  now their 2024 save's, from 312. Revit 2015 and 2016 hold their sections under
  ids of the document's own, which are not read. **No beam of these releases is
  scored against a Revit export here**; each is held to the same Autodesk project's
  later save, which cannot catch an error that save shares.

- **Revit 2025 projects draw beams along their axes and tread landings as
  their treads, and read a sketch line's arcs.** Beams are
  drawn as on 2024, 2026 and 2027, tread landings as on 2024 (a monolithic
  landing stays its box), and a floor, ceiling or roof whose sketch holds
  an arc takes the arc where the 2025 save drew a chord: rac_advanced's
  floor has the 170 vertices of its 2024 save, not 24, and its roof and
  ceiling equal the 2024 save's. **No Revit export checks any of it on
  2025**: the 25 models with Revit's own 2025 exports (the 24 R2025 sample models and
  RE1 Architecture) hold no beam, no tread landing, no shaft opening and no
  floor, ceiling or roof with an arc, and their exports are byte for byte
  unchanged. Each is held to the same Autodesk project's 2024 save instead
  (`tools/re/bodies_across_saves.py`, which Measure runs and fails on): 391
  beams and 5 tread landings of rac_advanced and rst_basic are equal per
  element, and of the 7 elements whose sketch holds an arc, 2 (a floor and
  a roof) are compared as drawn outlines and equal, the other 5 being
  record boxes or having no body. That cannot catch an error the 2024 save
  shares, and it compares bodies, not quantities or property sets; none of
  the 19 held-out and spent models changes.
- **Shaft openings are cut from floors, ceilings and roofs on Revit 2024
  only, and no longer on 2026 and 2027.** had turned
  the cut on for 2026 and 2027. The only shafts measured on a 2024 or 2025
  Autodesk sample, two in rac_advanced, cut nothing, so the check against
  the same project's earlier save cannot catch a bad cut, and no file of
  2025 to 2027 is known to exercise one. On those releases the floors,
  ceilings and roofs stay whole, and the export's diagnostics count the
  shaft openings it did not cut as the `skipped` item `shaft_opening_not_cut`.
  No export changes by it: in a run of
  111 exports, 108 are byte for byte `main`'s, where the cut is still on
  for 2026 and 2027 (the 3 that move are the Autodesk 2025 samples), among
  them all 10 Autodesk samples of 2026 and 2027 and 5 held-out models of
  those years; the only 2026 and 2027 shafts counted, 2 in each
  rac_advanced, cut nothing.

- **Revit 2026 and 2027 projects draw beams along their axes, stair runs
  and tread landings as their steps and treads, and floors, ceilings and
  slabs from their sketch lines.** Beams are drawn as on
  2024, runs from their native records as on 2025 with the stair property
  sets and quantities read from them, tread landings as on 2024 (a
  monolithic landing stays its box), and the sketch lines' exact ends,
  curves and Sketch curve lists are read as on 2024 and 2025. A roof there
  keeps the record-box solve as on `main`, without its slope, so a sloped
  roof can still be drawn as a level block. **No beam, landing, stair run or
  sketch outline of a 2026 or 2027 file is scored against a Revit export**;
  each is held to the same Autodesk project's earlier save instead
  (`tools/re/bodies_across_saves.py`, which Measure runs and fails on), and
  that cannot catch an error the earlier save shares; it compares bodies,
  not quantities or property sets. No 2026 or 2027 held-out model holds a
  beam, so the beam reader has run only on two Autodesk samples saved from
  earlier releases. Against Revit's own export only one stair flight is
  scored, on a held-out 2026 model and a held-out 2027 one (property values
  equal 209 to 224 of 352 and of 354, quantities 21 to 23 of 322 and 17 to
  19 of 367). In a run
  103 of 111 exports are unchanged and 8 change, all 2026
  or 2027; the check reads PASS on all six samples, and the exports'
  `rules:` findings are 0. The one outline the 2024 and 2025 saves
  disagreed on, a floor, was the 2025 save drawing its arcs as chords (24
  vertices against 170); the 2025 save reads them .
  The shaft voids this entry first cut from floors and ceilings on 2026 and
  2027 are no longer cut.

- **3D PDF export.** `rvt-gltf --format pdf3d` (default output
  `<input>.pdf`), the library's `rvt::ifc::pdf3d::model_to_pdf3d`, the wasm
  binding `modelToPdf3d` and the viewer's "Export 3D PDF" button write a
  one-page PDF whose 3D annotation holds the glTF export's meshes as U3D
  (ECMA-363, 4th edition): one model node per element, named with its
  ElementId and carrying ElementId, IFC class and category as node metadata,
  instances sharing one mesh, each face in its material. The page opens on an
  isometric view with CAD lighting, and a flat-shaded poster of the same view
  is drawn by viewers that show no 3D (browsers, poppler). The viewer builds
  the file in the tab and sends nothing. The U3D stream is checked by a
  decoder written from the standard and against `rvt-gltf --no-instancing
  --no-edges`, and the PDF by qpdf and a poppler render in CI. Interactive 3D
  needs a viewer that reads U3D (Adobe Acrobat and Reader, Foxit, PDF-XChange).
- **`rvt-gltf` nodes carry ElementIds.** `rvt-gltf` now gives each element
  its `Revit` set (ElementId, category) as the browser's conversion does, so
  the glb's node extras have `elementId` and `category`; before, its nodes
  had none.

- **Render appearance assets as a lossless record.** `rvt::appearance::read`
  reads every material and every render appearance asset of a file: the
  asset's schema (`BaseSchema`), every property with its kind and value as
  saved, child properties, and the connected assets in its texture slots
  (bitmaps with their library path, real-world scale, offset, rotation,
  repeat and tint; bump maps; procedurals such as noise with their
  parameters), plus the swatch image saved with it. Fields not named are
  kept as saved. `rvt-ifc --appearance <PATH>` writes it as JSON, and
  `--ifcx-appearance <PATH>` as an IFCX layer over the `--ifcx` file (one
  node per asset holding the record under `rvtopen::revit::AppearanceAsset`,
  the child `appearance` of a node per material that names it, and each
  material the child `Material` of the elements associated with it); other
  outputs are unchanged. Records not read in full are listed, with the
  reason, and list entries not read are listed at their saved positions.
  Reading is bounded: shared or cyclic pointers stop at a marker or a node
  budget that every object, value and list entry counts against. An asset whose swatch image holds about 100,000 bytes or
  more is read too (it went past a fixed budget of 100,000 values).

- **A Revit 2024 Area's `IfcSpace` has a body: the region its area boundary
  lines enclose, from its Level up to the Level above it.** The Area stores no
  boundary; rvt-open takes the lines of its area scheme on its Level, splits
  them where they meet or cross, leaves out the ones with a free end, and
  draws the loop that holds the Area's point, with the loops directly inside it
  as holes, as Revit's export draws it. On the BIM4LCA office all 30 Areas, as
  built and at building permit, equal Revit's in area (within 0.1%) and in
  outline (within 0.01 ft), where Measure scored none of them before. An Area
  keeps no body, as before, and says why in
  `RvtElementRecordGeometry.AreaBodyRefusal` and `exported.area_body_refusals`,
  wherever its boundary is not proven: a boundary line that is not straight
  along the plan axes, that was not read, or that is in a non-primary design
  option, a point in no single region, two Areas that share a region, or a
  Level that is not a building story. Not
  measured: the top storey (no Level above), Levels that are not building
  stories, a Level whose "Story Above" is not the next Level up (never read),
  Areas bounded partly by walls, and releases other than 2024.
  `SpaceOutlineSource` is `area_boundary` on a drawn Area and `none` on one that
  is not; the room schedule gives it an area. An Area does not hold a room's
  furniture. `Qto_SpaceBaseQuantities.Height`, which Revit's export writes on an
  Area, is not written yet ([docs/rooms.md](docs/rooms.md)).

- **All 25 Areas of Autodesk's `rac_advanced` sample are written with their
  region on its 2015 to 2020 and 2022 to 2027 saves, from Revit's own plan
  topology; 16 were on 2015 to 2024 and none on 2025 to 2027; the
  2021 save, which holds two states of 16 lines, is a separate entry.**
  For each area scheme on each Level Revit keeps the loops its area
  boundary lines make, each with its area, and each Area names its loop. The
  loop is rebuilt from the lines, each moved by its area rule's offset (to a
  wall's face, 0.497 ft on that sample) and met where the moved lines cross,
  and is used only where its area is the one Revit saves for it and the Area's
  point is inside. It comes first; where it is not read the region is the lines' arrangement with the joins of its boundary lines, and where it is read and fails a check of its own the Area has no body, and a group of lines
  that cannot be read as a whole (a design option, a stray height, a copy that
  names another Level or scheme or lies at another height, a missing line)
  gives no region of either kind; copies that conflict in place give the
  topology's region alone (the 2021 entry). It draws the 9 Areas
  the arrangement could not. An arc is written as an arc, an
  `IfcIndexedPolyCurve` with three-point arcs as Revit's export writes one (a
  span over a half turn as two arcs), and the outline is checked as it is
  written, its area with the arcs as arcs against the circuit's; an arc that
  cannot be read finitely refuses the Area (`area_arc_not_finite`). A point
  where a third line meets a straight outline stays a vertex.
  An Area drawn from the plan topology says `SpaceOutlineSource` `area_plan_topology` (`area_plan_topology_unchecked` on Revit 2025 to 2027 and on the 2021 save, below), a new value that is also in the MCP tool descriptions
  of `space_outline_source`; on `rac_advanced` the 6 that main marks
  `area_boundary` and the 10 it marks `area_boundary_joined` now say it. An
  Area whose loop fails a check has no body, as before, and says why in the
  diagnostics: `area_not_in_one_plan_topology`, `area_circuit_not_found`,
  `area_circuit_side_not_read`, `area_circuit_area_differs`,
  `area_point_outside_circuit` or `area_arc_not_finite`. Measured: against the IFC2X3 export of
  `rac_advanced` from the three.js repository, which nothing of this reader
  was read off, the 25 Areas of the 2020 save are all written, within 0.1% in
  area and 0.01 ft in outline, none extra and none missing, the arc included;
  the 16 that the lines' joins draw are equal to their topology loops on all
  nine saves where main draws them. The export is IFC2X3 by a build of Revit
  2021's exporter whose string ends "IU alternativa 21.0.0.383" (publisher not
  established), counted apart and never used to remove a value. On the
  BIM4LCA office (2024) the 30 Areas have the region, vertices and area they
  had; the IFC differs from main's only in their `SpaceOutlineSource`, in the
  starting vertex of 3 outlines and the order of the holes of 6 (the same
  rings), and in a timestamp. No Revit IFC4 export of these Areas exists: the
  IFC2X3 export is the only external check, and it is out of sample for this
  rule because the topology's loops and the figures they are checked against
  were not read off it, and only its counts are kept (its terms were never checked);  the 2020 save's pairs have 116 spaces in both files, none only in Revit's and none only in rvt-open's. Where the plan topology and the lines' arrangement both give a
  region they must be the same one, else the Area has no body and says
  `area_regions_disagree`; an Area drawn from the topology has `BodySource`
  `native_area_plan_topology` and a value source `area_plan_topology` that
  names the records it was read from. The counts of what is written are from a run ; the vertex-level and equality figures above are from the archived and were not re-read .

- **Areas of Revit 2015 to 2023 are written as `IfcSpace` where their
  boundary lines prove a body.** The 32-bit partition record of an
  Area is the 2024 one with `u32` ElementIds, and a 2015 to 2023 Area is read
  like a 2024 one: number, name, Level, area scheme, the two boundary lines
  it names, its point, and the region those lines enclose around the point,
  extruded to the Level above. On Autodesk's `rac_advanced` of 2015
  to 2023 (25 Areas) and `rst_basic` of 2016 to 2023 (1) every Area has the
  number, name, Level, scheme and named lines of the same project's 2024 save;
  the point matches on 2021 to 2023 (24 of 25 on 2015 to 2020) and the line
  boxes on 2022 and 2023 (111 of 127 on 2015 to 2021, whose saves hold an
  earlier state of the sample model: 16 north-edge lines 0.0246 ft off, and the
  2021 save holds both states, which makes its groups of lines unreadable).
  Where the model is the 2024 one (the 2022 and 2023 `rac_advanced`, every
  `rst_basic`) the reader gives the same body or the same refusal, field for
  field. An Area is written only where its region and body are proven. Writing
  every placed Area, as 2024 does, wrote 2 `IfcSpace` that Revit's export
  lacks on the held-out Revit 2021 BIM Whale project (counts only; Revit's 8
  found; the cause is not measured). Under the narrowed rule none of its 10
  Areas has a proven body, so it writes 0 of Revit's 8 and 0 extras, as `main`
  does; that zero is vacuous, and **its Areas stay undelivered **, a
  regression check under W5. Only the 3 `rac_advanced` bodies on 8 saves are
  new, checked against the 2024 save's reader output: no 2015 to 2023 file
  with Areas has a Revit export. An Area without a proven body is not written
  and is counted by reason in the export diagnostics (`skipped`,
  `area_without_proven_body`): 22 of `rac_advanced`'s 25 on each of 8 saves
  (18 in groups with a line that is not along an axis, 4 bounded partly by
  walls), all 25 on its 2021 save, and `rst_basic`'s one
  (`next_storey_not_proven`). Not measured: a design option on a 32-bit Area
  (an Area that names one is left out on 2015, which reads no option sets),
  `Pset_SpaceCommon.IsExternal` and the other named parameters of these
  spaces, and Revit 2008 to 2014 (not read)
  ([docs/rooms.md](docs/rooms.md)).

- **The 25 Areas of Autodesk's `rac_advanced` 2021 save are written, from
  Revit's plan topology alone, and say `area_plan_topology_unchecked`.**
  The 2021 save holds both states of the model: 16 area boundary
  lines have two copies in two partitions that differ in box (0.0246 ft),
  each naming the same Level and scheme at the same height. A group of
  lines with such a conflict is no longer unreadable: the lines'
  arrangement is not read (which copy is current is not known from the
  partitions), and the Area is drawn from Revit's plan topology, which reads
  the current copy of each line and is checked, as everywhere, against the
  area Revit saves for the loop and the Area's point; an Area may name a line
  whose copies conflict in place. A copy that names another Level or scheme
  or lies at another height, a design option, a stray height, a missing line
  and a line off the Level still make the group unreadable. The 2021 save's
  25 regions equal the 2022 save's in vertex count, holes, arcs and area
  (25 of 25), and differ from the 2020 save's on exactly the 7 Areas where
  the 2020 and 2022 saves differ (0.23 to 2.77 ft2), so the current copy is
  the later state; the only Revit export of the project shows the earlier one,
  which equals 18 of the 25 outlines and does not show the other 7, so the
  Areas say `area_plan_topology_unchecked` and not `area_plan_topology`
  (the maintainer's decision for this save; the 2022 to 2024 saves keep
  `area_plan_topology` by his release rule). A same-project gate holds the 2021 save to
  the 2022 save, Area by Area, in GlobalId, number, name, storey, outline
  source, body area, top surface, height and lowest vertex. Of the models of
  a Measure run of 117 exports, one moves, this one; the held-out models are
  byte for byte as before, so none of them exercises the change, and no
  public file has a design-option area line, so that refusal is kept by
  construction and shown only by the helpers' tests.

- **Areas of Revit 2025 to 2027 are written as `IfcSpace`, as on 2024.**
  Their partition chain records are the 2024 ones, but a file saved by Revit
  2025 to 2027 may put a block of 22-byte entries before a record's body,
  counted by the `u16` after its class tag, and the reader now skips it. On
  Autodesk's `rac_advanced` the 2025, 2026 and 2027 saves write the 25 Areas
  of the 2024 save, each with the same GlobalId, number, name, storey and
  body; the 2025 to 2027 saves are checked against the 2024 save only, and a
  Snowdon Towers 2025 file awaits a recorded source. On the recorded Autodesk 2024 Snowdon Towers samples rvt-open writes 101 Area spaces (96 with a body) on Architectural and 7 (2 with a body) on Structural (the bodies are and the counts from runs),
  where main writes none; these are counts, and no Revit export of those two
  is available. The diagnostics gain a warning that counts the declared chain
  records whose entry block does not read, on a file that holds an Area or an
  area boundary line (it appears on those two Snowdon Towers samples, 14,881
  and 2,932 records, and on no other of the 58 samples). **Not measured against any
  Revit export** (the maintainer, 2026-11-05, "Ship, labelled"): the
  Areas of Revit 2025 to 2027 and the 108 Area spaces of the Snowdon Towers
  2024 samples are written by default; the Areas of Revit 2025 to 2027 say `SpaceOutlineSource` `area_plan_topology_unchecked` and the Snowdon Towers 2024 samples' `area_plan_topology`, because a 2024 file shares its release and code path with the office's (the maintainer, 2026-11-05, "Mark 2025 to 2027 in the file"); the evidence is that the loop drawn for each equals
  the area Revit saves in the file for it and holds the Area's point and, on
  2025 to 2027, that the same project's 2024 save gives the same Areas. They stay written only while Autodesk's `rac_advanced` gives, on its 2025, 2026 and 2027 saves, the Areas of its 2024 save, Area by Area in GlobalId, number, name, storey, outline source, body area, top surface, height and lowest vertex (the maintainer, 2026-11-05, "Same-project gate"). Every Measure run of the samples that holds the four saves checks it and fails on a difference, other than 25 Areas or 25 bodies on a save, an Area with no storey or a missing save; a run with fewer than the four saves checks nothing and prints a notice, and a failure blocks landing by the landing rule. The seven held-out Revit 2025 to 2027 models write no Area, so they test nothing here.

- **A beam gets the six base quantities Revit's export writes for it.**
  `Qto_BeamBaseQuantities` now holds `CrossSectionArea`, `OuterSurfaceArea`,
  `GrossSurfaceArea`, `NetSurfaceArea`, `GrossVolume` and `NetVolume`, read from the
  mesh Revit saved for the beam where that is one closed solid of flat faces with no
  hole through it, a prism along its longest axis with two flat, square ends of one
  area, and its volume is the end area times its extent: the sums of the prism
  Revit's export extrudes the beam's profile into (the end's area, the lateral area,
  the lateral area and both ends, the volume). The beam's body does not change. They
  read equal to Revit's on 21 of the BIM4LCA concrete housing's 22 beams, 41 of the
  timber housing's 41 and 71 of the timber office's 71, none different; the concrete
  office's 8 hollow tubes, whose Revit values are no sum of their faces, get none.
  Autodesk's `rac_advanced`, `rst_basic` and Snowdon Towers Structural gain them on
  938 beams, which no Revit export scores. Measured on one project with a Revit
  export (the BIM4LCA office and housing, Revit 2024). Reading the beams' saved
  graphics costs time and memory on some files (base and
  head timed in turn on one runner, three rounds): Autodesk's `rst_basic` of 2023
  to 2027 take 21 to 29% longer and peak at 2.1 to 2.3 times the memory (143 to
  147 MiB become 314 to 327 MiB), `rac_advanced` of 2023 to 2027 take 14 to 16%
  longer and peak at 1.8 to 1.9 times (557 to 579 MiB become 1,010 to 1,090 MiB),
  and Snowdon Towers Structural of 2024 takes 69% longer and peaks at 2.5 times
  (494 MiB becomes 1,224 MiB). The other 57 of the 68 files timed read 0.99 to 1.01
  in time and 0.96 to 1.00 in peak memory, and the files the quantities are scored
  on, the BIM4LCA housing and timber office, read 0.98 to 1.01 in
  time and 0.99 to 1.03 in peak memory. `--no-saved-meshes` runs no pass, so it
  leaves out these quantities and this cost.

- **A beam gets the `Length`, `Span`, `Slope` and `Roll` of its location line, whatever its body is drawn from.**
  Revit's export writes `Qto_BeamBaseQuantities.Length` and `Pset_BeamCommon.Span` as the
  length of the beam's `Axis` curve, `Slope` as that curve's angle to the horizontal and
  `Roll` as the Cross-Section Rotation, and rvt-open wrote them only where it had solved the
  beam's body along that line (`Slope` only for a level one). The line of the beam's
  element data that lies inside its record box now gives all four wherever the body comes
  from: a box along the line, a box longer than the line (which held that no Revit
  export measures a beam longer than its line; Revit writes the line's length on all 39 of
  them), a box no section along the line closes, or a mesh. They read equal to Revit's on
  all 291 beams of the BIM4LCA housing and offices that have a line (36 of them sloped),
  none different, with 246 values added in the housing's four files. A beam with no line (9
  in those files), a beam cut by a column with no line, and a `Roll` whose rotation is not
  read as 0 stay without, as before. Across the housing and 29 Autodesk samples, which no
  Revit export scores, 700 beams gain properties and no element is added or removed; the
  beams' bodies do not change. The line is the one the beam's body already reads, so the
  change adds no pass. Measured on one project with a Revit export (the BIM4LCA office and
  housing, Revit 2024); the IFC2X3 oracle models, whose Revit exports hold no `Span` or
  `Slope` for `rac_advanced` 2015 to 2020's 8 beams, are counted apart.

- **A ceiling whose sketch is several separate loops gets
  `Qto_CoveringBaseQuantities.GrossArea`.** It is the area of
  the piece its sketch's two lowest-ElementId lines, the first drawn, both lie
  on: Revit's piece on 62 of 62 such ceilings of the BIM4LCA office. A ceiling
  whose two lowest lines lie on two pieces gets none. Measured on that one
  building only, since no other model with a Revit export has a ceiling in
  pieces.

- **A column drawn from its saved mesh gets the `Length`, `CrossSectionArea`,
  `OuterSurfaceArea` and `GrossVolume` Revit's export writes for an extruded
  column.** `Qto_ColumnBaseQuantities` now holds them, read from
  the mesh Revit saved for the column where that is one closed solid of flat faces
  with no hole through it, a prism along the vertical with two flat, square ends of
  one area whose volume is the end area times its extent (the rule of a beam's
  quantities, with the axis the vertical): the extent, the area of one end,
  the lateral area and the volume. They are written where the column's set holds
  none of `CrossSectionArea`, `OuterSurfaceArea` and `GrossVolume`, or all three and
  no `Length`, and no value a column holds is replaced. A column Revit draws as a
  cut mesh where a slab meets its top, which has a `CrossSectionArea` and a
  `NetVolume` and no more, is no prism along the vertical and gets none, nor do a
  round column, a hollow section or a column drawn as its record box. On the
  BIM4LCA timber office as built they read equal to Revit's on 340 of 344
  `CrossSectionArea`, 339 of 339 `OuterSurfaceArea`, 338 of 339 `GrossVolume` and
  339 of 339 `Length`, from 60, 59, 58 and 203, and at permit on 336 of 340, 335 of
  335, 334 of 335 and 333 of 335, from 58, 57, 56 and 197, none different; the
  concrete office at permit gains the four on 6 columns, the housing's concrete
  files 3 of 7 (each state), its timber files 2 of 54 and its terrain files 1 of 5,
  and a held-out Revit 2023 model 4 of its 8 columns, each equal. Autodesk's
  `rst_basic` of 2023 to 2027 and Snowdon Towers Architectural and Structural gain
  them on 44 columns, which no Revit export scores. Measured on one project with a
  Revit export (the BIM4LCA office and housing, Revit 2024); the housing's 50
  box-drawn columns get none. The change reads no graphics the saved-mesh
  pass did not read: Measure's timing of 64 files reads 0.98 to 1.04 in time and
  1.00 to 1.04 in peak memory, the spread the 30 samples of 2015 to 2022, which the
  pass cannot read, show too. `--no-saved-meshes` runs no pass, so it leaves these
  quantities out.

- **A structural column that names three or more Levels, and a footing that
  names none, are put in a storey on Revit 2027.** A column takes the
  highest Level its record names at or below its box's base, else the lowest; a
  footing takes the highest Level of the model at or below its box's base. On
  the one Revit 2027 structural model that holds them (a reporter's, counts
  only) these put 48 of 48 columns and 88 of 88 footings in the storey Revit's
  export has them in, where 48 columns and 3 footings were in none and 6
  footings in another. Both rest on that model alone, so they apply to 2027
  only and mark each element they place on its `LevelBindSource`. An architectural column, and a footing
  that names one, two or three or more Levels, are bound as before.

- **Conduits, conduit fittings and gutters are exported from their element
  records, on every release the exporter reads.** `OST_Conduit`,
  `OST_ConduitFitting` and `OST_Gutter` join the recovered categories under
  the unchanged instance rule, with the record's box as the body and the
  Level its record names (a gutter's by its elevation). Against Revit's own
  IFC2X3 export of BIM-Speed's Vitoria `ALD26 Before` (Revit 2018), the one
  file with an export that holds any of them, all 102 conduits, 74 conduit
  fittings and 2 gutters the rule selects are elements of Revit's by `Tag` and
  none is outside it: 1,314 of its 1,321 elements are now written (1,136
  before), 1,305 of them in Revit's class or IFC4's for its IFC2X3 one
  (conduits as `IfcCableCarrierSegment`, their fittings as
  `IfcCableCarrierFitting`, gutters as `IfcPipeSegment`, the entities Revit's
  own type objects name, with no `PredefinedType`), and 1,251 on Revit's
  storey (1,073 before), with every validation finding at 0 and the
  properties Revit does not write unchanged at 20. The 7 still missing are 4
  panel walls and 3 assemblies. Cable trays and cable tray fittings are not
  recovered, since no file with a Revit export holds one, and neither are the
  conduit centerline categories Revit's export leaves out. Autodesk's MEP
  samples of 2015 to 2027 (19 or 20 conduits and 14 conduit fittings on
  `rme_advanced` and `rme_basic`) and Snowdon Towers Electrical (530 conduits
  and 322 fittings) now export them too, counted and not scored: no Revit
  export of those files exists.

- **A column one slab cuts across its top gets the cut mesh's `CrossSectionArea` and `NetVolume`, and a round column its `OuterSurfaceArea`.** Where Revit's export finds no extrusion for a column it writes only these two quantities, from the element's computed area and volume; on the BIM4LCA office at building permit the 18 columns drawn as a cut mesh have exactly those, the volume the mesh's and the area half the mesh's surface. A box-drawn column whose type is a plain rectangle, whose `CutPairGStep` names one slab that starts inside it and reaches its top and that a clean pair joins to the same slab, is its box less the slab's plan region (outline less voids) clipped to its section, from the slab's base up: `NetVolume` is that volume and `CrossSectionArea` half the surface of the cut box. At permit 17 of the 18 are written equal (`CrossSectionArea` 320 to 337 and `NetVolume` 265 to 282 of 345) and none different; the 18th, whose cut pairs name a wall that only touches it, is left out, and `Length`, `OuterSurfaceArea` and `GrossVolume` stay unwritten on the 17, as Revit omits them. A round column no pair joins, whose type's named lengths are `Diameter`, equal to both sides of its box, and at most the family's `Offset Base` and `Offset Top` each exactly 0, gets its `OuterSurfaceArea`, the circumference times its height, which is Revit's exactly: one column on each of the two office files, the same column. Its `CrossSectionArea`, `GrossVolume` and `NetVolume` are not the circle's (Revit's extrusion area is 0.99934 of it, its volume parameter 0.99978) and stay out. Unfiltered a run against `main`: the office gains 34 and 1 equal quantities at permit and 1 as built (17 columns stay, as before the limits below), different stays 1, quantities Revit does not write stay 0, and the census of every other model, the counts of the 18 held-out models and the IFC of Core Interior, Einhoven and RE1 Architecture are `main`'s; the `same-project gates` check passes. The IFC of Snowdon Towers Architectural (Revit 2024) gains the round column's `OuterSurfaceArea` on its 2 round columns (136 bytes); Revit's export of it holds no base quantities, so the value is counted apart, and Revit's own extrusion of each column gives it to 2.4e-7 m². The rules read Revit 2024 files only, take a slab only where it is one exported extrusion with an outline that was read, a flat top as the wall pass knows it and a clean pair joining it to the column, leave out a column a beam trims, and write `CrossSectionArea` only where every edge of the slab inside the section runs parallel to a side of it (the half-surface rule is measured on meshes whose every face is, and `NetVolume`, exact geometry, is written either way).

- **The element table as XLSX, Parquet and SQLite.** `rvt-schedule
  --format xlsx|parquet|sqlite`, `rvt-batch --formats xlsx,parquet,sqlite`,
  the library's `rvt::ifc::table_formats` and the wasm binding
  `element_table` write the JSON Lines element table's columns as a workbook
  (sheets `elements` and `parameters`), an SQLite database (tables
  `elements` and `parameters`, joined on `element_row`) or a Parquet file
  (one row per element, its parameters a list column). SQLite is behind the
  `sqlite` feature (the bundled SQLite; on in the release binaries) and in
  the 32-bit browser package. XLSX and Parquet are in both browser packages.
- **Crash-safe outputs and an output manifest.** The conversion CLIs write
  each output beside its name and rename it into place, so a crash never
  leaves half a file (craft-atomic, vendored whole under
  `vendor/craft-atomic`). Every `rvt-batch` folder ends with `manifest.json`
  (format `rvt-open-output`, schema version, decode limits, each file's size
  and SHA-256), and a folder a killed run left unfinished is converted again.
- **Browser outputs straight to disk.** The wasm bindings
  `convert_to_handles` and `convert_to_handles_reader` write each output to
  a `FileSystemSyncAccessHandle` the page passes (OPFS), one at a time, and
  return the output manifest.

- **The Daylight panel shows how a run is going, one storey at a time, and
  takes a weather file without the file dialog.** Beside Run and Stop, which
  stay in view at the bottom of the panel, every run names its stage (the
  scene, loading Radiance with files and megabytes, the sky, the Radiance
  text, oconv, tracing with sensors done overall and per worker, collecting),
  with a bar that moves with the sensors, the elapsed time, the age of the last
  update and, once 3 % is done, the time left (the slowest worker's); after 60 s without progress it
  asks whether the run is still working and points to Stop. The grid fills in
  as values come back. It ends "Done in X s: N sensors, mean …" with the time
  of each stage, and a Radiance run estimated at more than two minutes asks
  first with the counts and the estimate. A **Storey** control shows one level
  that has sensors (or all): its grid only, the cut just above it and the
  camera on it, stepped with ↓ and ↑ or the Down and Up keys; the table and
  legend follow, with an option for one colour scale on every level, and the
  exports keep every level. A weather file can be dropped on the panel (or on
  the page while the analysis that uses one is chosen), and the last one for a
  site is kept in the browser and loads by itself, with a button to forget it.
  A second Radiance run on the same scene reuses its octree and only adds the
  new sky.

- **The opening a door cuts in a second wall carries its door's `FireExit` in
  `Pset_OpeningElementCommon`, as Revit's export writes it.**
  Revit's export gives an opening the properties of the element that cuts it,
  so where a project parameter names `FireExit` on its doors (the BIM4LCA
  office's does), each opening a door cuts in a further wall has the door's
  value beside the `Reference` it already had. The office's export writes it
  on every opening a door cuts (43 as built, 45 at building permit, all
  `false`); rvt-open writes the openings that are in walls (25 and 33), equal to
  Revit's. An element with no such parameter, a cabinet or a curtain wall,
  gets none, as in Revit's export.

- **A door takes its own or its type's "IFC Predefined Type" where that is an
  IFC4 enumerator, as Revit's export writes it.** The wall hatches of
  the BIM4LCA files, 3 on each housing file and 10 on each office file, are
  `TRAPDOOR` in Revit's export; rvt-open wrote `DOOR` on every door. A door with
  no value keeps `DOOR`.

- **The opening a door cuts in a second wall carries
  `Qto_OpeningElementBaseQuantities.Depth` and `Height`.**
  `Depth` is the extent the opening is extruded across that wall by, the door's
  own width, and `Height` its outline's height; Revit's export measures this
  opening the same way round, not swapped as on a door's own opening. The
  opening's `Width`, which Revit's export writes too, stays out: Revit's is the
  thickness of the wall the door stands in, and rvt-open's outline is 0.2 mm wider
  than that on two of the four openings read.

- **A door's and a window's hand flip and facing flip are decoded
 .** The decoded Door and Window records carry
  `m_hand_flipped` and `m_facing_flipped`, the `m_flippedX` and `m_flippedY`
  booleans of the instance's current native `FamilyInstance` record, on Revit
  2024 to 2027, and the typed Door view's `flip_hand` and `flip_facing` read
  them (they were null on every door; 1,588 of 1,588 doors of the 2024 to
  2027 samples carry them, equal to the booleans). No door or window is stored as a reflection: the first orthonormal block of its element data has determinant
  1 on all 1,439 doors and windows scored against Revit's export  and on all
  1,820 of the Autodesk samples of 2024 to 2027 (a run), so the transform holds neither flip. `m_opening_facing` is that
  transform's Y axis: a half turn from the unflipped one where
  `m_hand_flipped` is set, and unchanged by `m_facing_flipped`. For a door or
  window set in a plain wall rvt-open binds, Revit's own placement is the
  stored axes reversed where the two flips differ, so the direction it faces
  (the placement's +Y, where IFC4 has the leaf open for a family whose swing
  lies on its +Y side) is `m_opening_facing` reversed there. That is exact on
  all 653 such doors and 626 such windows of Core Interior, RE1
  Architecture, the BIM4LCA office as built and at permit, the R2025 models
  and Snowdon Towers, and on 41 doors and 105 windows of held-out models
  (counts only). The two office files are one building and the R2025 models
  one layout six times: counted once, 456 doors and 346 windows. The case
  where the flips differ (287 doors and 286 windows, 186 and 146 counted
  once) is measured on three 2024 buildings, one 2025 door, one 2026 house
  and no 2027 element. The 160 doors rvt-open binds to no plain wall follow the
  rule on 111 and not on 49, and are not claimed. Within one symbol, a left or
  right `OperationType` of Revit's export differs between two doors exactly
  when the flips differ, on 161 of 162 pairs as built, 161 of 161 at permit
  and 108 of 108 on Snowdon Towers. The fields are carried, equal to the
  booleans, by 1,820 of the 1,820 doors and windows of the Autodesk samples
  of 2024 to 2027 and by none of 2015 to 2023, whose doors and windows are not
  decoded as Door and Window records. On 2024 and 2025 the
  flips are read in the pass that already reads the doors' and windows'
  symbols and add none; on 2026 and 2027 they add one. Against `main` the IFC
  is byte for byte the same on all 111 models of the unfiltered run
   and, over 64 files, no peak memory moves by more than 1 MiB
  and export time by more than 1.2% on the files of 2023 to 2025 or 1.6% on
  those of 2026 and 2027, where the same measurement varies
  by 7% on files the change does not touch.

- **Ducts have their type, section, line and ports from their own native record on Revit 2015 to 2027, ports their `SystemType`, and Exhaust Air ports their flow.**
  Every duct of the releases the native record path reads is typed (`Family`,
  `Type`, type `Reference`) and drawn as its section along its one line, at
  any slope, with its `Length`, its taps' ports and, where it is centred, its
  `Constraints` elevations, `Slope` and justification; a port has the
  `SystemType` its connector's system's classification names (`VENTILATION`,
  `EXHAUST`, `HEATING`), and an Exhaust Air port is `SOURCEANDSINK`. A port
  joined to another is placed with the axis Revit's export gives it however
  the two flow. On Revit 2015 to 2022 the family instances' ports are read
  and joined too; a join is written only where each of its connectors keeps
  the other, and the 10 joins of five duct taps that the records of the `rme`
  samples of 2015 and 2019 name in conflict are left out and counted in
  `exported.port_joins_left_out`. On Snowdon Towers HVAC (2025, local only) the record gives
  Revit's own type name, `Length`, section, body and `Constraints` values on
  1,053 of 1,053 ducts, and `SystemType` on every port whose system is
  named; on RE1 Mechanical the 25 ducts' type, length and body. **Flex ducts
  are not read, and no duct of 2015 to 2023, 2026 or 2027 is scored against
  a Revit export.**

- **DXF and DWG layers carry the colour numbers of Revit's default DWG
  export, and can be named by any export layer table.** `rvt-sheet` names
  layers by a table in the format of Revit's `exportlayers-*.txt` files
  (category, subcategory, layer, colour, cut layer, cut colour): a cut line
  takes the cut layer, a subcategory with no row its category's, and a wall
  the row of its type's Function, so foundation and retaining walls go on
  `S-FNDN` and `L-SITE-WALL` as Revit's export puts them. The built-in table
  gives each layer the colour number Revit 2023 and 2024 give it in their
  default (AIA) exports of the public samples: on rac_basic's and Snowdon
  Towers' first-floor plans every layer shared with Revit's export had a
  different colour before, and has Revit's now. `--layer-table FILE` takes
  another table, and on Windows the copy a Revit installation keeps is used
  when found.
- **A section's or elevation's levels are drawn on `A-FLOR-LEVL`**, as
  Revit's DWG exports of rac_basic's North elevation and Snowdon Towers'
  Café Kitchen section draw them, no longer on the grid layers.
- **Room polylines are off by default, as in Revit's default DWG export.**
  `rvt-sheet --room-boundaries` (and `roomBoundaries` in the WebAssembly
  `drawingOpen`, `ExportLayers::room_boundaries` in the library) draws
  rooms, spaces and areas as boundary polylines on `A-AREA-BNDY`, as
  Revit's "Export rooms, spaces and areas as polylines" does.

- **Three example notebooks, run by CI.** `examples/notebooks` holds
  marimo notebooks that use the public API on the Revit 2024 basic sample
  project: open a model (file information, counts by category, a filterable
  element table, the parameters of a picked element), the parameters across
  a model (the SQLite element table and one chart) and a plan view and a
  sheet as SVG. A CI job builds the Python wheel, runs each as a script
  (a failed cell or assertion fails the job) and uploads each exported as
  static HTML.

- **Standalone family revolutions:** where a family file's own forms draw
  no body, the scaffold export decodes a single visible positive revolution
  of a Revit 2020 family and writes it as an analytic
  `IfcRevolvedAreaSolid`: line profiles with full, partial and tilted
  placements, and arc profiles with a full turn only. Project instances,
  voids and other releases are outside this coverage.

- **The opening of a host's own geometry carries the host's type name as
  `Pset_EnvironmentalImpactIndicators.Reference` too, as Revit's export writes
  it.** A floor's sketch void and the opening a face-hosted door or
  window cuts in its host had the host's `Reference` in
  `Pset_OpeningElementCommon` alone, where Revit's export holds it in both sets
  on every opening. It does so on the BIM4LCA office's floor voids and roof
  hatch openings (40 as built and 39 at building permit; `VP-1` on the floors'
  voids, `YP-1` on the roof's hatches) and on Snowdon Towers' 12 (local only),
  each equal to the host's.
  Core Interior's export writes no property sets at all (its setup), so it shows
  nothing, and rvt-open writes the set there as it does for every other element
  of Core.

- **Textures beside a `.frag`.** Fragments 3.6 stores a material as one
  colour, so `rvt-ifc --frag out.frag` now also writes `out.frag.textures.json`
  (and the images under `textures/`) when the model has textured materials,
  and removes a stale one when it has none: per textured material its image
  and the size one repeat covers; per sample its texture coordinates, one
  pair per triangle corner in the order the public loader lays out the
  shell's vertices, or a box projection where it has none; and the SHA-256
  of the `.frag` it belongs to. Each textured material keeps a `.frag`
  material of its own, an item's bodies in one textured material are one
  shell, and textured shells are cut below the loader's 65,535-vertex
  buffer, so every sample lines up with one run of vertices. Models without
  textures write the same `.frag` as before. The browser exports give the
  sidecar too. `examples/frag-textures/` draws a `.frag` with its sidecar in
  `@thatopen/fragments` (`docs/frag-textures.md`).

- **The full decode's rules checked on Revit 2021 and 2027.** The same
  measure on the Revit 2021 and 2027 copies of `1-hip-roof` is recorded in
  `docs/full-decode.md`: every element located, class, category, is_type,
  level, host, phases, design option and UniqueId hold on all three
  releases. `DOOR_HEIGHT` and `GENERIC_WIDTH`, the names the Revit 2027
  API gives two catalog ids, join `builtin_parameters::ALIASES`.

- **Text styles, family codes and view settings through another element.**
  `field_parameters::LINKED_RULES` read a parameter through an id into
  another element (a text type's font element, a family type's family, a
  viewer's view), and 39 more field rules join `FIELD_RULES`; a structural
  asset's unit weight is its density times standard gravity. On
  `1-hip-roof` (Revit 2024) parameter values with no source fall from
  7,929 to 6,396 and differing values from 160 to 127.

- **Line weight and colour of text and annotation styles.** Read from a
  style's category element's first graphics style: line weight and colour
  of text, tag, dimension and level types, line colour of spot and contour
  label types, line weight of filled region types.
  `field_parameters::LINKED_RULES` paths may hop more than once and take a
  list's first item. On `1-hip-roof` (Revit 2024) 560 more values match
  and values with no source fall from 6,396 to 5,836.

- **Element headers read, and every byte between partition objects
  accounted for.** The bytes between a partition's data objects are runs of
  element-header records, which `schema_objects::header_records` reads
  through the schema (a class reference, kind 0x0a, is now read: 2 bytes).
  On `1-hip-roof` (Revit 2024) its 36,123 records fill all 6,145,721 such
  bytes, so 24 of 36,832,946 inflated bytes stay unknown (from 6,145,745).
  `revit_unique_ids` gives each element its UniqueId (5,601 of 5,601 as the
  Revit API reports them), and the element header's category, the element
  table's partition and the schema's `Symbol` base match the API's category,
  workset and type flag (5,601, 5,601 and 5,432 of 5,601).

- **Built-in parameters read from an element's fields.**
  `field_parameters` gives the parameters Revit shows from an element's
  header (category, design option) and, through 367 (class, parameter,
  field) rules, from its own fields. On `1-hip-roof` (Revit 2024) the
  parameter values that match the Revit API rise from 2,076 to 24,711 of
  37,420: 16,518 from the header and 6,117 from fields, beside the stored
  ones.

- **The `Global` streams and embedded documents read as object graphs.**
  `schema_objects::read_graph` reads a single-object stream from its root
  and `content_documents` the records of `Global/ContentDocuments` (a key,
  a size, the document's graph, the size). On `1-hip-roof` (Revit 2024)
  every `Global` stream reads to its trailing word and all 93 embedded
  documents read exactly; with the schema stream read by its grammar, the
  inflated bytes not decoded fall from 3,819,349 to 24,686 (the classes'
  GUIDs, stepped over, are most of them).

- **Element names read from the element's own objects.** `element_names`
  reads a name from the element object or an object it points to (a type's
  `m_symbolInfo`, a category's, material's or pattern's own object, a
  parameter definition, a property set's name parameter), a graphics
  style's from its category (built-in categories from the catalog, with 697
  subcategory names added; a subcategory element's, or its owner's where it
  is empty) and a font element's from its owner. On `1-hip-roof` (Revit
  2024) names match the Revit API on 5,210 of 5,601 elements (from 581).

- **Built-in parameter names the catalog missed.** `builtin_parameters::ALIASES`
  lists 13 `BuiltInParameter` names that share an id with a catalog member
  (names the Revit 2026 API renamed, such as `OMNICLASS_CODE` and
  `UNIFORMAT_CODE`, and synonyms such as `SYMBOL_NAME_PARAM`), and
  `parameter_by_enum` resolves them. On `1-hip-roof` (Revit 2024) every
  parameter the Revit API reports now has a known id (3,119 values had
  none).

- **More parameter values from where Revit keeps them.**
  `SchemaObject::nested_parameters` reads the parameter sets an element's
  other objects own (a property set's `m_oParamSet`); `field_parameters`
  follows pointers, with 26 more rules (a type's compound structure, a
  material's own object); the full decode measures a type's name and its
  family's name as Type Name and Family Name, and integer parameters kept
  in the Double set. On `1-hip-roof` (Revit 2024) parameter values with no
  source fall from 12,480 to 7,929 and 78 storage-type differences to 0.

- **Class and is_type decoded for every element of the full decode.** A
  family type's API class follows its category (room tag, area tag and
  generic annotation types), and the dump's is_type, false for elements
  of the class ElementType itself, is read as the subclass test it is. On
  `1-hip-roof` (Revit 2024) class matches on 5,601 elements (from 5,423)
  and is_type on 5,601 (from 5,432).

- **The small streams accounted byte by byte.** The full decode reads each
  `Global/*` stream's u64 format version, the `Contents` header's magic,
  versions and build number, `BasicFileInfo`'s counted strings and text
  lines, `TransmissionData`'s counted XML and `ProjectInformation`'s ZIP
  archive. On `1-hip-roof` (Revit 2024) stored bytes known but not
  decoded fall from 11,629 to 6,120 (93 section signatures are most of
  the rest).

- **A full-decode measure of one file, run by CI with a floor.**
  `tools/full-decode/full_decode.py` accounts for every byte of the tiny
  model `1-hip-roof` (Revit 2024), locates each of the 5,601 elements of its
  Revit API dump in the file and compares their attributes and parameter
  values (docs/full-decode.md). Baseline: no unknown byte in the container or
  the streams as stored (every page code recomputed, every gzip member and
  partition marker checked), 6,145,745 of 36,832,946 inflated bytes between
  partition objects not yet read; all 5,601 elements located, level, phases
  and design option matching on all; 2,076 parameter values matching.

- **Saved faces on Revit's Hermite spline surfaces are meshed.** A
  `HermiteSurf` face, a grid of bicubic Hermite cells, was refused as an
  unsupported surface, and with it the whole body it belongs to. It is now
  read and evaluated (each node's point, tangents along both parameters and
  mixed derivative; past the outer node lines the end cell continues, as the
  faces Revit saves there need) and meshed through the same trimmed-surface
  path as revolved and ruled faces, with its node lines as grid lines. Over
  132 exports of public models (Autodesk's samples from 2014 to 2027, the
  BIM4LCA models and Snowdon Towers), 33 models hold 7,444 such faces: 4,743
  now mesh, and 129 of the 431 bodies holding them now mesh whole. On the
  12 of them scored against Revit's IFC4 export, 30 bodies are newly drawn
  from their saved mesh in place of record boxes 4 to 1,700 times Revit's
  volume: 18 come within 1% of it (Snowdon Towers' bandstand canopy ribs and
  two facade arches), 10 railings within 2% to 23% and two facade crestings
  at 66%. The 99 models without such faces export unchanged. A periodic
  surface is still refused, as is a face whose saved trim does not close
  within the mesher's 1e-7 ft, most of the faces left.

- **A column drawn as its type's hollow section gets the `NetVolume` Revit's
  export writes.** `Qto_ColumnBaseQuantities` now holds it beside the
  `CrossSectionArea`, `OuterSurfaceArea` and `GrossVolume` such a column already
  holds: not the section's area times the length but the volume Revit computes
  for it, the section's outside rectangle less its inside one times the
  extrusion's depth, which the arcs of its corners are missing from. Revit
  writes that value exactly on the five columns of the BIM4LCA office's three
  hollow-section types checked (PI-2, PI-4 and PI-5, at five lengths, to the
  last digit it writes), and the office as built is the file where rvt-open leaves
  it out, on 79 hollow-section columns, its 80th being the round column, which
  stays without. Measured on one project with a Revit export (the BIM4LCA
  office, Revit 2024).

- **IFC export** takes a per-graph saved-graphics limit through
  `ExportOptions::with_saved_mesh_limits` and
  `rvt-ifc --saved-mesh-graph-values <count>`. The default is 1,000,000 field
  values per graph. A graph over the limit keeps its usual fallback.

- **`IfcModel` gained the public field `wall_axis_ends`**: for a wall whose
  layers end apart at a layered join, the plan points where the plain join
  lies on its centreline, by entity index, which the STEP writer ends the
  wall's `Axis` at (serialised as `wallAxisEnds` in the graph form). Code
  that builds an `IfcModel` field by field must add it (or use
  `..Default::default()`).

- **IFCX carries the category, design option, revisions, site and base
  points, and the view, level and wall fields an IFC4 export drops.** Every
  element IFCX holds gets the category and design option its record's
  header saves; revisions, survey and project base points, project and site
  locations and the internal origin are nodes of their own; a view gets its
  name, scale, template, display settings and type, a level its Building
  Story, Computation Height and type, a wall its Room Bounding, Cross-Section,
  Structural and Location Line, a base point its shared position and Angle to
  True North. Parameters Revit's export leaves out (the IFC group, reals of
  other specs, ElementIds that name nothing) are written as saved. Measured
  against the Revit API dumps of the tiny reference models
  (`docs/ifcx-coverage.md`), IFCX now holds 67% and 46% of the element
  parameters (sets 1 and 2; IFC4 43% and 29%), 46% and 41% of the type
  parameters (38% and 28%), 82% and 83% of the level and grid parameters (4%
  and 3%), 68% of the view parameters, 89% of the site and location
  parameters and 92% of the revision parameters (IFC4 none), where it held 8%
  of the view parameters and none of the last two before. The IFC4 file is
  byte for byte the same; the IFCX files of the tiny models are 54% larger.

- **IFCX carries what an IFC4 export leaves out of a Revit file.** Beside
  the building elements, their types and storeys, `rvt-ifc --ifcx` now
  writes every other element the file saves parameters for, each a node
  whose path is the GlobalId Revit's exporter gives it, under one
  `RevitElements` node of the project: phases (with their name and order),
  design options (with their name and set), views, materials, project
  information and the types no element uses, each with its own parameters
  under `rvtopen::revit::<Group>::<Name>`; an exported element or type also
  gets the parameters it lacked. `--no-ifcx-revit-elements` leaves them out.
  The IFC4 file is unchanged (all 220 tiny-model exports identical but for
  the export time), and the USD and `.frag` files are written before the
  IFCX file gets them. Measured on the tiny
  reference models (both sets, every release from 2018 to 2027) against
  what the Revit API reports (`tools/ifcx-coverage/coverage.py`,
  `docs/ifcx-coverage.md`, which CI runs and fails on a drop): IFCX now
  holds 100% of the phases, design options, materials and project
  information, 92% of the views and 59% of the unused types, none of which
  it held before, and 89% of set 2's placed elements (65% before); Revit's
  own IFC4 Reference View export holds 66%, and none of the others.

- **Links as an IFCX layer: `rvt-ifc --ifcx --ifcx-links <path>`.** A layer over the IFCX
  file holds a node per linked or imported file (`rvtopen::revit::Link`: kind, name,
  linked or imported, saved path and path type, status, Attachment or Overlay, the IFC
  file an IFC link was made from) and, under the project node, a node per link
  placement (`rvtopen::revit::LinkInstance`) with its transform as `usd::xformop` in
  metres, so a linked model's own IFCX composes under it. The main file does not change.
  `rvt::ifc::write_ifcx_graph_links_layer`.

- **IFCX textures as a layer of their own.** `write_ifcx_texture_layer` (and
  `write_ifcx_graph_texture_layer`) writes an IFCX layer to compose over the
  main file (header id `<id>/textures`): each mesh drawn in a textured
  material gets its texture coordinates under `primvars::st` (one `[s, t]` per
  point of its `usd::usdgeom::mesh`, `t` up, as OpenUSD's `primvars:st` with
  vertex interpolation) and a glTF PBR material under `gltf::material`, as
  the IFC5 examples write one, whose `baseColorTexture` is the image's path
  beside the layer (`textures/<hash>.<ext>`; the images come back to be
  written there). Both keys are declared in the layer's `schemas`. The main
  file is unchanged, so a reader that leaves the layer out still draws the
  material's colour.

- **Imported and linked CAD drawings are drawn on their own layers, as their import.** A
  drafting view's or sheet's imported DWG draws every line and text with the import
  instance's ElementId (sheet A2 of the Technical School sample: 762 lines and 23 texts, where
  408 lines naming no element were drawn before, so every drawn entity of the sheet names
  its element), on
  the drawing's own layers (`Thin`, `Medium`, `Wide`, `Hidden`, `Text`, coloured as their
  line styles are, where Revit's DWG export of the sheet puts them), with polylines, splines
  and texts now drawn and the blocks the drawing places (its `SlaveImportSymbol`s) drawn in
  place. `rvt::links::import_graphics` gives an import's curves and texts by layer. An
  import turned in its view is placed by its own axes (the stored matrix's columns).

- **A column a clean join pairs with carries its `Length`.** On a column
  drawn as its record box whose base quantities the rule writes,
  `Qto_ColumnBaseQuantities.Length` is now written as the box's height where a
  clean pair joins it: Revit's export writes it on every such column of the
  BIM4LCA office, 186 of 186 as built and 250 of 250 at building permit,
  equal to that height. The 18 columns Revit draws as a cut mesh, with no
  `Length`, are those a cut slab straddles, which the rule leaves out.

- **Linked and imported models and files are read: `rvt::links` and `rvt-info --links`.**
  Every Revit link, IFC link, CAD link or import, image, PDF, point cloud and topography
  link, with what the Manage Links dialog shows for each (name, status, Attachment or
  Overlay, saved path and path type, file size, resolution, placement count), each
  placement's transform and view, a CAD import's units, settings and layers (with colour
  and pen), an IFC link's source IFC file, a Revit link's phase map, and the keynote
  table, assembly code table and decal paths the `TransmissionData` stream records. On
  the public samples (Autodesk 2014 to 2027, Snowdon Towers, BIM4LCA; 124 files) all 57
  Revit link types and placements, 91 CAD types and 229 CAD placements Revit's API lists
  are found, with their types, owner views, transforms, linked or imported state,
  attachment and path type; of the images, 208 of 210 types and 163 of 165 placements,
  the other two of each being a newer sample file the API was run on. Objects of deleted
  elements and what loaded families hold are left out, as the API leaves them. `--links`
  prints each placement's origin and x axis; `--json` gives the whole transform.

- **A material can carry an image, and the writers that draw one lay it on its
  faces.** `MaterialInfo::texture` holds a PNG or JPEG file's bytes
  (`MaterialTexture`), and a `TriangulatedFaceSet` per-vertex texture
  coordinates (`uvs`, `v` up). glTF embeds the image and draws it with
  `baseColorTexture` and `TEXCOORD_0`; OBJ writes `vt` and `map_Kd`
  (`model_to_obj_textured`, with the images to write beside the MTL); OpenUSD
  writes `primvars:st` and a `UsdPreviewSurface` reading a `UsdUVTexture`
  (`write_usda_textured`, `write_usdc_textured`, with the images to write under
  `textures/`); IFC4 embeds an `IfcBlobTexture` in the material's surface style
  and maps it with an `IfcIndexedTriangleTextureMap`, a mesh of several textured
  materials written as one face set per material. IFCX (no texture coordinates in
  its mesh schema) and Fragments (colour materials) keep the material's colour,
  as do `model_to_obj`, `write_usda` and `write_usdc`, whose output is
  unchanged. Revit's own render appearances are not read for images yet.

- **`rvt-open-mcp`, a local, read-only MCP server over stdio, answers an
  agent's questions about a Revit file.** It is the new `rvt-open-mcp` workspace
  crate (its own `rust-version`, 1.88, rmcp's; `rvt` gains no async runtime and
  stays at 1.87) and targets MCP 2026-07-28, the stateless revision, as well
  as the older `initialize` handshake. `open_model` decodes a file once with
  the decode `rvt-ifc` runs and returns an opaque `model_id`; `get_summary`,
  `list_elements`, `get_element` (by ElementId or GlobalId), `list_rooms`,
  `list_levels` and `get_diagnostics` answer from that same model, so an
  answer and the IFC export cannot disagree, and each element carries a
  provenance object (ElementId, GlobalId, category, class, `BodySource`,
  `ProfileSource`, `SpaceOutlineSource`, `AreaBodyRefusal`, and the file's
  release, build, schema class count and ElemTable layout). `export_ifc` and
  `export_gltf` write to a path the caller names, refuse the model itself, and
  return a summary, the SHA-256 and a `resource_link`, with progress and
  cancellation. It opens no socket: its dependency tree has no HTTP crate (CI
  checks it) and its end-to-end test, which drives the built binary over real
  stdio in both lifecycles and compares its exports with `rvt-ifc`'s and
  `rvt-gltf`'s byte for byte, asserts the server holds no network socket. The release
  archives and the container image carry the binary. Two small public
  functions let it name what the export writes:
  `ifc::step_writer::element_global_ids` (the writer's own GlobalIds) and
  `ifc::schedule_csv::room_rows` (the rooms of `rooms_csv`), with no change to
  any export. See [docs/mcp.md](docs/mcp.md).

- **A body drawn from its saved mesh of flat faces gives its `NetVolume`, as
  Revit's export writes it.** Revit's export takes a curtain mullion's,
  a curtain panel's and a column's `NetVolume` from the volume of its solid,
  and the mesh Revit saved for it is that solid, so where rvt-open draws the
  body from the mesh (the default), every face of it is flat and it
  closes, the volume of the mesh is the quantity. On the BIM4LCA office it is
  Revit's on all 9,678 mullions and 260 panels drawn so as built (9,706 and 269
  at building permit), 1,883 and 260 of which had none. A body with a curved
  face, whose mesh is a tessellation, and an entity not measured get none; a
  column's `GrossVolume` stays out, since Revit omits it on 18 columns at
  permit that nothing tells from the 6 it writes it on; and `NetSurfaceArea`
  stays out: Revit leaves out the end faces of a mullion that its joins hide.

- **A curtain mullion's `NetSurfaceArea` is written on 926 more mullions of the
  BIM4LCA office as built, 924 at permit.** The rule left out a
  mullion with another lying over one of its ends, and every neighbour of a
  mullion shorter than its own section, because its reading was wrong on 7 of
  the 1,189 it left out. The reading is Revit's on the 159 mullions with another
  lying over an end and on the 767 that meet only a short mullion, none
  different, on 40 and 106 of the office's 220 curtain walls; the 263 whose
  count still gets 7 wrong stay out. The rule rests on the office, the one model
  whose Revit export writes the quantity.

- **A curtain mullion drawn from its saved mesh gets Revit's `NetSurfaceArea`.**
  Where its solid's flat ends are one section each, the mullion's
  `Qto_MemberBaseQuantities.NetSurfaceArea` is the area of the faces along its
  axis plus the end faces its solid keeps (the boxes' count, now read for a
  mullion on any host, where the box's own value was written only on a plain
  one); a mullion with a mitred end gets its lateral area plus the mitre face,
  and the flat end where that is kept. A mullion with a partner (a piece of the
  same run that meets its end) at an end that count keeps is given none, since the
  count reads the boxes of one curtain wall and misses a continuation on another.
  Revit's export writes the same on the mullions of the BIM4LCA housing and
  office whose body rvt-open draws from the mesh Revit saved: 1,634 to 1,658 more
  of each office's mullions read equal to Revit's (the timber office at permit,
  5,292 to 6,950 of 7,872) and the 184 mitred mullions of the housing's large
  files, none different. 13 of Autodesk's samples gain the value on 4,877
  mullions, which no Revit export scores.

- **A curtain mullion with two mitred ends and both kept gets the whole surface as its `NetSurfaceArea`.**
  A bent joint mitres both ends of a mullion that has a bent partner at each, and the rule
  that reads a prism's end faces returned none for two mitred ends, so the 131 mullions of the BIM4LCA concrete
  office as built (and 131 at permit, 134 and 132 on the timber office) got no value although their ends are
  counted right. The faces along the mullion plus both end faces are Revit's value on all of
  them: 528 more values equal to Revit's across the four office files, none different; 122 of 126 exports are
  byte-identical. A prism with two mitred ends and an end not kept still gets none.

- **A multistory stair is written again on each storey its group repeats it
  on, as Revit's export writes it, on Revit 2024.** Where no set
  of a `MultistoryStairs` record covers the span between two consecutive Levels
  of its stairs, and the span is as high as the stair that ends where it
  begins, that stair is written once more with its flights, landing, stringers
  and railings, shifted up by the Level difference, in the storey of the span.
  The copy of the stair and of each part but a railing is named `<name>:2` and
  keeps its original's `Tag`; the stair, its flights and its landing have no type
  object and the flights are `NOTDEFINED`, as in Revit's export. On Autodesk's
  Snowdon Towers architectural the three multistory stairs gain the 53 entities
  Revit's export holds beyond rvt-open's, with Revit's names, storeys and place.
  A copy's `GlobalId` is rvt-open's own, derived from its original's, and its
  record set carries `MultistoryCopyOf`; the rule is inferred from three groups
  of one building, since the file does not say how far a stair repeats, and a
  span it does not reach is counted in the export notes, not copied.

- **A curtain panel drawn from its saved mesh as a vertical box carries its
  `Width`, as Revit's export writes it.** Revit's export gives a curtain
  panel `Qto_PlateBaseQuantities.Width` the longer of its horizontal sides, and
  gives none to a panel whose body is not a box. Where rvt-open draws a panel from
  the mesh Revit saved for it (the default since) and that mesh is a
  closed box of flat faces with its smallest side horizontal, the longer of the
  two horizontal extents is the quantity: Revit's on all 257 panels of the
  BIM4LCA office as built (266 at building permit), none of which had one, and
  the 3 panels whose mesh is not a box, which Revit gives none, get none.

- **A wall's profile opening carries the wall's type name as its `Reference` and
  its profile's area, as Revit's export writes them.** The opening of a
  wall's edited elevation profile now has the wall's `Reference` in
  `Pset_OpeningElementCommon` and `Pset_EnvironmentalImpactIndicators`, and none
  where the wall has none, and, where the wall has base quantities, its `Area`
  in `Qto_OpeningElementBaseQuantities`, the area of the opening's profile in
  the wall's plane, and no other quantity. Revit's export writes exactly these
  on the BIM4LCA terrain files' opening (Reference `MS-2`, Area 7.216427 m2)
  and the Reference pair on all 13 of Snowdon Towers' pocket openings (local
  only). Core Interior's export writes no property sets or base quantities at
  all (its setup), so it shows neither, and rvt-open writes them there as it does
  for every other element of Core. Measured on one opening for the Area, which
  is why it is the profile's area and nothing more.

- **Names Revit keeps in its program, in 13 languages.** `program_names`
  holds the names of built-in categories and subcategories and of system
  families, taken from Revit 2027's public help in each of the 13 languages
  it offers (ENU, CHT, CHS, CSY, DEU, ESP, FRA, ITA, JPN, KOR, PLK, PTB,
  RUS), each entry citing its help topic. A graphics style of a built-in
  subcategory and a system family's types are now named in the language the
  file was saved in (`BasicFileInfo`, "Locale when saved"), English where it
  stores none.

- **A building element proxy drawn from a saved mesh of flat faces gets the
  `Qto_BuildingElementProxyQuantities.NetVolume` Revit's export writes.**
  The mesh Revit saved for the element is the solid Revit's
  `NetVolumeCalculator` measures, so its volume is Revit's where no face of that
  solid is curved, whose tessellation the mesh would then be; a proxy whose body
  is a tessellated profile, and the proxy's `NetSurfaceArea`, whose faces a join
  may hide from Revit's own area, get nothing.

- **A building element proxy takes its own or its type's "IFC Predefined Type"
  where that is an `IfcBuildingElementProxyTypeEnum` enumerator.** In
  each of the twelve BIM4LCA files (six housing, six office) one proxy carries
  `USERDEFINED` under an "Export to IFC As" of `IfcBuildingElementProxy`, and
  Revit's export writes `USERDEFINED` on it; rvt-open left it unset. A proxy with
  no value keeps `NOTDEFINED`.

- **The Python bindings build as a Pyodide wheel, so example notebook 01
  runs in a browser with no install.** `rvt-py` now builds for
  `wasm32-unknown-emscripten` (a thread-count switch, the byte-source
  `Send + Sync` bounds and the command-line tools' allocator follow the
  emscripten target instead of the browser one; native and
  `wasm32-unknown-unknown` builds are unchanged). CI builds the wheel
  with pinned tools, runs notebook 01's calls under Node and Pyodide, and
  opens the notebook exported with `marimo export html-wasm` in three
  browsers. See `examples/notebooks/README.md`.

- **A railing with no predefined type of its own or its type's is `NOTDEFINED`
  on Revit 2024 to 2026, as Revit's export writes it.** Revit's export
  gives every such railing `NOTDEFINED`: the 8 of the BIM4LCA office files, the
  10 of the R2025 models 13 to 17 and the 2 of each held-out pair of 2024 to
  2026; rvt-open left them unset. The 2027 export writes no value on a railing and
  a 2022 file's export parameters are not read, so neither release takes the
  default.

- **A railing's type is named by the latest copy of its type object, which gives the housing's railings
  their `Reference` and `Height`.** Every railing type of the BIM4LCA housing holds an
  older copy with a Finnish name and a newer one with the English name Revit's export carries, so the
  names never agreed and no type was attached. The name from the latest partition that holds one is
  Revit's on all 198 of the housing's railings, and the 237 railings of the housing, the timber office
  at permit and the two terrain office files gain their type, `Pset_RailingCommon.Reference` and
  `Height` and `Pset_EnvironmentalImpactIndicators.Reference`, each Revit's (4 to 241 of 241 and 237
  more, none different); 7 of 126 exports move and the other 119 are byte-identical. A railing type
  object is written for each of them, and `Qto_RailingBaseQuantities.Length` stays out of the housing.

- **Ramp flights carry their type's name, their width and their type's
  material.** The `IfcRampFlight` a container ramp's body moves to gets what
  Revit's export gives it: `Pset_RampFlightCommon` and
  `Pset_EnvironmentalImpactIndicators`, each holding the ramp type's name as
  its `Reference`; `Qto_RampFlightBaseQuantities.Width`, the ramp's width
  read from its record, beside the `NetVolume` the quantities already gave
  it; and the material the ramp's type names, or `<Unnamed>` where the type
  sets none, as the flight's own material. Measured against Revit's IFC4
  exports of the twelve BIM4LCA models and Snowdon Towers Architectural:
  both `Reference` values equal on 22 of 22 flights (none written before),
  `Width` equal on 20 of 20 (none written before; Snowdon's export writes no
  quantities), and the material equal on 22 of 22 (11 before, where the
  others took `default viewport material` from their saved graphics).

- **Ramp flights.** A Revit 2024 ramp that Revit's export writes as a
  container is written the same way: an `IfcRamp` with no body of its own,
  whose first part is an `IfcRampFlight` carrying the ramp's body, with
  Revit's own GlobalId, and whose other parts are the railings the ramp
  generated. Which ramps are containers is read from each ramp's runs: a
  ramp with a run missing a side boundary, or with no run, stays a plain
  `IfcRamp`, as in Revit's export. The step runs in the shared conversion,
  so IFC, IFCX and glTF from the CLI, Python, the MCP server and WebAssembly
  all carry the flight. The plain side rests on one project (the BIM4LCA
  office).

- **A ramp or a geographic element with no predefined type of its own or its
  type's is `NOTDEFINED` on Revit 2024, as Revit's export writes it.**
  Revit's export gives `NOTDEFINED` to the one ramp of each BIM4LCA housing
  file and to 3 of the 23 geographic elements of each of its two terrain files
  (6 and 6 in all), where rvt-open left them unset. No measured file of another
  release and no held-out pair holds either in both exports, so no other
  release takes the default.

- **Revit 2015 to 2023 elements have their `Constraints` Level parameters
  and their `Phasing.Phase Created`,** read from each element's own native
  record, held to the same Autodesk samples' 2024 saves.
- **Revit 2015 to 2023 beams are drawn along their location lines**, and
  walls are joined by their join lists, a wall at an angle following its
  line; held to the same samples' 2024 saves, not scored against a Revit
  export.
- **Pipes have their type, cylinder and ports from their own native record on
  Revit 2015 to 2027,** and Revit 2026 and 2027 pipes, ports, door and window
  cuts and the properties of 2025 are read as on 2025.
- **Furniture Systems are written as `IfcSystemFurnitureElement`,** the class
  of Revit's own IFC4 export of the 2018 `rac_basic` (one project, 3
  elements).
- **A door type's `FireRating` and a family type's `Manufacturer` are
  written**, read from the family type table's entries; a type whose copies
  disagree gets neither, and the diagnostics count it.

- **The progress an open reports covers the recovery over the element
  records.** After the last `Partitions/*` stream was inflated, the
  decoder reported nothing until the saved graphics, and on Core Interior
  that stretch was most of an open: the viewer's bar swept with "Building the
  model". A new stage, `partition-recovery`, counts the recovery's steps
  (`rvt::control::Stage::PartitionRecovery`, printed by `rvt-gltf --progress`
  and passed to the viewer's `progress` function), and the viewer's card shows
  it as "Reading element records" with its count. The last stream hands
  straight over to it, so the card does not name what comes after the streams
  for an instant. No export changes.

- **A column drawn as its type's rectangle gets the `Length`, `CrossSectionArea`,
  `OuterSurfaceArea`, `GrossVolume` and `NetVolume` its saved mesh gives.**
  The BIM4LCA housing draws 50 of its timber file's 54 columns (and 4
  of the concrete file's 7) as the rectangle their type's section gives, a body
  neither box rule nor the saved-mesh pass took, though Revit's export
  writes the four on every one. The mesh Revit saved for such a column is now read
  for its quantities only, as a beam's and a wall's are, and where it is one closed
  solid of flat faces that is a prism along the vertical they are written,
  creating `Qto_ColumnBaseQuantities` where the column holds none; no value a column
  holds is replaced, and the body stays the rectangle. On the housing they read
  equal to Revit's on 52 of the timber file's 54 `CrossSectionArea`,
  `OuterSurfaceArea` and `GrossVolume` (from 2) and 54 of 54 `NetVolume` and
  `Length` (from 4 and 25), 7 of 7 of the concrete file's and 5 of 5 of each terrain
  file's, 526 values on six files, none different, the four columns of a chamfered
  concrete family reading Revit's section and not the rectangle's. Core Interior
  (107 columns, whose Revit export holds no base quantities) and Autodesk's
  `rme_advanced` and `rme_basic` of 2024 to 2027 (4 struts each, whose section is
  not their type's rectangle) gain them too, which no Revit export scores; the
  office's exports are byte-identical. Reading these columns' graphics costs memory
  on some files (base and head timed in turn on one runner,
  three rounds): Core Interior peaks at 536 MiB where it peaked at 437 to 453, the
  two timber housing files at 37 MiB more (1.04 times), and no other file moves
  outside the runs' noise. `--no-saved-meshes` runs no pass, so it leaves these
  quantities and this cost out.

- **A flat roof written as a slab carries its `Perimeter`, the length of the
  outline of the profile its body extrudes.** Revit's export writes a
  roof's `Perimeter` in the file's unit, where a floor's is the same length in
  feet, unscaled: on the BIM4LCA office as built it is the
  outline's length on all 10 roofs, exactly on the two read to the micrometre
  (`Basic Roof:KA-1` 1461758, 197,888.88 mm, and `Basic Roof:YP-1` 2991742,
  158,585.00 mm), and 10 of the 29 values the measurement finds missing are
  written. A floor's, a base slab's and a stair landing's `Perimeter` stay
  out, and a roof whose profile has holes gets none: whether the export counts
  a hole's outline in the value is unmeasured. A roof whose outline has a
  corner that is not a right angle gets none either: an arc of its sketch
  reaches the outline as chords, whose length is short of the arc's.

- **A room whose stored solid neither the walk nor the span closes takes its
  floor's outline from the solid's edges, on Revit 2024.** A
  room solid lists its faces and, before them, its edges. Each edge names
  its two faces and gives each face's (u, v) at two of its points, so a wall
  face that is not a rectangle gives its real end, which its uv box (all the
  walk and the span read) does not. The floor's edges, each drawn as the
  wall it meets, give the outline (`SpaceOutlineSource` `stored_solid_edges`,
  counted in `exported.edge_outline_spaces`).

  The BIM4LCA office's room 3095831 at building permit, which kept its box,
  is now 1864.737 ft² against the 1864.74 of Revit's IFC4 export, and
  Snowdon Towers' room 830902 304.059 ft², within 0.001 ft² of Revit's area
  for it (`Vim.Room.Area` in the model's later VIM edition, local only). On
  every room of Autodesk's samples,
  the office and the Revit 2025 models that the walk or the span already
  reads and this rule accepts, the edges give the same outline, to 0.01 ft²
  in area and 0.001 ft on its extent.

  It is read only where every edge's two planes give it the same ends and
  the solid holds no point between its floor and 4 ft above it except on a
  vertical edge, so that a raised floor, a step, a pocket or a low bulkhead
  refuses it. Snowdon Towers' room 2181757 shows why: its floor is 5172.857
  ft², its section 4 ft above the floor is 5177.493, and Revit's area for it
  (`Vim.Room.Area` in the model's later VIM edition) is within 0.001 ft² of
  that section and 4.6 ft² over the floor. It keeps its box.

- **`rvt-sheet --view-id` draws a plan view by its ElementId.** `--view`
  reads its argument as a name first, so a view named "123" hid the view
  whose ElementId is 123; `--view-id` reads only ids (plan views, sections
  and elevations), and cannot be combined with `--view`, `--level` or
  `--sheet`. On the Revit 2023 basic sample each plan view drawn by id is
  byte-identical to the one drawn by its name.

- **A Rust caller can set how many values one saved-graphics graph may
  hold** with `saved_meshes::attach_scoped_with_limits_and_control` and
  `SavedMeshLimits::with_max_graph_values`. A graph over the limit is left
  out of the attach pass and its elements keep their bodies with the usual
  refusal; the other attach calls keep the one-million-value default.

- **An element still drawn as its record's box says why its saved mesh was not
  used.** After the pass that draws a box from the mesh Revit saved for
  it (Revit 2023 to 2027), each box that stays one has a `SavedMeshRefusal`
  property in its `RvtElementRecordGeometry` set: `no_saved_graphics`,
  `no_saved_mesh`, `no_triangles`, `element_id_shared`, or `partial: ` and the
  decoder diagnostics that left the mesh partial (`unsupported reachable
  graphics class ...`, `shared curved edge ...`). The diagnostics count them by
  reason in `exported.saved_mesh_refusals`, and the decision log
  (`rvt-ifc --export-decisions`, the MCP server's `explain_element`) names the
  reason of each element as `saved_mesh_not_used`. No body is drawn
  differently.

- **The saved-graphics reader reads a `GEllipse` as a surface profile**, so
  a revolved dome whose meridian is an ellipse (a pendant light's shade)
  meshes instead of keeping its box.

- **A shading device carries its type's name as `Pset_ShadingDeviceCommon.Reference`,
  the set Revit's IFC4 export writes it in.** Revit's export of the BIM4LCA timber
  office as built writes that property on all 44 of its `IfcShadingDevice` and on no
  other element, and rvt-open writes the same 44 shading devices, so the set joins the
  ones a Revit export confirms and the value is the type name rvt-open already writes
  as `Reference` in every other confirmed set. `IsExternal`, which Revit's export
  also writes on those 44 and on their type, stays out: no rule read gives it.

- **`rvt-sheet --view` draws one plan view, with its annotation.** It reads
  each plan view's name, level, view range and crop box from the file, and
  draws the elements between the view's bottom clip and cut plane, cut at its
  crop, with its room tags, text notes, grid lines and heads, and linear
  dimensions as labels. `--level <name|mm>` with `--cut-height` draws a
  level's band; `--list-views` prints the plan views. Scored with
  `tools/dwg-oracle/score.sh` against the authoring tool's DWG exports of
  35 plan views of Autodesk samples, linework F1 went from a median of 0.536
  to 0.749 (30 of 35 views better; enlarged plans from 0.03-0.23 to
  0.83-0.90), and text F1 from 0 to a median of 0.043 (mean 0.155, up to
  0.66). Dimension F1 stays 0.
- **`rvt-dwg` reads DXF files larger than 512 MiB.** DXF has its own input
  limit (3 GiB; DWG keeps 512 MiB) and is streamed from disk instead of
  loaded first, so a 750 MB DXF re-saved from a 92 MB DWG reads back.
- **`tools/dwg-oracle/score.sh` takes a layer-map path** as a fifth argument,
  draws each plan row's own view with labels on, and aligns its summary with
  awk, so it no longer fails where `column` is missing.

- **`rvt-sheet --view` leaves out what the view hides, and draws walls cut at
  their openings, on the export's layers.** It reads each plan view's hidden
  categories (its own, or its view template's) and hidden elements, its
  annotation crop (text, tags and dimensions outside it are left out), and
  whether it is placed on a sheet (of several views with one name, that one is
  drawn). A wall the cut plane cuts is drawn broken at each door, window or
  opening the cut plane crosses. Layers follow the authoring tool's default
  (AIA) export layers by category, with walls on `A-WALL` or `I-WALL` by their
  Function. Over 35 plan views of the public sample projects, text F1 went from a median
  of 0.043 to 0.139 (mean 0.155 to 0.180, 7 views better, none worse), and
  wall layers match better (for example `A-WALL` F1 0.93 to 0.97, and `I-WALL`
  0 to 0.83, on two views). Linework F1 is level (median 0.749, mean 0.677 to
  0.681).

- **`rvt-sheet --view` draws family plan symbols, projection and overhead
  lines, the project's own lines, and site plans turned to true north.** Each
  family instance's plan symbol (door swings, window and fixture lines) is
  drawn through the instance's own transform, so its flips and hand are the
  instance's. Elements wholly below the cut plane are drawn as the edges of
  their bodies seen from above instead of their outlines, and stairs and
  railings the cut plane cuts draw their part above it as overhead lines on the
  `-MBND` layer. Model lines, room separation lines and the view's own detail
  lines (legend views drawn as plans among them) are drawn. A view whose axes
  are turned (a site plan set to true north) is drawn in its own axes, and
  grids are left out where the view hides them. Over the same 35 plan views of
  the public sample projects, linework F1 went from a median of 0.749 to 0.783
  (mean 0.681 to 0.751, 29 views better, 6 worse); the two site plans from
  0.007 and 0.021 to 0.473 and 0.529, and the legend view from 0 to 0.942.

- **`rvt-sheet --view` draws each project line by what owns it, grids to
  their extents in the view with their heads, and hides what lies under a
  roof.** A line that only shapes another element is no longer drawn: a
  family's own lines, the sketches of ceilings, roofs, railings, stairs, walls
  and openings, sweep paths, and area boundaries (area plans only). Model and
  detail lines go on `A-DETL`, room separation lines on `A-AREA`, property
  lines on `C-PROP-LINE` in every plan, the boundary sketches of floors,
  toposolids and building pads on their category's layer, and rooms as the
  export's room polylines on `A-AREA-BNDY`. Grids run to their extents in the
  view, out to the annotation crop, with a head (a circle and the grid's name,
  `S-GRID-IDEN`) at the ends the view shows one; grids whose plane's x axis
  points up are drawn too. A view's scale is now read the right way round
  (it is stored as 0.01 for 1:100), so text heights and the annotation crop
  are their real sizes. Over the same 35 plan views of the public sample
  projects, linework F1 went from a median of 0.783 to 0.815 (mean 0.751 to
  0.781, 27 views better, 6 worse) and text F1 from a median of 0.139 to 0.291
  (mean 0.179 to 0.336, 29 better, none worse).

- **`rvt-sheet --sheet` draws a sheet, `--view` draws sections and
  elevations, and every drawing can be written as a vector PDF.** A sheet is
  laid out as the authoring tool's DWG export with views merged lays one
  out: each plan, section and elevation on it in model space, shown through
  a viewport at the view's scale, placed so that the view's internal origin
  lands where the sheet puts it (`Viewport.m_offset`); the title block's
  lines and fixed labels, the sheet's text notes and detail lines and each
  view's title in paper space (`Layout1`). Sections and elevations are their
  elements' edges inside the crop box, projected onto the view's plane (no
  hidden-line removal yet). `--list-sheets` lists the sheets and their
  views. `--format pdf` writes one page: a sheet at full size with model
  space clipped to each viewport, a view at its scale; `rvt-dwg pdf-check`
  scores a PDF's segments against the DXF it came from and names points that
  lie on no linework. The DWG and DXF writer gives each sheet its own
  viewport first: a DWG stores no viewport ids, and without it a reader
  takes the first view's viewport for the sheet's own and drops that view.
  `tools/dwg-oracle/score.sh` scores sheet rows (paper space with model
  space seen through each viewport) in DXF and DWG, and checks the PDF. Over
  the 96 sheets of the public sample projects that have the authoring tool's
  DWG export (2023, 2025 and 2027), sheets went from not drawn to a linework
  F1 median of 0.718 (DXF and DWG alike; text F1 median 0.135 as DXF, 0.148
  as DWG); the 35 plan rows are unchanged (median 0.815, text 0.291), now
  scored as DWG too; all 131 PDFs draw their DXF's linework (precision and
  recall at least 0.99).

- **`rvt-info --site` reports a project's site.** Its latitude and
  longitude, the internal origin's position in shared coordinates (feet)
  and the turn of the internal x axis from the shared one, as a
  `=== site ===` block and as `site` in `--json` (described in
  `docs/schemas/summary.schema.json`). It is off by default, since a real
  project's site gives its building's address away; with `--redact` the
  site is the marker `<redacted: site location>`, and a folder inventory
  refuses the flag. The same from the library (`RevitFile::site_location`),
  Python (`site_location_json()`) and the browser build (`info` with
  `site: true`). `tools/re/site_vs_ifc.py` compares an export's site with
  Revit's export of the same model (latitude, longitude, the site
  placement's turn and location, and true north) without printing the
  values.

- **A sloped floor drawn along the plane its shape-edited corners lie in gets
  its `Qto_SlabBaseQuantities.Depth` and `GrossVolume` on Revit 2024.**
  Other releases keep neither until a file of theirs is
  measured. Revit's export writes the volume of the slab there, the type's
  layers' total thickness times the cosine of the slope for the `Depth` and
  that times the floor's `GrossArea` for the `GrossVolume`, on all 8 sloped
  floors of the BIM4LCA office as built, where rvt-open wrote
  neither. A level floor of several layers keeps neither: Revit 2024's
  exporter writes its last layer's thickness and Revit 26.4's another value

- **A floor drawn along the plane its shape-edited corners lie in carries that
  plane's slope as `Pset_SlabCommon.PitchAngle`, as Revit's export writes it.**
  The angle of the floor's top plane from the horizontal, the
  arctangent of the length of the gradient of `z = a·x + b·y + c`, is what
  revit-ifc's slope calculator gives a slab with no location curve. Revit's
  export writes it on the 8 sloped floors of the BIM4LCA office (1.9 to 24
  degrees), which rvt-open has drawn along their plane and left
  without the value; the angle of the largest upward face of rvt-open's own body
  for each is Revit's to 2e-7 rad. A floor whose plane is not drawn gets none.

- **Every `IfcSpace` says what it is: `RvtElementRecordGeometry.SpaceKind` is
  `room`, `area`, `mep_space` or `family_instance`.** An importer
  could not tell an Area from a room by asking what it is: the only marker in
  a default export was `SpaceOutlineSource`, which says where an outline came
  from, and a filter on its values stops catching Areas when a release reads
  them by another rule (the plan topology gives them values of their
  own). `SpaceKind` is taken from the Revit class of the record the space was
  read from (a room, an Area, a Revit Space (MEP), or any other element whose
  own "Export to IFC As" names `IfcSpace`, as `family_instance`), so it
  holds whatever the outline source is, a body-less Area included, and in an
  export with no geometry too. `SpaceOutlineSource` is unchanged and keeps
  meaning only where an outline came from, which is what decides whether to
  trust a space's area; read `SpaceKind` to tell the kinds apart and never
  filter on the outline source's values (`docs/rooms.md` now leads with which
  property answers which question). No `mep_space` is written today: rvt-open
  reads no Revit Space from a file's partition records, which says what it
  writes and not what the files hold. The same value is `space_kind` on each
  room of the MCP server's `list_rooms` and in a last column, `space_kind`, of
  the room schedule (`rvt-schedule --schedule rooms`, Python's `schedule_csv`,
  the viewer's room schedule); the MCP summary gains `space_kinds`, and its
  `room_count`, which counts every space, is described as that (the tool
  contract in `docs/mcp-tools.*` moves with it). A space whose property set is
  not `RvtElementRecordGeometry` (in principle a wall or floor read through the
  schema walker) is written without the property, never with a guess, and
  counted: the diagnostics gain `exported.space_kinds` and
  `exported.spaces_without_kind`, and `rvt-ifc` says so in its summary when it
  is not zero. `RvtElementRecordGeometry` is rvt-open's own set, so the property
  is in no `Pset_` count, no `decoded.parameter_value_count` and no
  property-set census. The library builder `ifc::build_ifc_model` writes the
  property sets its caller gives it and adds no kind. A new check,
  `tools/re/space_kinds_vs_ifc.py`, runs in Measure on every model and sample
  and in the IfcOpenShell job of CI. It fails on a space with no kind, with an
  outline source it does not know, or with a kind that disagrees with its
  outline source, and its run total fails on a model whose result saw fewer
  spaces than its export counted or whose geometry export lost the outline
  source; CI shows it failing on copies of Core Interior's export with the
  property renamed, every room called an area, and every room's outline
  source made an Area's, and runs it on an export with no geometry. On
  a run the 117 models and Autodesk
  samples exported held 4,453 `IfcSpace`s, every one with a `SpaceKind`:
  3,733 rooms, 628 Areas and 92 family instances, and no `mep_space`. The
  BIM4LCA office holds 308 at both stages (234 rooms, 30 Areas, 44 family
  instances). The check passes on all 117: no `area` outside the Area outline
  sources and no other kind inside them, on the 66 models and samples that hold
  spaces and among them the 18 held-out ones and the six `rac_advanced` saves
  scored against the IFC2X3 export (counts only).

- **Every `IfcSpace`'s plan area and outline is scored against Revit's export,
  and says where its outline came from.** Measure's new
  `space_profiles_vs_ifc` scorer pairs the spaces of rvt-open's export with
  Revit's and counts those within 0.1% in area and 0.01 ft in outline (outline to outline, and by the mesh's vertices); the
  IfcOpenShell CI job runs it on Core Interior (116 of 116 rooms) and RE1
  Architecture (11 of 11) and fails below those counts. A room's
  `RvtElementRecordGeometry.SpaceOutlineSource` is `stored_solid` where its
  outline was read from the room's stored solid and `record_box` where the
  body is the record's bounding box and its plan area is the box's, not the
  space's (`saved_mesh` with `--saved-meshes`, `family_body` for a family
  instance or Revit Space drawn as more than its box, `none` for an Area,
  which has no body). A family instance written as a space gets the property
  too. `exported.bounding_box_spaces` in the diagnostics and a line in
  `rvt-ifc`'s summary count the spaces drawn as their record's box. What an
  `IfcSpace` holds per release, and what is measured where, is in
  [docs/rooms.md](docs/rooms.md).

- **A wall, a floor and a stair get the `LoadBearing` Revit's exporter calculates for them.**
  `Pset_WallCommon.LoadBearing` is true when the Structural box of the wall's record is set and its
  usage is Bearing, and false otherwise; `Pset_SlabCommon.LoadBearing` is whether the floor's Structural
  box (`FLOOR_PARAM_IS_STRUCTURAL`) is set, and a stair whose box is unchecked gets false. They are
  written on Revit 2024 and later; a parameter named for the property still replaces the value. They
  read equal to Revit's on 4,006 of the 4,253 walls the censuses hold (the BIM4LCA models, the R2025
  models and RE1; from 2,372), 294 of 313 slabs (from 171) and all 168 stairs (from 52), none different,
  and on the 138 walls of the held-out models of those releases. The 247 walls left are an IFC2X3 pair of
  2018, counted apart. Autodesk's samples of Revit 2024 to 2027 and Core Interior, which no Revit export
  scores, gain the property on their walls and slabs (6,041 elements across the 60 exports Measure keeps
  that move, each in the set it already held); no element is added or removed. A stair with a checked
  box, a wall whose usage is Shear or Combined, and walls, floors and stairs before Revit 2024 are left
  without: no model holds the first two, and the older models show only the false state. Timed on 26 files of Revit 2024, the change reads 0.96 to 1.04 of `main`'s time and 0.95 to 1.00 of its
  peak memory.

- **The file's sun settings and each view's display options are read, and the
  viewer's Daylight panel starts from them.** `rvt::sun_settings` reads every
  `SunAndShadowSettings` element (named presets and each view's own setting:
  type, start and end, interval, azimuth, altitude, ground plane, relative to
  view) and each view's graphic display options (visual style, cast and
  ambient shadows, sun, ambient and shadow intensity, sketchy lines, depth
  cueing, background, exposure). The export model carries them (`sun`), the
  IFCX site gets `rvtopen::sun` (the sun a viewer starts from and the named
  presets), and the `.frag` metadata `sun`. The Daylight panel takes its date,
  time, study range and step from the default 3D view's own sun setting (or the
  project's first preset), turns shadows on when that view casts them, and says
  where each value came from; every field can still be changed.

- **`rvt::research::symbol_graphics`: a family symbol's saved graphics, for
  a sheet printer.** `read` gives each symbol's curves (`GLine`, `GArc`,
  `GEllipse`) as points and its solids as triangles grouped by face, in the
  symbol's frame, as flat arrays. Each primitive carries its graphics style
  (`m_GInfo.m_categoryId`), its flags, and the chain of `GFilter` conditions
  on its way as stored (`GConditionDir`, `GConditionInt`, `GConditionCut`),
  left for the caller to test against a view; a direction condition is in
  the symbol's frame, like the geometry. A walk stops with a diagnostic at a
  visit or point budget, and a curve that would need more than 4,096 samples
  is not read. A nested family instance is
  its symbol's id and transform, so a shared symbol is read once.
  `placements` gives each family instance's symbol and placement. On the
  BIM4LCA as-built office it reads 1,406 symbols for 16,400 placed
  instances. Behind `unstable-research`.

- **A title block's labels are drawn with the sheet's and the project's
  values.** A label in the title block family (`m_tagNoteData` of its
  `FamilySymbol`) names the parameters it shows, its point, box and
  alignment; the values come from the sheet (name, number, drawn and checked
  by, dates), the project information (name, number, client, issue date) and
  the scales of the views placed on the sheet (one scale, or "As indicated").
  On the Technical School sample's sheet A2 all ten labels are drawn, centred
  and right-aligned where the authoring tool's own PDF of the sheet places
  them. `rvt-sheet --sheet` and section views now also write SVG.

- **The viewer selects elements in a model's sheets, plans, ceiling plans,
  sections and elevations as Revit does.** Hovering pre-highlights the whole
  element under the cursor in Revit's pre-selection colour and names it in the
  status line; a click selects it, Ctrl and Shift add and remove, Tab cycles
  the elements under the cursor and offers a chain of joined walls or lines, a
  window drawn left to right selects what lies inside it and one drawn right to
  left also what it crosses, Esc clears and Ctrl+Left Arrow restores. On a
  sheet a viewport selects as one element until a double-click activates it.
  The panel shows the selected element's properties, the selection count shows
  in the drawing's toolbar, and the 3D view and scene tree follow the drawing's
  selection and the other way round. "Select elements by face" makes fills and
  closed outlines select from inside. A left drag now draws the selection
  window in a model's drawing; a middle drag, or a left drag with Space held,
  pans.
- **Sheets and views drawn from a model name the element each line, text, fill
  and dimension draws** (`Entity2d::element`, written to SVG as
  `data-element`): model elements by their ElementId, and text notes, room
  tags, dimensions, grids, levels, detail lines, filled regions, title blocks
  and viewports by theirs.

- **The viewer has a Daylight panel: sun, shadows, sun hours, sky view factor
  and a daylight-factor preview, computed in the tab.** The site comes from the
  file's location (latitude, longitude, elevation, time zone, angle to true
  north; each can be overridden, and the panel says which values are the
  file's, set by the user or assumed). The sun's position for a date and time
  moves the scene's light and casts shadows; sun hours over a range of days,
  the sky view factor and the daylight factor under the CIE overcast sky run on
  sensor grids over the rooms (or the floors) in a pool of Web Workers, drawn as
  a coloured grid with a legend, a readout on hover, a table per room, and JSON
  and CSV exports. The engine is the new `daylight-rt` crate, built into the
  wasm module. On the CC0 demo building (now a gallery sample) against Radiance
  6.0.3: sun hours equal on all 391 sensors, sun directions within 0.014° of
  `gensky`, sky view factor RMSE 0.0016, daylight-factor mean within 0.1 %
  (RMSE 0.13 DF points at 4,096 paths per sensor, a preview: Radiance against
  itself is 0.036).

- **The Daylight panel runs Radiance itself in the browser.** Radiance 6.0.3's
  gensky, gendaylit, oconv and rtrace, compiled to WebAssembly in CI
  (Emscripten 7.0.1 pinned by digest, one source fix in
  `tools/radiance/o_default.patch`) and fetched only when a Radiance analysis
  runs, give the daylight factor under the CIE overcast sky and the
  illuminance at a time under a Perez sky from a weather file, with the
  preview (`-ab 2`) or validated (`-ab 5`) parameters, on the instant tier's
  scene and sensors split over workers that share one compiled module. Weather
  is a PVGIS typical year (the panel links the official service; the file is
  read in the tab, its provenance recorded and "PVGIS © European Communities,
  2001-2026" shown with the result) or an EPW file. On the CC0 demo building
  the WebAssembly daylight factor agrees with native Radiance to RMSE 0.035 to
  0.036 DF points (two native runs: 0.036). Radiance's licence ships beside
  the files and is linked from the panel and the footer.

- **The browser viewer shows a model's sheets and views as drawings.** A
  Drawings list beside the scene tree holds the file's sheets, floor plans,
  ceiling plans and sections and elevations; choosing one draws it in the 2D
  pane as `rvt-sheet --sheet` or `--view` draws it, with pan and zoom: a
  sheet's title block, notes and its views in viewports, a view's elements,
  annotation and crop. Each drawing is made when it is chosen, not at load.
  The Export menu saves the drawing shown as DXF 2018, DWG 2018 or PDF, and
  the 3D view and the drawing each keep their state while the other is
  shown. New bindings `drawingList`, `drawingOpen` and `drawingSave`
  (docs/viewer-api.md).

- **The viewer's demo gallery shows what the reader does now**, each card
  with a line saying what it shows: a door family standing in its template's
  sample wall with the opening cut, and eight of this project's tiny reference
  models from Revit 2018 to 2026 (stairs with a landing and railings, a
  curtain wall with see-through glazing, flipped doors and windows in their
  host wall, columns and beams, duct and pipe runs, mirrored, turned and
  in-place family instances, rooms, a hip roof). `?demo=<id>` in the viewer's
  address opens a sample. The family samples are labelled as the geometry
  they draw, not as a scaffold.
- **The viewer exports IFCX, an IFCX appearance layer, Fragments, OpenUSD
  and the appearance assets**, written from the file in the worker as
  `rvt-ifc --ifcx`, `--ifcx-appearance`, `--frag`, `--usdc` and
  `--appearance` write them, and Element info reads a material's render
  appearance on request: the swatch Revit saved with it, its schema and the
  bitmap files its texture slots name. The wasm package gains `appearance_json` and
  `convert_ifcx_appearance`.

- **The viewer lists a model's links and places a linked model the user gives.** A Links
  list beside the scene tree shows the Manage Links rows of the open file (kind, name,
  status, Attachment or Overlay, saved path and path type, placements) with each link's
  placements under it. A link whose file is not given stays listed as saved, with its
  saved path; nothing is fetched. Giving the linked `.rvt` (the row's Open file… button,
  or dropping a file with the link's name while the model is open) draws it and places
  one copy per placement with the transform the host file stores. New wasm binding
  `linksJson`.

- **The browser viewer shows the decoder's own progress, and says when a
  model is too large for a tab.** The loading card names the stage the
  decoder is in (the stages `rvt-gltf --progress` prints) and fills its bar
  with that stage's count, where it used to sweep and guess "about N s" from
  the file's size. `openRvtBytesWithDiagnosticsModeAndOpenLimits` takes an
  optional fourth argument, a function called with the stage, the count done
  and the count it is out of. `rvt-gltf --progress` now also prints a
  `partition-scan` line for each `Partitions/*` stream as it is first
  inflated, which is most of a project's open, where it printed the stage's
  start and end only. A file whose size says it may need more than a tab's
  4 GiB (at least about ten times its size, the figure of the largest
  reference model; the warning can fire on a file that fits) is warned about
  before the decode and still tried. When the wasm instance runs out of
  memory, the viewer says the model is too large for the browser, how far the
  decode got and where, and that `rvt-ifc` and `rvt-gltf` with `--large-model`
  (streams up to 2 GiB and, on a 64-bit machine, inflating up to 8 GiB, for a
  file of up to 2 GiB), or Python with a larger `max_stream_bytes` and
  `max_inflate_bytes`, can read a larger file, instead of
  `RuntimeError: unreachable`. A stop a long way short of the ceiling says
  "Ran out of memory" and that the file may be damaged, and a panic that is not
  a memory failure keeps its own message.

- **The viewer's info panel lists an element's saved parameters.**
  Selecting an element shows, under "Saved parameters", the same entries
  `rvt-elements` and Python's `decoded_elements()` list for it: instance
  parameters, then the type parameters it takes from its type, each with its
  name, where it is defined, its value as saved and its unit where the entry
  has one (`3 ft · 0.9144 m`, `Yes`, a material's or family type's name beside
  its ElementId). A parameter with no name in the file is listed by its id
  behind a fold that groups such parameters by why they have none, and
  what the read could not list (family slots no definition resolves, an
  instance parameter whose value is its family's default) is counted in a line.
  The panel says so when the file is of a release outside Revit 2015 to 2027,
  when it is of one of 2015 to 2022, which are read experimentally,
  when the element has no saved parameters, when the element has no ElementId
  in the export and when a read failed, with "Try again"; it shows and
  announces that it is reading while it does, and moves focus to the result of
  a read a button started. It is a new binding, `savedParameters`
  (`docs/viewer-api.md`), and it does not read at the open: the export, and so
  every IFC, GLB and diagnostics output, is unchanged. An element is read when
  it is selected, in a worker of its own that reads the `File` the page
  already holds and ends with its answer, so nothing of the file stays
  resident beyond what the page held before, the open's worker is not held up
  by a read, and a read that fails leaves the rest of the panel where it was.
  **Nothing is requested once the first file is open**: both workers are
  bundled into the page and start from blob URLs (the page's `worker-src` gains
  `blob:`, and nothing else in its Content-Security-Policy moves,
  `docs/viewer-privacy-posture.md`), the decoder's glue is a static import and the
  compiled wasm the first open's worker hands over serves the next open, the
  reads and the main thread's IFC, plan and CSV exports, so selecting an
  element, exporting and opening the file again fetch nothing and a page taken
  offline after it has loaded does all three. The first page load is heavier:
  the page's one script grew from 959.29 kB to 999.56 kB (262.82 kB to 271.47 kB
  gzipped) between the build before it and this head, 40.27 kB and 8.65 kB
  gzipped, of which the glue and the two workers (12.91, 12.43 and 9.82 kB, a
  third larger as base64) that used to be fetched later as files are most, and
  this round's panel code the rest; the site holds one script, one stylesheet
  and the wasm. A read has taken 0.74 to 1.04
  times the open's wasm memory, rising with the file, and nothing above 910 MiB
  has been measured, so a selection is read on its own only while the wasm
  memory the page holds is at most 1 GiB; above that the panel asks first,
  saying that clicking may close the tab, and after a read has run out of
  memory, or its worker has gone without a word, that file is read only when
  asked. The page keeps each element's answer, up to 64 elements with the least
  recently selected going first, until a file is opened again, so an element
  selected a second time is not read again. Measured in the viewer tests : on Einhoven every
  one of the 37 tree elements was selected and the panel held, for the 28 with
  parameters, exactly the 369 entries `rvt-elements` prints (332 instance, 37
  type, 8 named), and showed the empty state for the 7 with none; a read took a
  median of 153 ms (most 210 ms) in an instance of 17 MiB, against 23 MiB for the
  open's worker. On Core Interior four elements of four categories match
  `rvt-elements` too; a read took 1.5 to 1.9 s in 275 MiB, against 326 MiB and
  17.3 s for the open. On the BIM4LCA office (62 MiB) a selection read on its
  own: 8 entries in 3.9 s in 943 MiB, against 910 MiB and 66.6 s for the open,
  and the page then kept 2 answers, 4,654 characters of JSON. A read takes 0.74
  to 1.04 times the open's wasm memory while it runs, which rises with the file.
  Under a V8 cap of 927 MiB of wasm memory, between the office's open (910) and
  its read (943), the open succeeds and the read really runs out of memory: the
  panel says so and reads that file only when asked from then on. That office is
  not compared with `rvt-elements`.
- **File Status's Parameters row stops saying the rest are still to be
  decoded.** It said so while `rvt-elements` and Python already listed
  every element's saved parameters. It now counts the values written
  to the IFC property sets and points to the info panel. The panel's "Not
  recovered" note for an element with no property set now names "IFC property
  sets", not "Revit parameters", which it lists itself.

- **The viewer draws a 3D view the way Revit shows it, from the view's own
  Graphic Display Options in the file.** A new View display panel picks any of
  the file's 3D views (the default one on open) and applies its visual style
  (Wireframe, Hidden Line, Shaded, Shaded with edges, Consistent Colors,
  Textures, Realistic), its Sun, Ambient Light and Shadows sliders, cast and
  ambient shadows (ambient shadows drawn once the camera stops), sketchy lines
  (jitter and extension), depth cueing (read, and off in 3D views as in
  Revit), background (none, sky, gradient; an image is only a path in the file
  and is said so) and realistic exposure. Each value says whether it came from
  the view, is Revit's default because it was not read, or was set by you; any
  of them can be changed, and "Use the view's settings" puts them back. The
  view's sun setting and cast shadows drive the Daylight panel, and its shadow
  switch drives the view's. The lighting scheme is not read yet.

- **The openings a fire hose cabinet and a door cut in a wall, and a curtain
  wall's where nothing trims it, are written, and every step left out is
  counted.** A wall's native record lists the elements that
  cut it, in the order Revit's export numbers the wall's openings, and Revit's
  export writes an `IfcOpeningElement` for each that nothing fills. An earlier change
  wrote the rectangular wall openings and measured these three kinds without
  writing them. A cabinet's opening is the box of the solid its symbol cuts,
  placed by its instance, a recess where it is shallower than the wall; a
  door's `WallCutoutGStep` in a wall other than its own (`m_bCutSomething` 0)
  is the door's own opening box where the wall runs across the door's wall;
  a curtain wall's is its record box, half a foot past the wall's faces,
  where the box lies half a foot inside the wall's body at both ends, no other
  wall touches it and every copy of its record agrees. On the BIM4LCA office
  as built Revit's export holds 39 cabinet, 39 door and 70 curtain-wall
  openings of these kinds and rvt-open writes 39, 25 and 27 of them (38, 33 and
  13 of 38, 43 and 72 at permit), every one with Revit's box within 0.01 ft,
  GlobalId, name, type and both `Reference`s; none is wrong. Unfilled
  openings written go from 75 to 169 as built and from 69 to 156 at permit,
  and the census gains 182 and 198 equal property values and quantities as
  built. A door's opening 10 ft
  across a wall that runs along its own wall, and a curtain wall that reaches
  its wall's end, has another wall beside it or has record copies that
  disagree, are not written: `exported.wall_cut_openings_left_out` counts each
  step left out by reason, and the counts close. Three openings as built and
  four at permit (one of them a rectangular wall opening) are written that Revit's export of
  the same file lacks and its export of the sibling file holds: the
  maintainer decided on 2026-11-04 to write them and count them apart, by a
  rule with no ids that the opening and property scorers apply. Four of the
  six have Revit's box in the sibling export to 0.000 ft; the cabinet 3388647
  and the door 1728679, whose cutters moved between the saves, are 0.655 and
  0.130 ft off it. Unlike the 2026-11-03 opening, the host walls' records are
  not byte for byte the sibling file's. The thresholds were fitted on the
  office pair alone: Core Interior and RE1 Architecture are unchanged, the 19
  held-out and spent models' exports are byte for byte `main`'s  and the Autodesk samples' are but `rac_basic` 2024 and 2025,
  which each gain one opening.

- **Revit 2015 to 2023 walls have their `Height` where their record names
  nothing joined to them or cutting them, as on 2024 to 2027 (
  section 9).** That flag comes from the step classes of the wall's native
  record, which on Autodesk's samples of 2015 to 2023 read as on the same
  projects' 2024 saves: 2,894 of 2,896 walls hold the same steps, and all
  2,896 the same flags. Held to the 2024 save wall by wall, 781 `Height`s are
  equal and none differs; 7 are on walls the 2024 save does not have, and 10
  that the 2024 save writes are not written (curtain-gridded walls 573660 and
  573664 of `rme_basic` and `rme_advanced` 2015 and 2019, and two walls of
  `rac_basic` 2023 for which that save writes no quantity at all; neither
  cause is decoded). No Revit export of these samples exists, so an error the
  2024 save shares is not caught. Against Revit's own exports, `modelo_bim`
  (Revit 2023, held out) is 1 equal and none different, and Warmond (Revit
  2021, held out, its export passed through another tool) 91 equal and 45
  different. All 45 are walls Revit's export writes as several objects under
  one Tag, which the quantity scorer now counts. Side areas, footprint and volumes
  are still not written on these releases: on 25 walls whose record allows
  them, the 2024 save draws the wall from its centreline and writes none, and
  the record box's volume differs from that body's on all 203 of their old
  saves, by 0.003 to 3.55 m3; nothing these records give tells those walls
  apart.

- **A wall's `NetVolume`, `NetSideArea` and, where its two sides agree,
  `GrossSideArea` and `GrossVolume` come from the mesh Revit saved for it, as
  Revit's export writes them.** Revit's export takes them from the
  wall's solid, joined to the walls beside it and cut by what it hosts, and the
  saved mesh is that solid: its volume is `NetVolume`, the area of its largest
  vertical face less its holes `NetSideArea`, the area inside the outer loop of
  that face `GrossSideArea`, and the wall type's width times it `GrossVolume`.
  A wall gets its volume where every face of its mesh is flat, the faces close
  into one piece wound one way, and the quantity is not already written by a
  rule of its own. The areas and the gross volume are given
  only of a wall with no more than four vertical faces, its sides and ends,
  because Revit's export writes only a volume of some walls of a more complex
  plan (26 of the office's 581 with quantities, each with five or more) and
  nothing in the mesh tells them from the rest; and a gross area only where
  the wall's two sides face opposite ways and have the same outer-loop area,
  since Revit's choice between two sides that differ is not read. A wall with a
  curved face, a mesh that does not close, or two pieces gets none.

- **Where each decoded element was read from, down to the byte, on request.**
  `rvt-ifc --element-provenance` adds a provenance table to the diagnostics:
  for each decoded element, the partition, stream and offset its record was
  read from, and the copy each body, profile or outline reader took its value
  from (value sources for walls, floors drawn along their shape-edited top,
  roofs from their slopes or an extrusion, room outlines, column sections,
  pipe axes, profiles, stair runs, landings, Areas and family instances drawn
  from their families' own extrusions).
- **Why an element, body, opening or outline was left out, one entry per
  element, on request.** `rvt-ifc --export-decisions` adds a decisions log to
  the diagnostics, at most 5,000 entries a reason.
- **The diagnostics of a Revit 2008 to 2023 project count where its element
  records stop** (`decoded.element_record_stages`, and the `skipped` reason
  `element_record_frame_stopped`), so an export that writes nothing says at
  which stage.
- **`rvt-ifc --family-extrusions` draws a family instance from its family's
  own extrusions**, every circle and arc as a true arc, where they reproduce
  the mesh Revit saved (Revit 2024 to 2027 files). It implies `--saved-meshes`.
- **The export phase in Python and the viewer, as `rvt-ifc --phase` has it.**
- **`ifc::run_export`, one function that builds the model `rvt-ifc` writes**,
  which `rvt-ifc`, `rvt-gltf`, the Python package, the viewer and
  `rvt-open-mcp` all call; `rvt::ifc::step_writer::written_names` and
  `type_objects` give the names and type objects the IFC export writes.
- **The MCP server asks for the provenance table and the decisions log**, gains
  `explain_element`, and its tool answers validate against their output
  schemas.

### Changed

- **A Revit 2027 save's flight types for sketched runs are `USERDEFINED`.**
  Revit's IFC exporter from 27.3 writes a stair flight type whose run style it
  cannot name as `USERDEFINED`, with `NOTDEFINED` as its `ElementType`, where
  earlier exporters wrote `NOTDEFINED`. rvt-open now writes a flight type that
  way on a Revit 2027 save where every flight it types is a sketched run, read
  from the run cell its native record holds. Winder runs, which Revit names
  `WINDER`, and runs whose record isn't read stay `NOTDEFINED`. Stair types
  are taken only by the narrower rule of the next entry: the `NOTDEFINED` stair
  types on the models scored include floors and ladders written as `IfcStair`,
  which have no runs. An exporter older than 27.3 still writes `NOTDEFINED`, and the file
  doesn't say which exporter read it. On every release, a sketched run's
  flight is `NOTDEFINED` even where all its treads give one shape, as Revit
  names a flight by its run's style (no model read so far has such a run). `IfcModel` gains `sketched_runs`: code
  that builds an `IfcModel` with a struct literal naming every field adds it,
  or uses `..Default::default()`.

- **A Revit 2027 save's stair types with no flight are `USERDEFINED`.** Revit's
  IFC exporter names a stair from the runs it counts as flights, and counts a
  sketched run only where its path is one line or one curve; a stair whose runs
  are all sketched on longer paths stays `NOTDEFINED`, which the exporter from
  27.3 writes `USERDEFINED` with `NOTDEFINED` as its `ElementType`, as it does a
  flight type. rvt-open now writes a stair type that way on a Revit 2027 save
  where every stair it types has runs that are all sketched on paths of two or
  more segments, read from each run's record, where those runs are exactly the
  stair's runs rvt-open reads and no export parameter sets the stair's type. The
  path read is the run's centre line against Revit's own flight body on the
  BIM4LCA timber office, whose two such stairs Revit 24.0.5 writes `NOTDEFINED`;
  no Revit 2027 export of such a stair is held. `IfcModel` gains
  `stairs_without_flights`, and `UNNAMED_TYPE_USERDEFINED_CLASSES` names
  `IFCSTAIRTYPE` too: code that builds an `IfcModel` with a struct literal
  naming every field adds it, or uses `..Default::default()`.

- **DWG files saved as 2007 or older keep their annotative-decomposition
  layers.** The DWG reader moves from `acadrust` 0.6.8 to 0.6.9. AutoCAD
  writes `<layer> @ <n>` layers when it saves annotative objects to a 2007 or
  older DWG; an entity on such a layer now reads on it rather than on the
  base layer, so its SVG group is named after it (`0 @ 1` rather than `0`).
  Geometry, colours and drawing order are unchanged. In the ACadSharp
  samples this changes the model-space SVG of the 2000, 2004 and 2007 files
  only.

- **Arrow and Parquet 60.2.0.** The element table's Parquet writer moves
  from Arrow 60.1.0 to 60.2.0, still with the two wasm64 fixes the 64-bit
  browser build needs (buffer alignment, compile-time hash seeds), now on
  top of 60.2.0. Dependency update pull requests leave Arrow and Parquet
  alone, since a bump of a single Arrow crate from crates.io split them
  into two versions; they are raised by hand together with the fixes.

- **The built-in parameter catalog takes the last of Revit's exports of the public samples: the German MEP and architecture sample projects.** Their IFC exports of the releases 2019 to 2027 (125 exports in all, 110 before) fill the spec of 416 ids (412 before), the group of 681 (670) and the category names of 77 ids (76), still from public sources only. Against the Revit API dump of the public samples (the answer key): spec 356 filled / 317 match / 39 differ became 360 / 321 / 39, category names 138 / 131 / 7 became 138 / 132 / 6; group and enumeration texts are unchanged. A property set whose name holds no Latin letter (a family's own group in its author's language: the exports run Revit in English) no longer votes, and a sample `derive_ifc.py --releases` does not list takes the release of its `__pf<year>` name. The names in German, Japanese and Chinese are scored against the 2027 API dump of these two samples too, run in each language: 866 / 867 / 849 ids with a help term (569 / 570 / 552 before), 43 / 73 / 64 terms shown wrong; those 180 (id, language) rows are removed, so 823 / 794 / 785 terms are confirmed and none is shown wrong.

- **The built-in parameter catalog comes from public sources only.** Each field of an entry now has one source, named in its source column: the Revit 2027 API reference (name, enum name), the values public sample files store (storage type), Revit's own IFC export of public samples (spec, group, enumeration texts) and machine-matched Revit 2027 help terms (names in the 12 other languages, `builtin_parameters::localized_name`, cited per entry). A field no public source gives is empty: of the ids the Revit API dump held, 1,903 storage types, 840 specs, 271 groups, 1,191 enumeration texts and 229 category names are no longer filled. Seven ids no public source names are kept with an empty name. The dump is the answer key only: `tools/builtin-parameters/score.py` scores the table against it per field, and `tests/builtin_catalog_sources.rs` pins how many fields each source fills. `field_parameters` takes the storage type of a field's value from the field's own kind.

- **The built-in parameter catalog is refilled from Revit's own IFC export of public samples of every release from 2018 to 2027.** The spec is now filled for 412 ids (303 before), the group for 670 (495), the enumeration texts for 68 rows (48) and the category names for 76 ids (69), still from public sources only. A vote counts among the samples of the newest release that has one (a group Revit renamed takes its newest name), the properties of schedules exported as property sets no longer vote, and a label several ids share goes to the id whose enum name starts with the element's category (the `Height` of a door is `DOOR_HEIGHT`). Against the Revit API dump of the public samples (the answer key): spec 266 filled / 240 match / 26 differ became 356 / 317 / 39, group 445 / 444 / 1 became 493 / 487 / 6, enumeration texts 48 / 48 / 0 became 67 / 67 / 0. The names in German, Japanese and Chinese were scored against Revit's own names in those languages (the dump run in each language): 83.8, 84.0 and 81.3 percent of the help terms matched, and `tools/builtin-parameters/score_labels.py` removes the 346 that differ, so `localized_name` can be missing a language for a parameter that has the others.

- **A decoded graph's fields take a sixth of the memory, and a default
  export reads 6% to 25% faster.** The decoder now builds every
  object's fields as `rvt::research::graph_value::Fv`, which keeps an
  object's values in one slice and its field names once for all the objects
  of a class, where each field was a map entry with a key string of its own
  (a node costs 32 to 34 bytes, not 172 to 215). Nothing an export holds
  changes: 145 of 145 exports are byte-identical to `main`'s, with the same
  diagnostics and censuses. On one runner, three
  rounds each, a default export takes 0.75 to 0.94 of the
  time (the 29 files together 0.83) and peaks at 0.50 to 1.00 of the memory:
  Snowdon Towers Architectural 1,406 to 1,114 MiB, the BIM4LCA office as
  built 1,219 to 945 and at permit 1,363 to 1,034, Core Interior 434 to 327,
  `rac_basic` 2023 348 to 250 and `rst_basic` 2023 320 to 159. The four
  largest files fall 21% to 24%, not the 30% the rows asked for; what is
  left of their peak is the open work.

- **Saved meshes read cone faces.** A `ConeSurf` face failed with
  `unsupported surface ConeSurf`, which kept the whole element's box
. It is read as a cone of revolution about its apex, `v` the
  distance along the generator. With `--saved-meshes` RE1 Plumbing draws 8
  more pipe transitions, every Revit vertex within 0.001 ft of the mesh and
  all within 0.01 ft of Revit's body (1.08 to 1.10 of its volume: Revit's
  export is a 6- or 8-sided polyhedron). No other body scored against
  Revit's export changes, on RE1, the office or the Revit 2025 models, and no
  default export changes. On Autodesk's 2024 samples, which have no Revit
  export, `--saved-meshes` draws 471 more bodies: counted, not
  scored. The two RE1 Electrical panels names keep their box for
  trims measured earlier.

- **The parameter definitions pass no longer builds the values of the
  `Family` and `FamilySymbol` records it reads two fields of.** The
  pass decoded each of those records in full and kept the record's `m_id` and
  its `m_categoryId` or `m_familyId`, which was most of the pass on a Revit 2015
  to 2023 project. It now reads them as before, with the same checks and the
  same refusals, and builds only the fields it keeps
  (`native_parameters::decode_graph_projected`, `Options::graph_fields`). No
  export changes. The figures are in the pull request.

- **A door or window set in a plain wall is placed on Revit's axes, and its
  `IfcLocalPlacement` says which way it faces.** rvt-open
  wrote the default axes (X along the model's +X, Z up) on every door and
  window, which were Revit's on 115 of the 521 doors and 226 of the 540
  windows it binds to a plain wall in Core Interior, RE1 Architecture and
  the BIM4LCA office as built and at permit, and
  it writes no `OperationType`, so the placement's +Y was all the file said
  of the direction. Now the placement's X and Y are the stored axes,
  reversed where `m_hand_flipped` differs from `m_facing_flipped`,
  Z up and the origin unchanged, and
  `RvtElementRecordGeometry.PlacementAxesSource` says so. Revit's axes are
  the same on all 1,061 doors and windows so placed in those models, on all
  24 doors and windows of the R2025 models and on all 145 of the 2024 to
  2027 held-out models' (counts only), and every door's and window's body
  and opening is where it was in world coordinates, as saved meshes and as
  record boxes, with its GlobalId, type GlobalId and host unchanged (a
  quarter turn swaps the two sides of its box). So `rotation_deg` of the elements CSV and the viewer's
  schedule, the Rotation row of the viewer's info panel and
  `rotation_degrees` of the MCP server's `get_element` are now set for every
  such door and window not on +X (0, 90, 180 or -90), and on one whose body
  is its box `width_ft` and `depth_ft` (the panel's Width and Depth) swap on
  a quarter turn: width is now along the placement's X, the door's width,
  where it was the model's X extent. Core Interior's export gains 138
  `PlacementAxesSource` values and 98 directions. A door bound to no plain
  wall, an element with no stored transform (Revit 2023 and older) and an
  instance turned off the model's axes keep the default axes. On Revit 2025,
  2026 and 2027 the same elements are held to the 2024 save of the same
  project (`tools/re/bodies_across_saves.py`): 124, 96 and 82 doors and
  windows of two Autodesk sample projects, 80, 58 and 45 of them off the
  default axes, are the same, and 28 and 42 the 2024 save places stay on the
  default axes in the 2026 and 2027 saves of `rac_advanced` (counted, not
  scored). The origin is still the record box's centre, more than 0.5 ft
  from Revit's on almost all. Not measured: Snowdon Towers against
  Revit's export, and the memory of the added read of the stored transforms
  (its time is below what a run resolves).

- **A wall that embeds a curtain wall is drawn from the mesh Revit saved for
  it where Revit raised its base.** Measurement found that Revit
  draws such a wall less the curtain wall's prism and less whatever cuts its
  end stubs, and that no record read says which walls keep the stubs. The
  wall's own saved graphics do: on the BIM4LCA office, as built and at
  building permit, the lowest vertex of the saved mesh of each of the 113
  walls that embed a curtain wall is Revit's lowest point to within 0.001 ft.
  Fourteen stand 8.2021 or 9.514 ft above their base, the curtain wall's
  height, and 12 of those 14 meshes are Revit's body to 0.02 ft³ (the other
  two, one wall at each date, are 1.0% under Revit's IFC tessellation of the
  wall and equal to Revit's own `NetVolume` and `GrossSideArea` of it).
  `rvt-ifc`, `rvt-gltf`, the Python package and the viewer now draw a wall
  that embeds a curtain wall from its saved mesh when the mesh starts at least
  0.5 ft above the wall's base and decodes whole, on Revit 2024 to 2027, and
  leave the wall as it was otherwise: a wall that keeps its stubs (2103576 as
  built, 2177158) is unchanged, and so is a wall with a door, window or other
  opening hosted in it (the void its own curtain wall cuts does not count), a
  Tag shared with another entity or a base cut at a floor.
  - The base of all 14 walls Revit raises, 6 as built and 8 at permit, is now
    Revit's with the curtain walls' openings written : walls whose base and top are Revit's
    rise from 598 to 604 of 607 as built and from 577 to 585 of 589 at permit,
    and no other wall's row moves.
  - The 0.5 ft threshold was fitted and checked on those same two files (113
    host states, 10 distinct raised walls); the held-out models and
    Autodesk's samples gave no host to score.
  - The glTF draws the six hosts as built, which have two or more layers, in
    one material, not in their layers; the hosts of one layer keep their
    layer's colour. The IFC keeps every host's layer set.
  - `--no-saved-meshes` keeps the walls' records. A file with no curtain wall
    reads no wall record for this, and the exports of Core Interior and RE1
    Architecture are byte-identical.

- **Four more "Export to IFC As" values are acted on.** On each
  of the four large files of the BIM4LCA housing, 42 `Turning Free Space`
  generic models carry `IfcSpaceType`, 3 generic models `IfcFurniture`, 1 roof
  `IfcSolarDevice` and 1 piece of specialty equipment `IfcTransportElement`, and
  Revit's export writes them as such where rvt-open wrote proxies and a roof. They
  are written as `IfcSpace` (`INTERNAL`, drawn from their saved meshes),
  `IfcFurniture` (`USERDEFINED`), `IfcSolarDevice` (`SOLARPANEL`) and
  `IfcTransportElement` (`ELEVATOR`), each value limited to the class it was
  seen on, and a value that names an entity's type object no longer counts as
  one the export does not apply. 122 of the 126 models measured are
  byte-identical; the values rvt-open writes that Revit omits fall from 163 to 168
  to 27 to 32 on each housing file.

- **Large exports hold their bytes fewer times.** The native passes strip a
  partition's checksum pages where the stream was read instead of in a copy,
  a continuation group made of whole consecutive members is borrowed from the
  inflated stream instead of copied, and the partition's string records are
  scanned chunk by chunk where they lie instead of in a joined copy of the
  whole partition. Exports do not change.

- **Faster exports, same output.** On the Memory workflow's six public
  models `rvt-ifc` takes 33 to 40% less time and `rvt-gltf` 28 to 44% less
  (Snowdon 2024: 132 to 88 s and 101 to 70 s, one run on a GitHub runner),
  and every IFC, IFCX, .frag and .glb is byte-identical to the previous
  build's. Partitions, family documents and the material set are read once
  per file; record graphs, schema objects and quantities are decoded on
  every core, in model order; the IFCX main file is written as it is built.
- **Peak memory is higher on some models.** The `rvt-ifc` peak is higher
  on four of the six Memory workflow models and the `rvt-gltf` peak on
  three. Saved graphics are extracted 256 elements at a time natively too
  (it was 1,024). Two runs, before to after, MiB (`rvt-ifc`; `rvt-gltf`):
  Snowdon 2024 3,444 to 2,559 and 3,441 to 2,552 (26% lower); 3,348 to
  2,111 and 3,352 to 2,286 (32 to 37% lower). `rst_basic` 2024 475 to 381
  and 383 (19 to 20% lower); 463 to 455 and 464 to 459 (1 to 2% lower).
  `rac_basic` 2024 1,207 to 1,528 and 1,211 to 1,431 (18 to 27% higher);
  1,222 to 1,099 and 1,209 to 1,171 (3 to 10% lower). BIM4LCA concrete
  office 2,433 to 2,514 and 2,418 to 2,513 (3 to 4% higher); 2,380 to
  2,512 and 2,390 to 2,511 (5 to 6% higher). BIM4LCA timber housing 2,500
  to 3,431 and 2,508 to 3,431 (37% higher); 2,516 to 3,401 and 2,526 to
  3,399 (35% higher). BIM4LCA concrete housing 2,389 to 3,453 and 2,376 to
  3,453 (45% higher); 2,342 to 3,426 and 2,346 to 3,426 (46% higher). On
  the two housing models the new peak is a short rise while Revit
  properties (`rvt-ifc`) or types and materials (`rvt-gltf`) are read.
  The figures first given here were each run's last stage's peak only.

- **The viewer's first drawing is drawn from the exporter's model, kept by the open.** The first sheet or view drawn after a file is opened exported the whole file a second time. The open now keeps a copy of the exporter's own model (before the later passes), and the first drawing takes it: the same model `rvt-sheet` draws from. `rvt-sheet --viewer-model` draws from the model the open keeps, and `ExportOptions::with_keep_base` asks for it. The figures are in the pull request.

- **A framing element written as `IfcMember` takes a beam's line and mesh
  quantities, in the member's sets.** A Structural Framing element rvt-open
  writes as `IfcMember` now gets the `Length`, `Span`, `Slope` and `Roll` a
  beam gets from its location line, and the base quantities a beam gets from
  its saved mesh, in `Qto_MemberBaseQuantities` and `Pset_MemberCommon`, and
  its type takes a beam type's `LoadBearing` in `Pset_MemberCommon`. Revit
  2024's export of `rst_advanced` 2019 gives its 22 framing members and their
  types those sets, with the names it writes on its beams. Curtain mullions
  and stair stringers keep their own. `tools/re/framing_usage_vs_ifc.py`
  pairs an export's framing with Revit's by `Tag`. A brace that rvt-open
  turns into a member by its type's layout, after the walk, gets them too.

- **An element whose "Export to IFC As" names `IfcGeographicElement` is
  written as one.** On the BIM4LCA housing terrain model measured, 9
  furniture, 9 planting, 3 specialty equipment and 2 floor elements carry the
  value and Revit's export writes them as `IfcGeographicElement`, where rvt-open
  wrote `IfcFurniture`, `IfcBuildingElementProxy` and `IfcSlab`; each now takes
  its own or its type's "IFC Predefined Type" where that is a `TERRAIN`,
  `USERDEFINED` or `NOTDEFINED` enumerator, and the two floors no longer carry
  the six `Qto_SlabBaseQuantities` values Revit does not write.

- **The GlobalId namespace is a user option, and its default is now `rvt-open ifc GlobalId v1`.** Set it with `--guid-namespace`, `RVT_OPEN_GUID_NAMESPACE`, wasm `guid_namespace`, Python `guid_namespace=`, `ConvertOptions::guid_namespace` in Rust). The generated ids of earlier exports change. Revit's own GlobalIds are unaffected.

- **Hand-off values no longer reach the IFC.** Nineteen properties of
  `RvtElementRecordGeometry` were values one stage of the export wrote so a
  later stage could read them back, not facts about the element: the opening
  a window's or door's type and transform give (`OpeningCentreX`,
  `OpeningCentreY`, `OpeningAxisX`, `OpeningAxisY`, `OpeningBaseElevation`,
  `OpeningWidth`, `OpeningHeight`), a turned instance's origin
  (`InstanceOriginX`, `InstanceOriginY`), and the sizes its type and symbol
  give (`TypeWidth`, `TypeHeight`, `CutWidth`, `CutHeight`, `CutSolidWidth`,
  `CutSolidDepth`, `CutSolidHeight`, `BoxWidth`, `BoxHeight`,
  `SymbolWireWidth`). They stay inside the exporter, which works the openings
  and each door's and window's `OverallWidth` and `OverallHeight` out of
  them as before. The trust markers (`BodySource`, `ProfileResolved`,
  `SpaceOutlineSource` and the rest), the identity properties and the
  measured facts stay. Upgrading: nothing user-facing changes value,
  `OverallWidth`, `OverallHeight` and every opening are what they were, and
  only those 19 properties and their `IFCPROPERTYSINGLEVALUE` lines are gone
  from a door's or window's set. An importer that read a door's or window's
  size from one of them reads `OverallWidth` and `OverallHeight` instead; an
  opening's centre, axis and base elevation are in its `IfcOpeningElement`'s
  placement and extrusion. The `*_PROPERTIES` constants of
  `rvt::ifc::export_content` stay, as the names of the hand-offs.
  `rvt::ifc::IfcModel` gains a public field, `filler_sizes` (each door's and
  window's size, serialised when it is not empty), which breaks a caller that
  builds an `IfcModel` by hand.

- **IFCX leaves out the types no element uses unless asked.** `rvt-ifc
  --ifcx` no longer writes, by default, the types that no element names
  (most come from the project template); `--ifcx-unused-types` writes them
  as before. A type an element takes its type values from, names in a type
  field of its record (a railing's or stair's type) or is exported with
  stays. On the tiny reference models the IFCX files are 51 to 53%
  smaller (sets 1 and 2: 22.9 to 10.6 MB, 81.4 to 39.8 MB) and carry 5%
  of the unused types instead of 59%, every other coverage total
  unchanged; on CI's five public sample projects they are 1 to 3% smaller.
  Conversion time is unchanged within noise, the IFC4 files are
  byte-identical, and with the flag the IFCX files are byte-identical to
  before. CI measures coverage with the flag.

- **The viewer's open copies the exporter's model only when the first drawing can reuse it.** The open kept a copy of the model for the first drawing on every open, then dropped it unused for any non-default phase, mode or limits. The copy is now made only for an open at the default phase, mode and limits, so the other opens no longer build it. The first drawing and its output are unchanged. The figures are in the pull request.

- **`rvt-diff --elements` compares resolved values, not the rules that read
  them.** An element whose `LevelBindSource` alone differs, or whose
  `BodySource` differs while its body is the same, is counted unchanged and
  listed apart as a label change (`relabelled` in the JSON, each with its
  `labels`). Two saves of a project whose beams bind the same Level by two
  rules no longer show those beams as changed. A body that differs is still a
  change, with its `BodySource` beside it.

- **The MCP server refuses a `tools/list` cursor and `null` arguments.** The
  tool list is one page and the server issues no cursor, so a `tools/list`
  request that carries one now gets -32602 instead of the whole list, as rmcp
  3.13.0's own handlers do. With rmcp 3.13.0, a `tools/call` whose `arguments`
  is `null` gets -32602 from rmcp; before, it reached the tool and came back
  as a tool error about the missing fields.

- **The MCP server ignores a notification sent before the first request.** With
  rmcp 3.12.1, a notification that arrives before `initialize` (or a
  `server/discover` probe) no longer ends the connection: the server keeps
  waiting for that request. A client that sends only a notification and then
  closes stdin now exits with status 0, like one that closes at once; it exited
  with status 1 before.

- **The MCP server is built on `rmcp` 3.13.0, with `rmcp-macros` 3.13.0.** Both
  are pinned exactly, and the published crates match their release tag source
  for source. The server still serves stdio only and opens no socket.

- **`tools/ci/measure-reference-models.sh` filters Autodesk's samples by
  name, and runs no probe on a sample whose site position stays out of its
  output.** A `MEASURE_MODELS` pattern starting `sample-`, matched against
  the folder each sample is written to (`sample-<year>-<file>`), keeps only
  the samples it matches; a sample left out is neither exported nor probed.
  A filter with no such pattern keeps every sample, as before. A probe on a
  Snowdon Towers sample writes a "not run" line instead of what it read.

- **Lower peak memory in the command-line exports, with identical output.**
  rvt-ifc and rvt-gltf now extract saved graphics 256 elements at a
  time, as the browser build already did, and read the saved
  materials once for all batches instead of once per batch. rvt-ifc frees
  the file before building the graph and the model after it; rvt-gltf
  frees the file before writing the glb. Every IFC, IFCX, .frag and .glb
  output is byte-identical to before on the public samples measured.
  `RVT_STAGE_MEMORY=1` prints each stage's time and peak resident memory
  (Linux), and the Memory workflow measures both on the largest public
  samples.

- **A Revit 2026 or 2027 save is written without an `ObjectType` on any element.**
  Revit's own export of those releases writes none, where rvt-open wrote
  `Family:Type`: of the five held-out pairs saved by 2026 and 2027, 418 typed
  elements of nine classes differed and Revit's export writes no `ObjectType`
  on any of them (counts only), and its export of the same projects saved by
  2025 writes `Family:Type` on every typed element, as rvt-open does for 2025 and
  earlier. A `USERDEFINED` `PredefinedType` states its type in `ObjectType`, so where
  there is none the `PredefinedType` is left unset, as for any element whose
  `ObjectType` was not read. Revit 2025 and earlier are unchanged.

- **A Revit 2027 save is written without a `PredefinedType` on its stairs, stair flights, slabs, members, furniture, doors, windows, walls, railings and roofs.** Revit's own export of the two held-out pairs saved by 2027 writes none on 71 elements of those ten classes (counts only), where its export of the same projects saved by 2024 to 2026 writes one on each (`DOOR`, `WINDOW`, `FLOOR`, `STRINGER`, `NOTDEFINED`...), and rvt-open wrote it. The same export still writes a `PredefinedType` on the 88 building element proxies (`NOTDEFINED`), the 29 opening elements (`OPENING`), the 8 spaces (`NOTDEFINED`) and on every type object, and rvt-open writes those as before, so the types, their GlobalIds and the property sets that depend on a predefined type do not change. The viewer's element panel, the schedule CSV and the MCP server report the `PredefinedType` the export writes, so they say none for those elements too. A class the two pairs do not hold (columns, beams, coverings, curtain walls, plates, footings, ramps, shading devices, the MEP terminals) is not measured on 2027 and keeps its value. Autodesk's public exporter source writes an occurrence's `PredefinedType` only where the element has no type object, from its tag `v27.3.0.12`, so what decides is the exporter's build and not the save's release: a Revit 2027 install with an older exporter still writes the values, and the file does not say which exporter read it. Saves of Revit 2026 and earlier are unchanged. `tools/re/predefined_types_vs_ifc.py` now reads every class that has a `PredefinedType`, every type class and every space, and the held-out scrub keeps its counts.

- **CI reads every tiny reference model's container with a second reader,
  olefile, and holds rvt-open's to it.** `tools/ci/olefile_streams.py` lists
  each `.rvt` and `.rfa` of the tiny models and
  `tests/fixtures/families/empty.rfa` with olefile, runs `rvt-dump --raw` on
  the same file and fails on any difference in the stream names, in each
  stream's stored size, or in the stored bytes. It prints how many files and
  streams it compared, and a directory with no Revit file or a run that
  compared no stream fails. No export changes.

- **A curtain mullion or panel drawn as its oriented box is offered the mesh Revit
  saved for it, and says why where it keeps the box.** rvt-open draws
  a mullion or panel turned or tilted off the model's axes as the box along its own
  axes; the saved-mesh pass took the record box, a beam's box and a turned box but
  not this one, so these bodies were never replaced and carried no reason. On Revit
  2023 to 2027 the pass now draws them from their saved meshes where all of the mesh
  decodes: the BIM4LCA office's 325 (concrete) and 327 (timber) go to 2 and 1,
  `Qto_MemberBaseQuantities.NetVolume` reads equal to Revit's on 323 and 326 more
  mullions of each office (10,001 of 10,003 and 7,875 of 7,876 as built), none
  different, and the boxes left say `partial: disconnected UV boundary`. Autodesk's
  `rac_advanced` of 2023 to 2027 draws all 148 of its oriented boxes from their
  meshes, Snowdon Towers Architectural all 1,019. On Revit 2015 to 2022 the boxes stay
  boxes and now say `not_offered: release_outside_2014_to_2027`. Measured on one
  project with a Revit export (the BIM4LCA office, Revit 2024); the Autodesk samples
  have none to score against.

- **An `IfcPlateType` is written with no `Tag`.** Revit's export gives a
  curtain panel's type object the `Tag` of one of its plates, the first of its
  group in an order of the curtain grid that no record holds (on Vitoria's `ALD26 Before` the 67 plates make 5 types and each `Tag` is
  the first plate of its group). rvt-open wrote the panel type's own ElementId,
  which is not Revit's `Tag` on any of them, so the 269 plates of the BIM4LCA
  office at building permit (260 as built) each disagreed. The type's own
  ElementId is still its `Type Id` property and the MCP server's `element_id`
  for it; members and furniture, whose `Tag`s agree, are unchanged.

- **The native readers' shared preamble is read in less time.** Before
  its first pass over a file's records every native reader reads the schema,
  the history, the element index and the extensible storage catalog. The
  element index no longer searches its layout for the leaves of each of its
  thousands of rows, the schema's checksums no longer format a string for each
  byte, and the catalog reads the document it takes its schemas from without
  building the values of the fields it ignores. No export changes. The figures
  are in the pull request.

- **A Revit 2027 save is written without a `PredefinedType` on its beams,
  columns, plates and coverings as well.** The exporter's public source
  writes an occurrence's `PredefinedType` only where the element has no type
  object, and the creators of those four classes call that helper as the
  creators of the ten classes measured do; this is taken from the source
  and not from a measured export, since no Revit 2027 export holds one of them,
  and a curtain wall, a footing, a ramp, a shading device and the MEP terminals
  keep their value.

- **The unit-test count covers Python too.** CI now also fails when a
  tracked `.py` file outside the top-level `tests/` folder gains a test
  (a `def test...` or `async def test...`, as unittest and pytest collect
  them); none is held today, so the list stays at 412 Rust tests in 68
  files. Paths are read NUL-separated, so a folder name with a space no
  longer breaks the count.

- **A railing is drawn from its saved mesh where its saved graphics are whole.**
  A railing's saved graphics name its parts as instances of
  other elements. The walk skipped the instances flagged hidden in the normal
  draw and forbidden the targets 53246, which hold up to 59% of a railing's
  body, and refused a flip control, which is a grip with no surface. Both are
  read now. On the BIM4LCA office 15 of the 41 railings are drawn from their
  saved meshes (their bounding boxes within 0.01 ft of Revit's export's), as are
  2 on each of the four Revit 2025 stair models and 1 on RE1 Architecture; the
  four stairs, which aggregate their railings, go from 2.6 to 3.0 times Revit's
  volume to Revit's (the stair volume disclosed). Two of the office's railings, the `KAI-3`, are 19.5% over
  Revit's volume, all of it in their posts: the saved graphics hold a round
  post, and Revit's export draws it as a quadrilateral inscribed in that circle,
  the difference of the hexagon it draws on the 30 mm rails of the BIM4LCA
  housing, so the volume reads over where every vertex is within 0.01 ft of
  Revit's surface. 224 bodies on 19 of
  Autodesk's samples change from a record box in the same way, with no Revit
  export to score them. 26 railings of the office keep their boxes: the 22 stair
  railings, and 4 whose faces the parametric reader refuses.

- **`IfcModel::ramp_flight_widths`.** `IfcModel` gains a public field,
  `ramp_flight_widths` (each container ramp's width in feet, by the ramp's
  entity index, serialised as `rampFlightWidth` in the graph form), which
  the export writes on the ramp's flight. A struct literal of `IfcModel`
  that lists every field needs the new one.

- **`IfcModel::container_ramps` and `ExportNote::RampFlights`.** `IfcModel`
  gains a public field, `container_ramps` (the ramps written as a container,
  by entity index, serialised as `containerRamp` in the graph form), and
  `ExportNote` a variant, `RampFlights`, with the
  flights written and the container ramps left out. A struct literal of
  `IfcModel` that lists every field needs the new one.

- **Unit tests are counted, and more checks run end to end.** CI now
  fails when a source file gains a unit test (412 in 68 files are listed
  in `tools/ci/unit-test-counts.txt`, a number that only falls). The
  history-stream readers' malformed-byte tests moved from the source to a
  `hardening` target, which runs them; the 3D camera reader's refusal of a
  skewed basis or a disagreeing view plane and the path scrub's
  idempotence now run as end-to-end targets too, as do the stream evidence
  harness's own tests; the MCP server's empty `RVT_MCP_ROOT` case is
  checked on the built server.

- **`rvt-capabilities --matrix` names the Revit 2023 and 2024 project
  capabilities for what they give.** `element-records-revit-2023` was
  "Revit 2023 elements from their partition element records: identity,
  category and box", though 2023 projects also get wall joins, beam
  cuts, room outlines, storeys, hosts, family and type names, materials and
  layer sets; `typed-project-elements`, the Revit 2024 row, was "Decode typed
  elements from real project files". The two names change, and their notes,
  which still said names, types, storeys and joins were not read on 2023, in
  the text and JSON of the built-in matrix; ids, statuses and evidence do not.

- **The real-file test runner can declare which corpora each target reads,
  keep local-only tests apart, and fail on a check that silently read
  nothing.** `tools/ci/test-targets.txt` takes `corpus=`, `local=` and
  `needs:<corpus>=` options and a `local` class; `verify-real-files.sh`
  leaves out a target whose corpora are all absent, runs `local` targets
  only with `--include-local`, prints its selection with `--dry-run`, and
  with `RVT_REQUIRE_CORPUS=1` fails on any selected test that prints a skip
  line. No target declares a corpus yet, so CI runs the same targets.
  The Revit 2025 material and parameter tests also read `RVT_R2025_DIR`,
  the office model's parameter check is a test of its own, and the
  tier-one and tier-two project-count checks are two tests.

- **Exports read walls' native records once instead of twice, and skip
  per-record hashes no export uses.** Measured on GitHub's runners against
  the previous reader on every reference model and Autodesk's samples, with byte-identical
  output: Revit 2015 to 2023 exports take 4% to 5% less time, 2024 3%, 2025
  3%, 2026 and 2027 1% to 2%, the reference and BIM4LCA models 4%. Peak
  memory is unchanged within 1 MiB except on Autodesk's 2015 rme basic
  sample, 361 to 386 MiB, which is not explained.

- **A release's `SHA256SUMS` has a build provenance attestation of its own**,
  so verifying it and then checking the sums covers every file on the release
  page; and the release workflow can be run by hand on a branch as a dry run
  that builds, packages and scans every archive and publishes nothing.

- **Four rules that wrote values on releases their reports never measured now
  stop at the release they are measured on, and the reports of four more say
  what holds them.** A hollow-section column's
  `CrossSectionArea`, `OuterSurfaceArea`, `GrossVolume` and `NetVolume`
   and a wall sweep's and a ramp's type from its own record 
  are written on Revit 2024 only, the one release they are measured on. The
  wall that embeds a curtain wall is drawn from its saved mesh on 2024 to 2027
  (its records of 2023 name no embed step), and a shaft's cut takes only
  outlines drawn from sketch lines, as a later reading measured. A beam's storey at its
  record box's top, a pipe from its own record, a door's
  origin from its stored transform and a railing's type from its
  payload keep their range: each is held to the project's 2024 save on
  the releases the corpora have a file of, and the doc comments and the report
  say which. None of the exports and none of the diagnostics of the
  measured models moves.

- **`Formats/Latest`: 11 of the 14 residual field names are classified, and
  Revit 2027's flagged fields are shown to hold no instance bytes.** `FieldType` gains `PointerArray` (`0e 13`: `GEdge`'s three
  face and edge arrays, two external pointers each) and `PointerContainer`
  (`0e 53` and `0e 54`: a counted container of external or owning pointers),
  appended to the non-exhaustive enum, and `Flagged` takes byte 2 = 0x04
  (`VarExpr::m_refCt`, an `i32`). The native graph decoder reads the
  instances of six of these fields in Autodesk's sample projects with no
  layout failure, no record left with a byte unconsumed and every non-null
  pointer resolving to an object of its record: `GEdge`'s three arrays
  (111,985 instances each, 57 of 58 projects, all 13 releases 2015 to 2027),
  `VarExpr::m_refCt` (138,477), `VarSketchConstrObj::m_constrElems` (58,876)
  and `VarSketchObj::m_params` (93,092) on 2018 to 2027. Five more fields
  (`LFormatDefaults`' three, `VarFunction::m_args`,
  `VarSketchDimObj::m_refPts`) have no instance in any file read and are
  classified by their header alone. `ZoningAppInfo::first` was `Unknown`
  only because the schema scan cut a field's type at the end of its class's
  4,096-byte window, two bytes after the field name; the scan now reads it
  from the stream. 2027's 339 flagged fields (`DBView::m_horzDirTemp`,
  edit-mode managers) occupy no bytes: the native decoder skips them, and
  97,000 of the 97,005 records of Autodesk's five 2027 sample projects still
  end exactly at their body's last byte (the other 5 fail on a size
  budget), with 110 of the fields' classes among them. Still unclassified:
  `ClassDefinitionRef::m_ref` (no instance in any file read),
  `VarParam::m_pSubst` (31,705 instances in the 2015 to 2017 sample
  projects, every one a null pointer, which two layouts read alike) and
  `VarSketchDimObj::m_dimValue` (none). The coverage gate also reads each
  schema with the exact grammar, which names these fields by the classes
  that declare them (the scan files `GEdge`'s under `GInfo` and
  `VarSketchDimObj`'s under `VarSketchObj`), and fails on a residual entry
  that no longer decodes `Unknown`. The `schema-table` JSON schema gains two
  `FieldType` branches.

- **A roof drawn as the level block of its sketch outline is drawn from its saved
  mesh on Revit 2014 to 2027 too, where the mesh decodes whole.**
  The block is the outline extruded over the record box's full height, which holds
  the roof's reference surface and not its slope or thickness; the mesh is what
  Revit drew. Against Revit's own exports, Snowdon Towers Architectural's 10 roofs
  that move (local only) are within 0.4% of Revit's volume and 0.01 ft of its box,
  where 7 of them were 40% to 125% too large as blocks, and the roof of the T and
  U footprints of the R2025 sample models goes from 37,357 ft3 to Revit's
  1,845.6. The same project's saves now agree: rac_advanced's three 15 degree
  gables are meshes on its 2025 save as on 2026 and 2027. A roof whose mesh does
  not decode whole keeps its block, and a resolved outline stays the body of every
  other class. The outline's own properties (`ProfileSource`, `ProfileVertexCount`,
  `ProfileVoidCount`) and the `SlabShapeRefusal` of a body replaced by its mesh are
  left out, and `ProfileResolved` reads false. **Not measured:** the Autodesk
  samples' roofs have no Revit export, and on 3 held-out roofs two scorers
  disagree. `--no-saved-meshes` keeps the blocks.

- **A roof sloped by several slope arrows is drawn as the planes they
  define, where Revit's export is measured to resolve them so.** Each
  arrow's plane rises from the boundary line its tail is on, at the arrow's
  slope, with the top a plane's own thickness over the cosine of its angle
  above the underside, and the planes meet in hips and valleys. On
  the R2025 sample `20_T_U_Roof` (Revit 2025) the T-shaped roof 4149 is now
  Revit's body, its farthest vertex 3.2e-06 ft from Revit's and its volume
  436.7078 ft³ against Revit's 436.7074 (it was the outline over the record
  box, 4,426.4 ft³). It is drawn on Revit 2025 only, for arrows set by
  their heights. The U-shaped roof 5941 stays its record box: Revit slopes
  its two long outer walls along the arms only, and a roof of its
  configuration (a sloped edge met inside by a reflex edge's extension,
  beside a sloped neighbour at a convex corner) is not drawn either, though
  only the U is measured.

- **A project whose last phase holds no room writes the rooms of the latest
  phase that holds any.** Autodesk's `rac_basic_sample_project` has its
  14 rooms in Working Drawings, the second of three phases, and none in its
  last, Learning Content, so the room-phase rule left out
  all 14 and an importer's room count went from 14 to 0. Where no phase is
  named and the last phase holds no room, `rvt-ifc`, the Python bindings, the
  MCP server and the viewer now write the rooms of the latest phase that holds
  any, because rooms all in one phase cannot overlap and the only Revit export
  of this model holds them. It is a choice by the maintainer (2026-11-05), not a
  measurement of Revit's default: no Revit export made at the last phase of
  such a project exists, and a project with no room in its last phase gets
  earlier rooms that Revit's default might leave out.
  - The diagnostics name the phase and count its rooms in the new
    `room_phase_fallback` (`docs/schemas/export-diagnostics.schema.json`), absent
    in every other export. `rvt-ifc`, `rvt-gltf`, `rvt-schedule` and `rvt-sheet` print a line, and the
    Python bindings raise a `RuntimeWarning` naming the phase and saying to pass
    `phase=` (`decoded_elements()` and `element_counts()`, which take no phase,
    say to export with it). `RevitFile::room_phase_fallback` gives the phase.
  - Every other element still follows the last phase. A phase named
    (`rvt-ifc --phase`, `phase=`, the MCP server's `phase`), the last included,
    is exact and writes none of these rooms. A project with a room in its last
    phase, and a project whose rooms are all in it, are unchanged, byte for
    byte. Only placed rooms count towards the last phase holding a room and towards
    the latest phase that holds any: an Area or an unplaced record does not, and
    a placed room whose phase is unset, unread or not one of the project's is
    written as before and does not either.
  - Measured (a run, 111 exports): the 2016
    to 2027 saves of `rac_basic_sample_project` each write 14 `IfcSpace` of kind
    `room` (0 before), and the other 99 exports, held-out ones included, are byte
    for byte as before. The default is byte for byte the `--phase "Working
    Drawings"` export and pairs 14 of the Revit 2018 export's 17 spaces by
    GlobalId; `--phase` with the last phase writes what the previous rule wrote on all ten
    saves of 2018 to 2027. One project exercises the fallback, and
    the Python warnings are checked by `tests/python/test_room_phase_fallback.py`
    in the full CI, which has not run on this head; the viewer's label has no
    browser test.

- **A room whose phase is not the export phase is left out, and `rvt-ifc
  --phase` names the export phase.** A room's phase is the
  `m_phaseId` field of its `RoomElem` record on Revit 2015 to 2027, not its
  created phase, which is unset on every room. Revit's exporter leaves out a
  room whose own phase is not the export phase, the project's last unless the
  export setup or a view names another, and rvt-open now does the same: the
  diagnostics count the rooms in `skipped` as `room_not_in_export_phase`, one
  item for each phase they sit in (`phase`, new in the diagnostics schema), and
  `rvt-ifc --phase <name|id>` chooses the phase, which the for the
  other elements reads too. A room whose phase is unset, unread or not one of
  the project's is written, and so is an Area or an MEP space. The 621 rooms of
  the 12 models with a Revit export are all in the last phase and in Revit's
  export, so none changes; the rule is unmeasured against a Revit export made
  with the default setup, because no project in the corpus has a room outside
  its last phase and such an export. Autodesk's `rac_basic_sample_project` has
  14 rooms in Working Drawings, the second of three phases, which a public
  Revit 2018 export of it holds: its saves from Revit 2016 on no longer write
  them by default, and write them with `--phase "Working Drawings"`, all 14
  of the 17 `IfcSpace` of that export and no other entity changing (Measure
  a run). Of the 111 exports of the unfiltered
  Measure, 12 move, those saves from Revit 2016 to 2027, and
  the other 99 are byte for byte as before, the held-out models included. Its Revit 2015 save
  keeps them, because both phase rules start at Revit 2016. The Python
  bindings and the viewer export the last phase.

- **A room whose stored solid the exact walk did not close is read again
  from the faces its solid lists, and labelled apart.** The walk stopped at a
  record longer than 0x200 bytes between two faces, walls on lines up to
  0.0015 ft apart left a step no face crosses, a column overlapping a wall
  put a loop partly inside the wall's, and a solid ran past the 64 KB window.
  The solid ends at the count of its list of objects and at a gap of 1,024
  bytes, so the faces of the element that follows are not read, and the work
  is bounded (512 faces, 4,096 pieces; crafted solids take under 10 ms).
  `SpaceOutlineSource` is `stored_solid_faces` where the faces' edges close as
  the walk reads them, and `stored_solid_approximate` where a column overlaps
  a wall (its area depends on whether Revit's export takes the column off),
  an end of one wall edge lies on another, or the outline falls up to
  0.02 ft short of the record box; `stored_solid`
  stays the exact walk's. The diagnostics count both
  (`exported.resolved_outline_spaces`, `exported.approximate_outline_spaces`)
  and the room schedule leaves an approximate room's area blank. On the
  BIM4LCA office as built the 13 rooms that kept their box take an outline:
  nine are `stored_solid_faces`, all at Revit's area to 0.1% (their boxes were
  3% to 67% over it), and four `stored_solid_approximate`, 0.45% to 0.68%
  under Revit's floor area. At building permit 11 of 12 take an outline, all
  `stored_solid_approximate`, ten at Revit's floor area to 0.1%; room 3095831
  keeps its box. 6 of the 8 rooms that kept their box do on a held-out Revit
  2021 project, all 6 at Revit's area. Measure's `space_profiles_vs_ifc`
  compares the faces of Revit's mesh that point up, which read a room under a
  stepped or sloped ceiling as a fraction of itself (room 1671995: 1218 of
  5177 ft²; the 66% room); the new `space_overlaps_vs_ifc` also compares
  the floor, where all 443 office `stored_solid` room scores agree. The six
  `rac_advanced` rooms with round columns, 49 of the 50 `rme` rooms and
  Snowdon Towers' seven keep their box. Core Interior and RE1 Architecture are
  unchanged. A resolved room carries no `NetVolume`.

- **Every box the saved-mesh pass leaves says why, also one it did not look
  at.** An element drawn as a record box, a beam's box or a turned box
  that the pass did not take as a candidate (a stair or curtain wall whose
  parts draw it, an element with no location or no ElementId, a class outside
  the scope a caller asked for) now has `not_a_candidate: ` and the reason as its
  `SavedMeshRefusal`, so that `exported.saved_mesh_refusals` counts every such
  box and not only the candidates whose saved graphics were read. No body is
  drawn differently.

- **Every box says why, on every release.** An element drawn as a record
  box, a beam's box or a turned box that no saved-mesh pass was offered (a
  Revit 2008 to 2022 file, whose saved graphics are not read; a caller that
  turned the pass off; a file whose release could not be read; a pass that
  stopped on an error) now has `not_offered: ` and the reason
  (`release_outside_2014_to_2027`, `saved_meshes_off`, `release_not_read`,
  `pass_failed`) as its `SavedMeshRefusal`, so that
  `exported.saved_mesh_refusals` counts every such box on every release. No body
  is drawn differently, and the files of Revit 2023 to 2027 do not change.

- **`SavedMeshChoice::DoorsAndWindows` (new) and the MCP server's
  `saved_meshes: "doors_and_windows"` draw doors and windows alone from their
  saved meshes, reading less of the file; `saved_meshes: "default"` (new, the
  default) and `"all"` draw every element that would be a bounding box.**
  `saved_meshes::default_scope` now names every boxed element on Revit 2014 to
  2027, as `rvt-ifc`, `rvt-gltf`, Python, the MCP server and the viewer already
  drew them by default; the docs, the viewer's option and its progress stage
  say so ("Draw family instances from saved meshes"). No default export
  changes. A mesh with a face that does not decode still keeps its box, and
  `--no-saved-meshes`, `saved_meshes=False`, `saved_meshes: "off"`,
  `SavedMeshChoice::Off`, `savedMeshes: false` and the viewer's option keep the
  boxes.

- **A wall's shadow cutout step is read as the step it mirrors.**
  A `WallShadowCutoutGStep` names the wall whose record holds the cut
  (`m_otherWallId`) and that wall's step (`m_ggId` is its `m_id`), of the same
  cutter. All 124 of the BIM4LCA office's, `rac_advanced`'s (2024 to 2027) and
  Snowdon Towers Architectural's do: 12 mirror a curtain wall's embed and 112 a
  door's, window's, other family's or opening's cutout. The export reads each
  as that step, so a cut it left out as `shadow_cutout_step_not_read` is
  counted under the reason of the step it mirrors (the office as built:
  `curtain_wall_within_half_foot_of_wall_end` 41 to 42 and
  `door_opening_box_not_read` 1 to 2). No export changes: the opening in a
  shadow's wall is not written until the mirrored step's own rule writes it.

- **A Hermite spline profile is cut at least as finely as its curvature asks
  for.** The grid of a surface of revolution or a ruled surface with a spline
  profile took a step count from the profile's node count or turning, which
  does not bound how far a chord falls from the curve. It is now never coarser
  than before and takes at least the equal steps (at most 128) that aim at a
  chord error of 0.001 ft, from the spline's greatest second derivative over
  its segments; a spline too curved for 128 steps holds the error only as far
  as they do. On the public samples no body changes from a record box to a
  drawn one, and no scored body moves.

- **A railing that belongs to a stair is aggregated under it, as Revit's export
  aggregates it.** Revit's own IFC4 exports put each railing hosted on a
  stair among the parts of its `IfcStair`, beside its runs and stringers: 76 of
  Snowdon Towers' 142 railings (Revit 2024, local only) and all 10 of the R2025
  stair models' 13 to 17 (Revit 2025). rvt-open wrote them standalone, so the body
  of the stair, which has none of its own and is the sum of its parts, was short
  by its railings: 2.74 ft of height and 0.72 ft3 of volume on R2025 model 13. A
  railing joins the stair its record names (`BaseRailing.m_stairsId`, the field
  rvt-open reads a stair railing's length from) on Revit 2024 to 2027, where a run,
  landing or stringer already makes that stair a whole; a stair no part names
  keeps its own body. A railing whose record names a component of the stair
  (`m_stairsComponentId`, a run) stays a plain element, as in Revit's export:
  one of the BIM4LCA office's 26 stair railings, Tag 2598405, which
  Revit's export puts on Level_01 while its stair is in the Basement. The
  stair's height now matches Revit's, but its volume as the sum of its parts is
  larger than Revit's, 2 to 127 times on the office's 13 stairs that hold
  railings, because a railing's body is still its record box where its saved mesh is not
  whole; a viewer drawing the stair's parts shows the same railing boxes
  as before.

- **`rvt-ifc` writes the IFC as it builds it.** The STEP text was built
  whole in memory and then written. It is now handed to the file every MiB,
  after the file handle and the partitions it keeps inflated are released.
  The bytes are the same. The text goes to a file beside the output, renamed
  when whole, so a failed export leaves no truncated file under its name. On
  the BIM4LCA office the text is 68 MB and the handle 362 MiB of inflated
  partitions; the saved-graphics pass, which runs before, still sets the
  peak there. With `--observation` the text is still built whole,
  since the witness reads it back. `rvt::ifc::step_writer::write_step_to`
  streams to any writer.

- **CI measures IFCX coverage on the tiny reference models set 1 too.** The
  `fixtures-tiny-1` asset now holds each model's Revit API dump
  (`<recipe>.api-dump.json`), as set 2's does, so `tools/ifcx-coverage/coverage.py`
  checks set 1's floor in CI; set 1's element parameter floor is raised to the
  2706 that main carries now (2442 before).

- **The provenance table names the records behind a wall's layers, an I-section
  beam, an Area's Levels, a tread landing and a spiral run, and the `current`
  copy rule is read in CI.** With `--element-provenance`:
  - a wall drawn at its type's thickness or in its layers lists the type's
    layers (`wall_type_layers`), a beam or column drawn as its type's I section
    lists the type's six section entries (`type_i_section`, before listed for
    a column only), and an Area lists the block of every Level its base and
    height compare (`area_levels`, one part for each Level);
  - a landing drawn as its runs' tread lists the landing type's record and the
    record of each distinct run type of its stair's runs, and a spiral run
    lists its run type's record, as a straight run already did.
  - The export itself is unchanged: only the provenance table gains sources.
  - The `current` copy rule is on one of the 92 models a run
    read, the BIM4LCA office at building permit (the sketch lines of 3 of its
    floors, the Sketch curve list of one), and on none of the readers
    `instance_transform`, `sketch_line_data` or `roof_line_data`. CI's tier-two
    job now also fetches that permit file (`research/bim4lca-models.tsv`), and
    `tests/value_sources_offsets.rs` reads its sources at their bytes and fails
    if the office stops taking the rule.
  - No element has `selected_frame_box`, a body whose profile no profile reader
    noted, on any of the 92 models (the same run), so the text that called it a
    missing source is now the stated fallback it is. Of the four values
    listed, one still has no source, with its reason in
    `docs/export-diagnostics.md`: a rectangular column's two sides, which only
    decide whether its box quantities are written. Other inputs of the bodies
    have none either (a wall's top, base and end rules, its orientation and
    flip, a tapered wall's face angle, a beam's rotation, the partner lists of
    joins and cut-loop sizes); did not list them and they are filed
    apart.
  - Measured on this change: the 31 exports of a run
    (no `ifc_flags`; Core Interior, Einhoven, the four RE1 models and
    Autodesk's samples of 2024 to 2027) are byte for byte main's
    (`ifc.sha256`), so the default export is unchanged, and its
    `same-project gates` job passed. A run (the 92 models with
    `--element-provenance`) counts the new sources: `wall_type_layers` on
    1,973 elements of 29 models, `area_levels` on 483 Areas of 17,
    `type_i_section` on 557 elements of 5 (none on a CI gate model),
    `native_run_type` on 84 of 17 and `native_landing_type` on 82 of 8;
    `current` stays on the one permit office (the 2021 `rac_advanced`, after
    has none: its 25 Areas read `area_plan_topology`) and
    `selected_frame_box` on none. The Corpus health job, which runs
    `tests/value_sources_offsets.rs` on the permit office and the new readers,
    passed .

- **A beam whose type is a rectangular tube is drawn as that tube, with its six
  base quantities.** On Revit 2024, a structural framing type that holds
  the captions `bf`, `d`, `tf`, `tw`, `ri` and `ra` as a hollow rectangle
  (outside 200 by 300 mm, a 4 mm wall, corners rounded 8 mm outside and 4 mm
  inside) is drawn as an extrusion over `IfcArbitraryProfileDefWithVoids`, its
  corners as arcs, where it was a solid box. `CrossSectionArea`,
  `OuterSurfaceArea`, `GrossSurfaceArea`, `NetSurfaceArea`, `GrossVolume` and
  `NetVolume` follow from that profile and the beam's length. The BIM4LCA
  concrete office's 8 tube beams are the one model that holds such a type: on
  its building permit file the six quantities equal Revit's export on all 8 at
  the digits Revit writes (48 values, `tools/re/beam_quantities_vs_ifc.py`),
  and each ring of the profile has Revit's 12 points, lines and arcs
  (`tools/re/beam_tubes_in_ifc.py`). Only Revit 2024 reads it, as no other
  release has a model that holds such a type.

- **The export diagnostics count the doors and windows whose type record was
  not read.** Since, a door or window whose type's record a read did
  not reach (a large file over its limits) is written as a door or window
  drawn as its record box, not as its opening alone. Its category comes from
  its own record, but whether it draws geometry was never read. A warning
  now gives their number, since one that is a cased opening in Revit is its
  opening alone in Revit's export.

- **A wall whose saved mesh is a vertical prism less the openings it carries
  gets its `NetSideArea`, `GrossSideArea`, `GrossVolume` and `Height` where its
  base is not attached.** Every horizontal face of such a mesh between
  its lowest and highest point must be the top or the bottom of an opening
  rvt-open cuts in the wall, at least one opening must be cut in it, every
  vertical face beyond the four of a prism must be a jamb of one of those
  openings, and the two largest vertical faces must still agree on the gross
  area; Revit's export writes the four on all 170 such walls of the BIM4LCA
  office's two exports whose base is not attached and on none of the 5 whose
  is. A wall with no opening keeps the four-vertical-face gate, since the two
  such walls of the BIM4LCA housing with more have a `NetVolume` alone.
  Measured on the saved meshes rvt-open reads (Measure 43115751418): 1,771 values
  read equal to Revit's over the 17 files whose Revit export writes base
  quantities, the held-out pairs among them, none different and none that Revit
  omits. The rule also writes 1,880 values where no Revit export can check
  them: 292 on Core Interior, RE1 Architecture and Einhoven, whose exports hold
  no base quantities, and 1,588 on 17 of Autodesk's sample saves of 2024 to
  2027.

- **A wall whose floor covers all of its plan but a stub inside another wall is
  cut whole, as Revit cuts it.** The BIM4LCA office's wall
  3004978 as built, whose roof leaves a 0.0853 ft stub of its end inside the
  wall it abuts, kept its full height: 9.24 ft over Revit's top and 14.94 ft³
  of body over. It is now cut at the roof's underside over its whole plan, as
  Revit's body is. It carries `TopCoverStub` (`inside_another_wall`) and is
  counted in `exported.wall_top_stubs_cut`. The rule rests on that one wall:
  what a floor leaves of a wall must be under 0.05 ft² and wholly inside the
  plans of other walls, and of the 225 pieces of Revit's wall plans outside a
  floor that reads in five buildings the stub is the only one that is,
  while Revit keeps the wall's own height over most others.

- **The read of the wall records no longer builds the values of the fields it
  ignores.** The read that takes each wall's type and whether its top
  is joined to a roof or floor decoded every `SWall` and `ArcWall` graph in
  full to read two fields of it. It reads and checks the same bytes, with the
  same refusals, and builds only the fields it keeps. No export changes. The
  figures are in the pull request.

- **The viewer runs the 64-bit decoder where the browser supports it.** The
  viewer carried only the 32-bit build, which holds at most 4 GiB of memory,
  though the browser package has also shipped a 64-bit build (memory64, up to
  16 GiB). The viewer now loads the 64-bit build where the browser accepts
  memory64 and falls back to the 32-bit one where it does not, or where the
  64-bit one will not start. `?bits=32` or `?bits=64` asks for one build, the
  About line says which is running, and the out-of-memory messages name the
  running build's limit. The Pages site and the viewer tests use the same
  package as the release, and CI runs the whole browser suite on both builds.
  The measurements are in the pull request.
- **A Large Model open keeps the exporter's model for the first drawing when no limit bound.**
  An open under the Large Model limits had never kept the model, so the first
  drawing exported the file again. On the 64-bit build, where those limits
  differ from the defaults, that added 3.5 to 60 s to the first drawing. The
  open now keeps the model whenever no stream was left unread and no limit
  event was recorded during it, because its model is then the one the default
  limits give, and the drawing is the same. A file a limit does bind on keeps
  nothing, and its first drawing exports the file again at the defaults.
  The figures are in the pull request.
- **A limit on the ProjectInformation stream is recorded as a limit event.** An
  inflate cap that stopped the project-information entry left the site and
  building names unset without any note, so nothing showed that the model was
  built under a limit. It is now a limit event, as the other streams' are.

- **More Areas of Revit 2015 to 2024 files are drawn**, from area boundary
  lines joined as their records say, and a line off the plan axes refuses only
  the Areas it touches.
- **Exports of Revit 2015 to 2023 files take 0.54 to 0.78 of the time they
  took before**, byte for byte the same.
- **A level beam whose record box is longer than its location line is drawn
  as that box along the line.**

### Fixed

- **Joists and purlins on a Revit 2026 save take the class Revit 2026's
  export gives them.** A framing element whose stored structural usage is 4
  is written as `IfcBeam` `JOIST`, and one whose usage is 5 as `IfcMember`
  `PURLIN`, on the occurrence and its type, where rvt-open wrote `IfcBeam`
  `BEAM` on every release. A file saved by Revit 2026 can be exported only
  by Revit 2026 or later, and Revit 2026's IFC4 export of `rst_basic`'s 2026
  save writes all 198 of its usage-4 framing as `JOIST` and all 102 of its
  usage-5 framing as `PURLIN` members. A purlin's beam sets become member
  sets, and `Pset_ReinforcementBarPitchOfBeam` is left off it, as Revit
  leaves it off a member. `rac_advanced`'s 2026 save, which no Revit export
  here holds, has usage-4 bar joists that move with them. Other releases
  keep `BEAM`; Revit 2027 saves are not taken until a Revit 2027 export's
  framing is measured.

- **A Revit 2008 to 2023 project whose element frames carry no ElementId of
  their own now exports those elements, on their storeys (measured on one
  Revit 2018 project).** Revit 2018's
  `ALD26 Before` exported none of the 1,394 elements and spaces in Revit's own
  export: most of its frames in `Partitions/0` do not open with a
  declared `u32` ElementId, but sit inside their element's partition record, as
  2024 and later frames do. Those records are `u32` ElementId, `u32`
  size, the tag of `ElementHeader`, a count, the body and a 12-byte trailer that
  echoes the size; the 2024 walk's flag test stops at the first record with
  another flag word, after 115 of this file's 12,626. A placed-instance frame
  with no declared id now takes the id of the declared record around it when
  its own reference list names that id, and so does a Level frame that is a
  `Level` with a name block in its stream, which gives the file its 7 storeys.
  The file now writes 1,136 of Revit's 1,321 elements by ElementId, 1,127 of
  them in Revit's class or IFC4's for its IFC2X3 one (9 curtain walls come out
  as walls), none that Revit's export lacks, 1,073 on Revit's storey. A curtain
  panel frame that opens with a count rather than `ff ff ff ff` is left out,
  since 96 of the 102 on that file are the shells of panels Revit does not
  write. The 185 elements still missing are 178 conduits, conduit fittings and
  gutters, whose categories are not yet recovered, 4 panel walls and 3
  assemblies. Files whose frames all open with their id export as
  before.
- **Revit 2016 to 2023 exports leave out the elements Revit's own export
  leaves out by phase and by design option.** Only 2024 and later applied the
  export phase and the primary design option. A Revit 2018
  project wrote 198 pipes, fittings and other elements that Revit's export does
  not hold, and writes none now; the counts cannot say whether the phase or the
  design options removed them, and the held-out file is not opened to find
  out. The phase is read as reads it. Design options are read as on 2024
  with `u32` ids: on the `rst_basic_sample_project` of each of 2016 to 2023 the
  one `Mass` in a non-primary option is found and counted, as the 2024 and 2025
  copies of the model count it, and leaves the production counts of the
  diagnostics without changing the exported IFC. Revit 2008 to 2015 keep every
  element.

- **Revit 2023's ArcWall pattern no longer writes a curtain wall's panels and
  grid lines as walls.** A match of the pattern is now kept only where its
  native record is a wall (`ArcWall` or `SWall`); on `Revit_IFC5_Einhoven` its
  24 matches were 15 curtain panels, 7 curtain grid lines and 2 records with no
  ElementId.

- **An Area's `Qto_SpaceBaseQuantities.Height` is the height of its body.**
  Revit's export writes it on all 30 Areas of each BIM4LCA office
  file and rvt-open wrote none of them: an Area exported from a Revit 2024 to 2027
  file now says the distance from its Level up to the Level above, the depth its
  body is extruded, and no room or family-instance space changes. A Revit 2015
  to 2023 Area keeps none, the height of its export not being measured.

- **A beam whose record box holds more than the beam is drawn from its saved
  mesh.** A beam drawn along its location line takes its section from its
  record box; where that section is more than five times as wide or as deep
  as the beam's own saved mesh across the line, and the mesh decodes whole,
  the beam is drawn from the mesh instead, as a box is. A box that holds a
  wall-height section around a beam a few hundred millimetres deep drew the
  beam as a wall-sized sheet. Over the 7,640 such beams of 53 public models
  the deepest is 4.99 times its mesh's depth, so none of their exports
  changes.

- **A beam whose copies in several partitions disagree gets its `Length`, `Span`,
  `Slope` and `Roll` from its current partition's location line.** The
  reader dropped a beam whose element data sat in several partitions with
  different lines, so Revit's four values stayed missing on 9 beams of the
  BIM4LCA models: one in each housing file as built and 7 in the timber office at
  permit. They now take the line of the copy in the beam's current partition, the
  rule sketch lines already follow; each beam's record box is already
  that copy's. The beam's body stays its box: no solid along those lines has been
  measured against Revit's. The 36 values are Revit's, with none different; a
  held-out 2021 project's one such beam also gains its `Span` and `Slope`, equal
  (counts only).

- **Framing whose section is not its rectangle is drawn from its saved
  mesh.** A beam drawn along its line as a plain `SectionWidth` by
  `SectionDepth` rectangle whose saved mesh fills less than 90 per cent of
  that rectangle, section for section (a light-gauge or open-web joist, a
  hollow section, a wide-flange or channel section, an angle), is drawn from
  its mesh, as a beam whose record box holds more than the beam is. A beam
  not drawn as a level extrusion (a sloped one) is taken only when every face
  of its mesh is flat, since the curve a plumb cut leaves on a curved face is
  drawn by the release that saved the file. A beam along its line whose saved
  graphics hold no surface says `SavedMeshRefusal` `no_saved_mesh`, as such a
  family drawn as its record box already does. On Autodesk's `rst_basic`
  sample this moves 207 of the 345 beams drawn along their line in each of
  the 2024 to 2027 saves, and 197 of the 2023 save's 320; on Snowdon Towers'
  structural sample 536 of 923; on `rst_advanced` 2024 to 2027 323 of 347;
  41 on the DACH sample, 23 on `rac_advanced` and on the technical school;
  and 6 beams in each BIM4LCA concrete housing file. Held to Revit's own IFC4
  export of the eight of these models that have one, 1,159 of the 1,165 moved
  beams are within 1 per cent of its volume with every vertex within 0.01 ft
  both ways, where their rectangles were within 1 per cent on none. The
  largest saved graph whose refusal changes the attach on the 2023
  `rst_basic` save now holds 47,659 values, where it held 20,292.

- **A family instance written as a space is left out where its family draws
  no model form for its parameters.** Revit's export writes a family
  instance that is not a door or a window only when it has a 3D body. On the
  BIM4LCA terrain office, 92 of the 94 "Parking Space" instances whose
  "Export to IFC As" is `IfcSpace` are bicycle bays whose "Stripe Y/N" is 0,
  so no form of their family is drawn, and Revit's export holds only the two
  car bays; `rvt` wrote 89 of the bicycle bays as `IfcSpace` too. The terrain
  office's `IfcSpace` are now the 9 of Revit's export (9 of 98 before), and
  the six reference models, the other office files, the R2025 and the
  held-out models export byte for byte as before. Only instances written as
  `IfcSpace` are tested, other categories are not, and the export
  diagnostics count what is left out.

- **Braces of stored structural usage 12 are written as `IfcMember`
  `BRACE`.** Revit's IFC4 exports of `rst_advanced`'s 2019 save, by Revit
  2024 and by Revit 2026, write its 22 framing instances whose stored usage
  is 12 as `IfcMember` with `BRACE` on the occurrence and its
  `IfcMemberType`, where rvt-open wrote `IfcBeam`; by Tag they are exactly
  their 22 members. On a 2027 or later save only the type takes `BRACE`, as
  for every member. Of the public samples, only `rst_advanced` 2015 and 2019
  and `rst_basic` 2015 hold usage 12.

- **On Revit 2027, a horizontal bracing's type object is an `IfcMemberType` with
  the `PredefinedType` `BRACE`,** as Revit's export writes it, where it
  was `NOTDEFINED`. The member's occurrence keeps no `PredefinedType`, as Revit
  2027's export leaves it off members.

- **A category's material is read on Revit 2015 to 2023 where its object
  style has no pattern.** That entry holds a null object where
  a patterned one holds its `PatternHelper`, so the material sits 10 bytes
  earlier, and none was read. It is every host category of Autodesk's
  `rac_advanced`, `rme` and `rst` samples of 2015 to 2023. A wall, floor, roof
  or ceiling layer there that takes its category's material now carries that
  material, as `rac_basic`'s layers already did.

- **A ceiling in pieces takes the area of the piece Revit's export names.** Revit's export gives a ceiling sketched in several pieces
  the area of the piece its body exporter creates last, and rvt-open wrote none
  where the sketch rule cannot tell which piece that is. The saved mesh
  stores that piece first: the part of its top face that holds the face's
  first triangle, on all 78 ceilings in pieces of the BIM4LCA office. A ceiling
  in pieces with no `GrossArea` now takes that part's area, on its own
  covering: 16 values on the office, 5 cut ceilings among them, all equal to
  Revit's, and one ceiling of Autodesk's 2024 Snowdon Towers sample, which no
  Revit export in CI checks, with nothing else moving. The rule rests on one
  building (`docs/one-project-rules.md`).

- **A ceiling whose type says "Export Type to IFC As" `IfcSlabType` is written
  as a covering, as Revit's export writes it.** The BIM4LCA timber
  housing's ceiling type `AK-4.EI60` carries `IfcSlabType` with `USERDEFINED`,
  and its one ceiling was written as `IfcSlab` `USERDEFINED` with an
  `IfcSlabType`. Revit's export ignores both values for a ceiling and writes
  `IfcCovering` `CEILING`. The ceiling now ignores them too and is written as
  Revit writes it, with its covering properties and `GrossArea`. Of the 120
  exports measured, held-out ones included, it is the only element that moves,
  so the rule rests on that one ceiling.

- **A ceiling exported as `IfcSlab` no longer carries `Pset_SlabCommon.PitchAngle`
  0.** The level-slab rule is measured on floors, roofs and stair
  landings; on the BIM4LCA timber housing Revit's export writes no `PitchAngle`
  on a compound ceiling it exports as a slab.

- **A column drawn from its saved mesh no longer takes a taller record box's
  height as its `Length`.** On the Revit 2025 to 2027 saves of
  Autodesk's `rme_advanced` and `rme_basic` samples, 131 columns in each file
  have a record box 3.5, 7.3, 10.6 or 7.0 m tall around a mesh 3.2 to 3.5 m
  tall, the same mesh their 2024 saves hold, and the round ones, whose mesh
  quantities are not read, wrote the box's height. A column whose `Length` is
  its box's height now takes its mesh's height where the mesh is shorter. No
  Revit export covers these files: they are held to their 2024 saves.

- **A column drawn as its type's rectangle is drawn from its saved mesh where
  that mesh is a vertical prism of another section.** The BIM4LCA
  housing's chamfered concrete columns and the thin-walled struts of Autodesk's
  `rme` samples were solid rectangles; their bodies and base quantities now come
  from the mesh Revit saved. A column whose mesh section is its rectangle keeps
  the rectangle, Revit's own form for a plain section.

- **`rvt-ifc-compare`'s notes on walls, doors, windows, slabs and openings
  say what rvt-open now does.** They still cited closed issues
  and host slot: walls are 360 of 360 world-exact on Core
  Interior, doors and windows take the wall their reference
  list names, and slabs and windows are storey-bound. The
  open gap the door and opening notes name is, the opening cut on
  releases other than 2024 and 2025. The table in `docs/ifc-compare.md`
  says the same.

- **`rvt-ifc-compare`'s `IFCSPACE` note says how a room's outline is read.**
  It said a room whose stored solid does not close keeps its bounding box.
  Such a room is read again from the solid's faces or edges, then drawn from
  its saved mesh where that is read (Revit 2014 to 2027, by default), and
  only otherwise keeps its box, as `docs/rooms.md` gives.

- **`unsupported_features` lists
  `revit_compound_assemblies_and_walltype_widths` only for a file with a
  host element written without its layers.** It was listed on every file,
  whatever it held, though each wall, floor, roof and ceiling whose type's
  compound structure is read has been written with its layers, materials and
  widths as an `IfcMaterialLayerSetUsage` (Revit's on 88 of 88
  sets on Core Interior and 15 of 15 on RE1 Architecture). It now goes where
  every wall, slab other than a stair landing, roof and ceiling has a layer
  set: on RE1 Architecture, Electrical, Mechanical and Plumbing, and
  Autodesk's `rst_basic` 2024 and 2027, of 21 exports measured. Core
  Interior (41 walls and 12 floors without) and Einhoven (26 walls) keep it.
  The IFC is unchanged.

- **An element whose IFC export parameters differ between the partitions of a
  Revit 2024 or later file takes its current copy's value, as Revit's export
  writes it.** The scan took the highest-numbered partition that held the
  key, but the partition the element's stored revision routes to (else the
  latest that holds the element's data, as every other read of a copied record
  does) holds the edited value: the BIM4LCA permit files change a wall's, a
  wall type's or a space's export value after the first save. A current copy that disagrees with itself, or
  that carries no entry for the key, still leaves the key out.
- **A roof that an "Export to IFC As" value writes as another entity than
  `IfcRoof` keeps its saved mesh, as a roof written as `IfcRoof` does.**
  The exporter marks such a roof `RedirectedRoof` and the saved-mesh pass reads
  the mark, so the 8 roofs above keep the bodies they had as `IfcRoof`. The
  mark is on every roof written this way, so the body of 52 roofs in the eight
  BIM4LCA files changes from a sketch outline to the mesh Revit drew: 48
  `IfcSlab` roofs and the 4 `IfcSolarDevice` roofs of the housing files, 50 of
  the 52 equal to Revit's body in all six measures and 2 in five. The viewer
  and the GLB draw these roofs from their mesh and not in layers, as they draw
  a roof written as `IfcRoof`.

- **A wall, floor, roof or ceiling type whose layer copies disagree takes its
  current copy on Revit 2020 too.** It was dropped there, and
  its elements had no layer set. On the one Revit 2020 file measured with such
  a type, the 5 floors' layer sets are now within 0.001 ft of Revit's, with
  Revit's material on every layer that has a width; a layer with no material
  of its own takes its category's. On 4 of them, Revit's export also
  writes 0-wide membrane layers, which rvt-open leaves out as Revit's Snowdon
  export does. No Autodesk sample of 2015 to 2023 has such a type, so
  the other releases before 2024 still drop it.

- **A curtain panel that is the host panel of another curtain wall's grid is
  left out on Revit 2024, as Revit's export leaves it out.** Snowdon
  Towers Architectural's 23 host panels were written as `IfcPlate` that Revit
  writes nothing for; the export diagnostics count them as
  `element_record_curtain_host_panel`.

- **A curtain panel of Revit 2015 to 2023 takes the material of its category's
  Object Styles where the category holds one, and its type's otherwise.**
  Revit's export gives the 67 plates of a Revit 2018 project the
  material of the Curtain Panels category's two graphics styles, not the panel
  type's `m_renderStyleId`, which is another material on all 67; on every other
  model with plates the category holds none and Revit gives the type's. The panels
  of those releases had no material; they have Revit's on that
  project and, where the category holds none, the type's as on 2024 and later.
  Revit 2024 and later are unchanged: no model of those releases has a Curtain
  Panels category that holds a material, so which Revit's exporter prefers there is
  not measured.

- **A curtain mullion's or panel's material is its type's own, not what a type map
  gives.** On Autodesk's `rac_advanced`, `rme_advanced` and `rme_basic` of
  2024 every mullion and panel was `Wood - Laminated`, glazed panels included. They
  now take `m_renderStyleId`, as `Glass`, `Stone - Granite` or
  `Metal - Aluminium, Black-Anodized`. The 20,989 parts scored against Revit's own
  exports are unchanged, and none of them is one that changes.

- **A wall of a curtain wall type is an `IfcCurtainWall` on Revit 2024 to 2027
  although no mullion or grid names it, unless it is the host panel of another
  curtain wall.** The 2024 reader made a
  wall a curtain wall only where a mullion named it or a grid was found, so a
  single-cell curtain wall with no mullion (walls 573660 and 573664 of
  Autodesk's `rme_basic` and `rme_advanced`) came out as an `IfcWall`, where
  the 2023 reader, which goes by the wall's type, writes an `IfcCurtainWall`
  with its panel. Revit's own exporter (`CurtainSystemExporter`)
  makes a wall a curtain wall by the curtain grid it has, with no test of
  mullions or cells, so the 2024 reader goes by the type too. A curtain-type
  wall that is the host panel of another curtain wall's grid (its record holds
  a `HostPanelInfo`; Snowdon Towers has 23) is written by Revit only as parts
  of its owner, and the 2024 reader's type rule does not make it one. No Revit export in
  the corpora holds a mullion-free curtain wall: that case rests on the
  exporter's source.

- **A door set in a curtain wall is placed on Revit's axes.**
  Revit's export cuts no opening for such a door, so rvt-open binds it to no wall,
  and it kept the default axes. It now takes its stored X axis, reversed where
  its hand and facing flips differ or its curtain wall is flipped, but not
  both. That is Revit's axes on 269 of 269 doors of the BIM4LCA office's four
  files and RE1 Architecture. The doors set in plain walls are unchanged.

- **A curtain wall whose record holds another curve besides its location curve
  gets its `Qto_CurtainWallQuantities.Length`.** rvt-open read a
  curtain wall's location curve only where its native record held that curve
  alone, so 7 of the BIM4LCA office's 220 curtain walls carried no `Length`
  where Revit's export writes one on all 220. It now takes the curve the
  record's `VWallDriver.m_pCrv` names, whatever other curves the record holds,
  and still none where that curve is an arc.

- **A ceiling with no `GrossArea` takes its saved mesh's face area where that
  face is one piece.** Revit's export gives a ceiling that a
  step cuts its own computed area, which no saved parameter holds, so rvt-open
  wrote none. The saved mesh holds the cut body: where its largest upper and
  lower horizontal faces are each one piece of the same area, that area is
  Revit's `GrossArea` on all 370 such ceilings of the BIM4LCA office and
  housing, cut or uncut. The office's 22 cut ceilings of one piece now carry
  it, equal to Revit's on all 22, with nothing else moving; 15 ceilings of
  Autodesk's sample projects gain one that no Revit export checks. A sloped
  ceiling and one whose saved mesh does not decode whole keep none; a ceiling
  in pieces takes the area of the piece the export names, from the first part
  of its saved mesh's first face (the entry on ceilings in pieces).

- **A body a void cuts, or whose faces meet at T-junctions, gets its own
  volume.** A cut split faces on one side of an edge and not the other, so
  the body was drawn on both sides and its NetVolume summed one tetrahedron
  to the origin per triangle: a published Ionic column's abacus wrote
  1.284478 m³ where its mesh holds 0.017736. The cut now splits those edges,
  and a faceted body is measured as written, its closed parts for volume and
  its open parts for area only. On 633 published course families 426
  NetVolumes move (every value before was off its mesh; after, 389 equal
  it); on the 27 public models 2,188 move in 17 models (1,731 closed bodies
  now equal their mesh, 229 open meshes give none). No overall size moves.

- **A cylinder face whose ring of stored edges joins within 0.00001 ft along the surface is drawn, not refused as a disconnected boundary.** A cylinder face's edges that did not meet within 1e-7 in the surface's parameters made the face refuse, and the element fall back to its box. Now a ring where every gap's step along the surface (a helix, so a step across the seam is a whole turn and never qualifies) is under 0.00001 ft joins: each such pair of ends is one point, the next edge's stored end is dropped, and no edge is added. A ring with an edge shorter than that, or whose gap could join at either end, stays refused, as does a face whose surface is not a cylinder; wider gaps stay refused. Plane faces already join up to 0.0005 ft and are unchanged. Measured on the 27 public models with a Revit export, `main` against this change, both scored by the same scorer: 25 exports are identical to the byte but for their timestamps, and the other two (the BIM4LCA housing with concrete terrain, the Snowdon architectural model) gain three bodies that were boxes, two terrain elements (volume 0.9990 and 1.0026 of Revit's) and a flow terminal (1.0027); no body that was drawn changes, and none is lost.

- **Radiance daylight runs finish on large models, and a failed run says why
  in one sentence.** The scene Radiance reads leaves out zero-area
  triangles, triangles with a corner that is not a number, and exact copies
  of an earlier triangle, and counts them in the result and its export: on
  Autodesk's Technical School sample 1,410 zero-area triangles and 1,175,173
  copies of 2,883,321 triangles were left out, and on Core Interior 7,746
  copies of 38,074, up to 12 deep. Copies lying on one another made oconv
  subdivide every voxel they shared to its finest level: Technical School
  ran out of WebAssembly memory ("oconv exited 2") and Core Interior wrote
  an octree over 128 MiB, past what the page could collect, after 224 s.
  oconv now stops at 1/1024 of the scene's size (`-r 1024`; on the demo
  building the daylight factor is bit-identical) for scenes under 500,000
  triangles, and uses its default resolution for larger ones or when the
  coarser build leaves surfaces out or runs out of memory ("set overflow":
  71,511 on Technical School, 91,898 on Snowdon Towers Electrical);
  Radiance's programs may grow to 4 GiB of WebAssembly memory instead of 2
  GiB, and oconv's output is gathered in chunks. Radiance's daylight factor
  now finishes on Core Interior (7,520 sensors) in about 41 to 63 s and on
  Technical School (18,327 sensors) in about 13 minutes with four workers. A
  failure shows the program's fatal line first ("Radiance could not build
  the scene: …"), repeated warnings counted ("1,410 zero-area polygons
  skipped"), the whole log behind Details and in the JSON export; a trap, a
  failed fetch or a bad weather file ends in a message too, never a silent
  stop. Each worker's share of the memory sets how many Radiance workers
  run.

- **Design Option (DESIGN_OPTION_ID) is Revit's value.** It is read from the
  element's `ElementHeader` record, not the Element body's saved
  `m_designOptionId`, which holds -4 on many elements in the main model and
  in options alike. Einhoven's 24 curtain panels and 2 materials now read -1
  as in Revit 2023.1, walls and curtain walls (`SWall`, `ArcWall`) carry it
  too, and Snowdon Towers' elements in an option read that option's
  ElementId. With `--revit-property-sets` an element in an option gets
  Revit's `Identity Data.Design Option` label (the option's ElementId); the
  main model gets none, as in Revit's export.

- **The diagnostics count the elements the IFC writes, and say how many
  pieces the writer folded.** `exported.building_elements` and
  `exported.by_ifc_type` counted the further pieces of an element of
  separate loops that the writer folds into the body of the element that
  owns them (`Placement::Folded`), which the IFC does not write as
  elements: a run (before this change)
  counted 158 `IFCCOVERING` on the BIM4LCA office as built and 122 at
  permit, where the IFC and Revit's export hold 111 and 75, and 13,021 and
  13,067 building elements where the MCP server lists 12,974 and 13,020.
  They now count what `step_writer::placements` says is written, and the
  new `exported.body_pieces_folded`, by STEP entity type, counts what was
  folded: the figure of `building_elements` and `by_ifc_type` from before is
  the new one plus it. A folded piece clones its owner's properties and
  storey, so it also left `building_elements_with_geometry`, `body_sources`,
  `bounding_box_bodies`, `bounding_box_spaces`, the refusal and outline
  counts of `exported`, the decisions of `rvt-ifc --export-decisions` that
  those are totalled against, the `skipped` geometry-gap items
  (`unsupported_geometry_*`) and `decoded.parameter_value_count`, which
  counted the `Pset_` values of the sets cloned onto a piece, none of which
  the writer emits; they cannot be recovered from `body_pieces_folded`.
  Otherwise a piece would count its owner's source, refusals and gaps twice,
  and `body_sources` would no longer add up to `building_elements`.
  `storey_bound_elements` already left it out. The ratios made from these
  counts (`source_coverage.exported_element_fraction` and
  `geometry_element_fraction`) and the element terms of `confidence.score`
  move with them. The IFC is unchanged. The descriptions of the MCP tools
  `open_model`, `get_summary` and `export_gltf`, and the output schemas'
  `folded_into_bodies` and `building_elements`, change, so the contract in
  `docs/mcp-tools.json` does: `export_gltf` reports the IFC's counts, and
  now says in `notes` how many pieces its glb draws beyond them.
  `tools/re/mcp_answers_vs_ifc.py` checks the field against the summary's,
  `parameter_value_count` against the `Pset_` values in the IFC, and, with
  `--require-folded-field` on Measure's head side, that the field is there.
  **Upgrading:** a reader of `exported.building_elements` or `by_ifc_type`
  sees fewer on a file with folded pieces , and `body_sources`, the geometry-gap items and
  `parameter_value_count` change likewise; add `exported.body_pieces_folded`
  to `building_elements` and `by_ifc_type` to get their figures from before.
  Measured in a run (code, `base=main`,
  `nordic`, `r2025` and `holdout` on): `ifc.sha256` is identical
  on all 53 models, and the diagnostics of the 35 models that keep them move
  on the two office files only. As built `building_elements` goes from
  13,021 to 12,974, `building_elements_with_geometry` from 12,787 to
  12,740, `by_ifc_type.IFCCOVERING` from 158 to 111 and
  `decoded.parameter_value_count` from 54,952 to 54,764; at permit from
  13,067 to 13,020, from 12,833 to 12,786, from 122 to 75 and from 55,145
  to 54,957; `body_pieces_folded` is `{"IFCCOVERING": 47}` on both and
  empty on the others, and the `skipped` items do not move on either (no
  piece was in a gap). `parameter_value_count` falls by 188 on each file,
  4 for each of the 47 pieces. On the head side every consistency check of
  the MCP scorer reads 0 differ on all 53 models, with
  `--require-folded-field` on and the new check that
  `parameter_value_count` equals the `Pset_` values in the IFC passing on
  every model; on the base side that check differs on the two office files
  only (the IFC holds 54,764 and 54,957 values, main's diagnostics count
  54,952 and 55,145), so that equality had not been checked before. Not
  measured: the held-out models' diagnostics (their results keep counts
  only), Autodesk's samples, and the `export_gltf` note on a model with
  folded pieces.

- **A door's or window's type takes no guessed flip in its GlobalId.**
  Revit hashes a door's type GlobalId with the door's flip, and
  A later reading measures that a door with no host is not flipped. rvt-open also took a
  hosted door whose host frame or facing was not read as not flipped. Such a
  door's type now gets the GlobalId the writer derives, as any type rvt-open
  cannot match does.

- **A plan view's cut edges are drawn in the same order every time.** The edges
  of a body cut by a plan view's range were collected in a hash map and walked
  in its order, which differs from run to run (and between the 32-bit and
  64-bit browser builds, and between the drawing made from the open's kept
  model and the one made from a fresh export), so the same sheet drew its wall
  lines in a different order, and with some of them pointing the other way,
  each time. They are now walked in key order, so the same file draws the same
  SVG, byte for byte, on every run and every build.

- **A sheet's lines are their lineweights on paper in every viewport.** The
  views on a sheet were drawn through one shared copy of model space whose
  line width was set for a single scale, and in the viewer a line inside a
  1:100 viewport came out a hundred times too wide, so a floor plan showed
  as a solid grey shape and sections as thick bars. Model space is now
  drawn into each viewport with its own widths: every line on a sheet, in
  the SVG, the viewer and the DWG pane, is its own or its layer's lineweight
  (0.25 mm where none is set) on paper at any viewport scale, and the PDF
  writes the same widths instead of one hairline.

- **Dimensions read from DWG and DXF files measure what they show.** A linear,
  aligned or radial dimension's measurement now comes from its definition
  points: the authoring tool's DWG export stores the measurement times its
  dimension style's linear factor (914400 for a 3000 mm grid spacing, under a
  factor of 304.8), which `rvt-dwg` used to report as it was. Over the same 35
  plan views scored with `tools/dwg-oracle/score.sh`, 412 of the exports' 432
  dimensions are now matched (none were), dimension F1 mean 0 to 0.44.

- **Curtain walls in Revit 2023 and earlier files export as Revit's do.** A
  curtain wall is an `IfcCurtainWall` with no box of its own, aggregating
  its panels and mullions; one without mullions is known by the grid lines
  that name it. A loadable curtain panel's own ArcWall record is no longer
  written as a wall: on Einhoven (2023) the export goes from 26 `IfcWall` (a
  box over every panel) and 9 `IfcPlate` to Revit's 1 `IfcWall`, 1
  `IfcCurtainWall` and 24 `IfcPlate`, each panel its family's open frame.

- **The elements CSV lists each element on the storey the IFC writes it on,
  and only the elements it writes.** `rvt-schedule`, Python's
  `schedule_csv()` and the viewer's "Download element schedule (CSV)" took a
  row's `level` from the element's own storey and listed the further pieces
  of an element of separate loops, which the export writes as items of the
  owner's body and not as elements. They now read the writer's own decision,
  `rvt::ifc::step_writer::placements` and `storey_of`, as the MCP server and
  the rooms schedule do: a part of a stair (a run, landing or
  stringer) or of a curtain wall is on the storey of its whole, an element in
  a room on the storey of the room, an opening on the storey of its host, and
  a folded piece has no row. The `level` and `level_elevation_*` cells are
  empty where the export puts the element in the building only, or where no
  storey is reached through its room, whole or host. An element with folded
  pieces is written with a body of several items, which one width, depth and
  height cannot state, so its size cells are empty: a ceiling of separate
  loops is now one row with empty size cells, where it used to have a row
  for each loop (47 fewer rows on each office file). Rows are still in
  level-elevation order, so a row whose level moves moves in the file. The
  columns do not change. The user guide says what the level column is.
  Measured with a probe in
  a run (code, `base=none`,
  `scorers=none`), where all 8 models pass the probe's six checks (header,
  cells, count, level-elevation order, every row's ElementId, IFC type and
  level against the placements, and the empty size cells of an element with
  folded pieces) and the model `rvt-ifc` writes has the same written elements
  and storeys as the schedule's model: on the BIM4LCA office as built the
  schedule goes from 13,021 rows to 12,974 and at building permit from 13,067
  to 13,020, the 47 rows left out in each being `IfcCovering` pieces the
  export folds into another element's body, and 599 rows of each change level
  (542 `IfcMember`, 35 `IfcStairFlight` and 22 `IfcSlab`, all parts of a
  whole): 542 from one storey to another and 57 from none to a storey. The 47
  pieces belong to 19 ceilings as built and 20 at permit, none without an
  ElementId, and the width, depth and height of the row of each of them are
  empty. On the Revit 2025 stair models r2025-13, r2025-14 and r2025-15 the
  27 rows stay 27 and 3 take a level (2 `IfcMember`, 1 `IfcStairFlight`), and
  on r2025-16 and r2025-17 the 25 rows stay 25 and 1 `IfcStairFlight` takes
  one; no row moves from a storey to none on any of them, and none of them
  has an element with folded pieces. 2024 Core Interior keeps its 970 rows,
  none moves and none has folded pieces. The office's 12,974 and 13,020 rows
  are the element rows the MCP server's consistency check counted on those
  files in a run. The IFC text `rvt-ifc` writes is the same on 34
  of 34 models, in a run (`scorers=none`, nordic and r2025 on). No row moved for an element in a
  space or an opening on these models, so those two paths are not exercised
  by this measurement. The held-out models and Autodesk's samples were not
  run, and `rvt-ifc --saved-meshes`, `--family-extrusions` and the viewer's
  saved-mesh path were not measured for folding. The
  diagnostics' count of folded pieces followed.

- **A 28-byte `Global/ElemTable` is recognised by its first id, the one
  `declared_ids` reads as the ElementId.** The layout check tested the
  second id, which on 8 client files saved by Revit 2024 to 2026 with a 2022
  or 2023 schema holds an older, lower number on 1% to 37% of records, so
  their tables were read as 12-byte records with a "fits neither its 28- nor
  its 40-byte layout" warning. On the reporter's build of this change the
  warning is gone on all 8; whether their records' ElementIds are Revit's is
  not yet measured.

- **The export's peak memory is back to what it was before the walls that
  embed a curtain wall were drawn from their saved meshes.**
  reads the graphics of those walls in the saved-graphics pass, and
  the pass kept every owner's decoded graph until it returned, so the 42 hosts
  of the BIM4LCA office as built (41 at permit; about 1.6 MiB each, drawn from
  their mesh or not) stayed under every later batch of door and window
  symbols: 66 MiB of live heap, and 76 MiB of resident memory at the pass's
  peak (917 to 993 MiB as built, 979 to 1,057 MiB at building permit). The
  pass now frees an owner's graph with its batch, unless another owner names
  it (a shared symbol that names one already freed has it read again), and
  meshes the owners that name no symbol of their own in a batch of their own
  before it reads any symbol. The batches of symbols are the ones they were,
  except that where an owner names only other owners the later ones can differ
  in size; the elements are the ones they were. `rvt-ifc`'s peak on the office
  is 914 MiB as built and 971 MiB at permit (the parent: 916 and 979
  MiB), and Snowdon Towers architectural's 1,062 MiB, against 1,108 MiB on
  `main` before this change. A file with no such wall is not changed: Core
  Interior, the RE1 models and
  Einhoven are at 1.00 of the parent's peak. The time does not move: 0.98 to
  1.02 of `main`'s across the 68 files timed. The IFC does not move: the 111
  files an unfiltered Measure exports (34 models, 19 held-out and spent
  models, 58 Autodesk samples) are byte-identical to `main`'s.
  a probe profiles the heap at the
  export's peak by call site.

- **A solid the export writes from a plan is never its plan's bounding box, nor
  loses its holes.** A sloped slab, a roof drawn along its planes and a
  wall's base cut along a footing's top were meshed with the viewer's drawing
  rule: a plan that did not triangulate became its bounding rectangle, and a
  hole that could not be joined was filled. Such an element now keeps the body
  its export falls back to, as it does for any other plan it cannot draw. The
  viewer and the plan SVG still draw the rectangle. No measured model
  holds such a plan: 61 of 61 exports are unchanged.

- **Peak memory back down after the faster exports.** The faster exports
  raised the peak on some models (see "Faster exports, same output").
  Schema objects are now read at most a mebibyte of payload at a time
  besides at most 4,096 objects, and the quantities pass groups mesh edges
  in sorted lists instead of maps. Outputs are byte-identical. Two runs of
  the Memory workflow, before to after, MiB (`rvt-ifc`; `rvt-gltf`): BIM4LCA
  concrete housing 3,590 to 1,630 and 1,631; 3,582 and 3,583 to 1,594 and
  1,621. BIM4LCA timber housing 3,522 to 1,632 and 1,643; 3,515 and 3,516
  to 1,602 and 1,568. BIM4LCA concrete office 2,503 and 2,502 to 1,960 and
  1,985; 2,502 and 2,500 to 1,583 and 1,599. `rac_basic` 2024 1,459 and
  1,426 to 1,227 and 1,256; 1,244 and 1,159 to 1,166 and 1,159. `rst_basic`
  2024 382 to 331 and 340; 388 and 435 to 329 and 328. Snowdon 2024 2,543
  and 2,527 to 2,530 and 2,486; 2,114 and 2,190 to 2,097 and 2,063. Times
  are equal or a little lower. Before the faster exports the housing
  models peaked at about 2,400 to 2,500 MiB and `rac_basic` 2024 at about
  1,210 MiB.

- **Exports hold the EXPRESS rules of the IFC4 schema that
  IfcOpenShell's default validation leaves out; Revit's way of breaking one
  is behind `--revit-set-placement`.** Measure's `rules:` check
   found three kinds of rule finding in what `rvt-ifc` wrote on main,
  in a run:
  `IfcShapeRepresentation.CorrectItemsForType` (an
  `IfcFixedReferenceSweptAreaSolid`, the body of a sloped beam, under
  `SweptSolid`, which IFC4 reserves for extruded and revolved solids: 14
  findings on `rst_basic` 2024, 2 on `rac_advanced` 2024, 10 on Snowdon
  structural 2024), `CorrectPredefinedType` (an `IfcAirTerminalType`,
  `IfcElectricApplianceType` or `IfcSpaceType` with `PredefinedType`
  `USERDEFINED` and no `ElementType`, 1 each on the BIM4LCA office as built
  and at permit) and `IfcRelAssociatesMaterial.AllowedElements` (a material
  associated with an `IfcSpace`, which that rule does not take: 1 on each
  office file and each terrain file). A sweep along a directrix is now
  written under `AdvancedSweptSolid`. A body of several solids takes the one
  type IFC4 accepts for all its items (`AdvancedSweptSolid`, `SolidModel` or
  `SurfaceOrSolidModel`), where it used to take `CSG` for any mix, which
  holds boolean results alone. A mix with a boolean result is written as the
  union of its items under `CSG`, a triangulated item of it as the faceted
  brep of the same triangles: IFC4 takes a tessellated boolean operand only
  where it is closed (`IfcBooleanResult.FirstOperandClosed` and
  `SecondOperandClosed`), and the face set records `Closed` as `$`. On
  hand-written STEP files, IfcOpenShell 0.9.0.post1 finds that rule on the
  union with the face set as either operand and none on the same union with
  the face set marked closed or written as the faceted brep, and finds
  `CorrectItemsForType` on extruded and tessellated items under `CSG` and
  none under `SurfaceOrSolidModel`. No current producer builds such a mix, so
  no current output changes. A type object whose `PredefinedType` is
  `USERDEFINED` now carries its own name as `ElementType` (an empty label
  where the type has no name), and keeps the `PredefinedType` and the GlobalId
  Revit's export has. An occurrence with `PredefinedType` `USERDEFINED` and no
  `ObjectType` read is written without a `PredefinedType`, which would break
  the same rule, and no measured model has one. An `IfcSpace` is associated
  with no material, and `rvt-ifc --revit-set-placement` (the MCP server's
  `revit_set_placement`) keeps the one Revit's export associates with each.
  Revit's own export of the office breaks the second and third rules the
  same way (measured on the as-built file with the same check: `USERDEFINED`
  types with `ElementType` `$`, and a material on `IfcSpace`), so what to
  write was the maintainer's call, decided on 2026-11-05: valid IFC4 by default,
  Revit's behind the flag. The output of `--revit-set-placement` therefore
  breaks `IfcRelAssociatesMaterial.AllowedElements` on the 42 `Turning Free
  Space` instances of each office file and the 2 of each terrain file, as
  Revit's export does; the `ElementType` is set either way, which Revit's
  export leaves empty. The flag is the writer's entry points
  `write_step_with_space_materials` and `write_step_to_with_space_materials`,
  which `rvt-ifc` and the MCP server pick by the option; library, Python and
  wasm callers of `write_step` get the default. Everything that lists an
  element's material follows the default export, as the schedules follow its
  storeys: the elements CSV (`rvt-schedule`, Python's
  `schedule_csv()` and the viewer's download) and the viewer's info panel,
  schedule and material highlight list none for an `IfcSpace`, and the
  material's element count leaves spaces out. No schedule has the flag, so
  none lists a space's material. The glTF colours are left alone: a colour on
  a space's mesh is a drawing choice, not an association. Revit's export of a
  beam is an `IfcExtrudedAreaSolid` under `SweptSolid`; the sloped beam's body
  is still a fixed-reference sweep. CI's IfcOpenShell job now runs the same
  rules check, on the default output, on every export it writes (the tier-1
  projects, the synthetic pair, Einhoven, Core Interior with and without
  saved meshes and as the two witness steps write it, and the four RE1
  projects), after the witness steps so that a finding never drops the
  observations a replay fix needs, and fails on any finding. Its check no
  longer ends at the first message holding a `%` (an `IfcSpaceType` named `50
  % Space` made IfcOpenShell's logger raise and hid that finding and the
  ones after it), and Measure keeps the count of rule findings, with the
  entity and rule that name each, for the held-out models, whose `schema.txt`
  it deletes, saying `not read` where the rules check left no count. Measured in a run (code, default output, `base=main`, `nordic`,
  `r2025`, `holdout` and `samples` on, no `ifc_flags`; the base side
  reproduces the findings above): the `rules:` section reads `findings 0` on
  the 90 models whose export it checks (Core Interior, Einhoven, the four RE1
  projects, the four office files, 24 Revit 2025 models, one spent pair's
  model and 55 of Autodesk's 58 sample projects) and the 18 held-out models
  report `schema rules: findings 0` as counts. The other 3 samples (the 2024
  `rme_advanced`, `rme_basic` and Snowdon architectural) are over the 30 MB
  the schema step reads, so their rules are not measured, as before. A run
  with the same flags: 104
  of 111 exports are byte-identical and 7 move, the 4 office files and the
  2024 `rac_advanced`, `rst_basic` and Snowdon structural, the 7 that had a
  finding, with 0 rule findings on every model checked, the held-out counts
  at 0 on all 18 and the MCP server's answers equal on 1,258 lines. No other
  output of any model differs between the two sides apart from `schema.txt`, which covers the type-object, GlobalId, tagged-space
  and property-set scorers. `element_materials_vs_ifc` pairs no `IfcSpace`,
  so it reads the same on both sides: the spaces' materials leaving the
  default output shows only as the finding going. With `--revit-set-placement` the rules
  check reads `findings 1` on each, `AllowedElements` for the 42 spaces, where
  `main` reads `findings 4`, and the property set and material outputs are the
  same at `main` and at the head. CI's gate printed `findings 0` on 13 files
  in 48 s on the pull request's CI run (read by the main
  session). The three fixed kinds occur on none of Core Interior, Einhoven
  and the four RE1 projects, which read 0 on `main` in a run, so
  the gate would have passed those on `main`; the tier-1 and synthetic
  exports were not checked on `main`. That the gate fails on each kind was
  shown on Revit's terrain export (52 findings) and on a hand-written file
  with all three kinds (exit 1). Not yet measured on the head that carries the union,
  consumer, `USERDEFINED` occurrence and gate-position changes: the
  exports' bytes against a run's head side, the elements CSV, and
  the 2026 and 2027 sample exports that will give their findings.

- **A roof by extrusion is drawn less the holes its skylights cut.** A door
  or window hosted in a roof by extrusion whose symbol cuts a rectangle in
  it now cuts that hole square through the roof's body, as Revit draws and
  exports it. The curved metal roof 243274 of `rac_basic_sample_project`,
  with two skylights, was 1250.97 ft³ (35.42 m³) on 2024 to 2027 against
  1235.10 ft³ (34.97 m³) in Revit's export; it is now Revit's volume to
  0.001 ft³, and the mesh the file saves for it lies on the body to 5e-6 ft.
  A roof with a hosted cut that is not a rectangle along its axis, or not
  square to it, keeps its saved mesh. Other roofs are unchanged.
- **A U-shaped roof sloped by arrows is drawn as gables running into one
  another.** Where `20_T_U_Roof`'s U (roof 5941, Revit 2025) slopes its
  long outer walls along the arms only, each pair of facing sloped edges is
  now a gable between them, running along its ridge until the ridge passes
  under another gable, and the highest gable's top and underside win where
  they overlap. The roof was its outline over its record box, 37,357 ft³
  (1,057.8 m³); it is now Revit's body, 1,845.6 ft³ (52.26 m³), every vertex
  on Revit's surface to 4e-6 ft.

- **No false warning for a family's type table.** A family
  type table's Fire Rating and Manufacturer entries in a `Family` element's
  block are the rows of the family's own type table, not a type's value,
  and rows that differ are not a disagreement. They are now left out, and the export
  no longer warns that a type text parameter is left out on Core Interior,
  Snowdon Towers Architectural (2024 and 2025) or Golden Nugget Architektur,
  where every such warning was a `Family`. No IFC changes on the 32 projects
  measured.

- **A wall that stops flat at an omitted target takes its side area from its
  longer side.** Revit's export writes a wall's `GrossSideArea` as the area of
  the largest vertical face of its solid, and `GrossVolume` as the type's width
  times it. rvt-open wrote the body's volume over its thickness, which is the
  same where the layers' ends step alike at both ends, but not where one end
  stops flat at the partner's near face and the other steps: there the two
  sides differ in length. Such a wall now takes its longer side's area times
  its height, and the end is recorded as `JoinStartFlatStop` or
  `JoinEndFlatStop`. On the BIM4LCA concrete housing, walls 1566546 and 1566548
  match Revit's `GrossSideArea` and `GrossVolume` again at permit and as built.

- **A floor or ceiling whose outline is not what Revit drew is drawn from its
  saved mesh.** A floor drawn as the extrusion of its sketch outline ignored
  what cut it or what it was extended to: on Snowdon Towers (Revit 2024) two
  lawns and a slab were 21%, 16% and 7% over Revit's Area and a deck slab 11%
  under it. Where the mesh Revit saved for a floor or ceiling decodes whole and
  its top covers more than the outline, or less than the outline less every
  opening cut in it, by more than 2%, the mesh is drawn, and
  `ReplacedOutlineArea` keeps the outline's area.

- **An opening a floor's sketch makes carries the `Qto_OpeningElementBaseQuantities.Area` Revit's export gives it where its outline is not a rectangle, that outline's area.**
  The notched openings of the BIM4LCA office files gain Revit's `Area` within
  1e-6 m2 and the rectangular ones gain none, on which Revit's export writes
  none either. An outline with a corner that is not a right angle gains none:
  an arc of the sketch reaches it as chords, whose polygon is short of the
  area Revit takes from the curves. Nothing else of an opening changes, and an
  export made with `--no-base-quantities` gains none.

- **Foundation family instances are `IfcSlab` `BASESLAB`, and wall
  foundations `IfcFooting` `STRIP_FOOTING`.** Every element of the
  Structural Foundations category that was not a floor was written as an
  `IfcFooting` with no `PredefinedType`. Revit 2024's IFC4 exports of
  Autodesk's `rst_basic`, `rst_advanced`, `rac_basic`, DACH and Snowdon
  Towers Structural samples write every pile, round foundation and pile cap
  as `IfcSlab` `BASESLAB` and every wall foundation as `IfcFooting`
  `STRIP_FOOTING`, and saves of 2024 to 2027, whose records name their
  class, are now written the same way: paired by `Tag`, all 458 foundations
  of those five exports (427 family instances, 13 wall foundations and 18
  floors) have Revit's class and `PredefinedType`, where 31 did before.
  Bodies, placements and storeys are unchanged; a slab takes an
  `IfcSlabType` and `Pset_SlabCommon`, and on a 2027 save its `BASESLAB` is
  on its type only, as for other slabs. Saves of 2015 to 2023 are as before.
  A shaft does not cut a foundation family instance written as a slab, as
  in Revit, where a shaft cuts floors, roofs and ceilings; and an "Export
  to IFC As" value of `IfcFooting` on one is reported as not applied.

- **Graphics style names only from the file and public sources.** A
  built-in subcategory's graphics style is named from the catalog's
  public sources or not at all; the table of subcategory names taken from
  the tiny model's own API dump is gone. On `1-hip-roof` (Revit 2024)
  names now match on 4,246 elements (5,210 before) and 1,303 are not
  decoded (339 before). Each id in `builtin_parameters::ALIASES` now cites
  the public Revit API reference page that gives it.

- **A furniture element's `PredefinedType` is Revit's.** rvt-open
  wrote none on 104 of the 107 furniture of each concrete BIM4LCA housing file
  and 103 of the 106 of each timber one, where Revit's export writes `NOTDEFINED`
  on 89 or 90, `CHAIR` on 9 and `BED` on 6 or 4. An element now takes its own or
  its type's "IFC Predefined Type" where that is an `IfcFurnitureTypeEnum`
  enumerator and, on Revit 2024, 2025 and 2026 files, `NOTDEFINED` where it
  has none: the held-out pairs of those releases write it on every furniture, and
  the two Revit 2027 pairs write no `PredefinedType` at all, so a 2027 file keeps
  none, and a 2022 file keeps none too, since its export parameters are not read.
  A value that is no enumerator stays unset, since Revit's IFC exporter's releases differ on
  it.

- **glTF draws an element made only of transparent materials see-through.** An element drawn in its category's colour, as one body, whose materials were all read as transparent now takes their alpha, the least transparent one's, in a material named `Category <class> transparent` whose `alphaSource` is `"file"`. One that also holds an opaque material, or a material whose transparency was not read, keeps its category's alpha: drawn at its glass's, a door with a glass panel would look all glass, and which part of a saved mesh is the glass is not read. Windows and curtain panels keep their translucent category colour.

- **A gutter is an `IfcFlowSegment` typed by an `IfcPipeSegmentType`
  `GUTTER`, as Revit's IFC4 export writes it, unless its own "Export to IFC
  As" names `IfcPipeSegment`.** The BIM4LCA housing's 3 gutters, in each
  of its six files, were written as an `IfcPipeSegment` and two `IfcCovering`
  (their own value says `IfcCovering` `ROOFING`, which Revit's export does not
  act on for a gutter) where Revit writes three `IfcFlowSegment`s. The office's
  24 gutters carry an `IfcPipeSegment` value and stay `IfcPipeSegment`. A
  gutter written as an `IfcFlowSegment` has no `PredefinedType`, quantity set
  or invert, as Revit's has none.

- **A door or window whose symbol cuts no loop takes its `OverallWidth`
  from the lines of no category in that symbol's saved graphics, and the
  BIM4LCA office's two wall hatches now have Revit's.**
  Doors 1756089 and 1765267 are `TRAPDOOR` hatches (family `LU-3.VSS`, types
  `_90°` and `_180°`), not doors with a sidelight. Their record box was
  0.1137 ft wider than Revit's 5.8629 ft, and neither their cut loop (none),
  cut solid, stored lengths nor visible surfaces give it: the 90° type hides
  the 180° leaf its width includes. A symbol's saved graphics hold the edges
  of the boxes that bound its forms as lines of category -1, hidden forms
  among them, and their extent along X is Revit's width on all 268 of the
  office's doors Revit sizes and all 269 windows as built (268 and 265 at
  building permit), where the record box missed 2 doors and the surfaces 2.
  The rule fires only where the record box sized the door or window before,
  and a symbol with no such line, a degenerate extent, an instance or
  component reference in its graphics, two readings that disagree, or edges
  reaching past the record box, keeps the width it had. Against `main`
   the office's `IfcDoor` widths equal Revit's on 268
  of 269, from 266, and three widths
  move on the as-built file (1756089, 1765267 and, by 7 micrometres, 1722215);
  the only other model with such a door, RE1 Architecture's curtain-wall
  door 445975, keeps its width, and 31 of 34 measured models and all 18
  held-out models write the same IFC. One building's families: what the
  boxes are, and why their extent is Revit's width, is inferred from Revit's
  widths, not documented.

- **A history whose entries are closed by another byte than `0x28` is read.**
  `EpisodeHistory::parse` read none of the elements of a Revit 2018 model whose
  history closes four of its 1,127 entries with `0x1e`: it reads them now, so
  those elements take the GlobalIds Revit derives from their episodes.

- **A face-hosted cut's opening keeps its place among its host's openings
  when an earlier one is not written.** Revit's export names each
  opening a door or window cuts in a host after the host and its place among
  that host's cutting instances, the highest ElementId first. rvt-open counted
  only the openings it wrote, so a cut declined before one (no transform read,
  not an upright prism, a host drawn otherwise) shifted the name and GlobalId
  of every opening after it. Each cut now takes its number before any is
  declined.

- **IFC4 files name an IFC4 view definition.** The header said
  `ViewDefinition [CoordinationView]`, IFC2X3's view, on every IFC4 file. It
  now says `ViewDefinition [DesignTransferView_V1.0]`, the label Revit's own
  IFC4 Design Transfer View export writes. Reference View would be wrong:
  buildingSMART's Reference View 1.2 has no Boolean operations, and rvt-open
  writes `IfcBooleanResult` bodies. Only the header line changes; no entity
  moves.

- **An element whose record sits behind a long chain of compacted
  increments is read.** Each compaction of a much-edited project leaves an
  empty increment that redirects to a later one, and the walk that finds an
  element's current record gave up after 129 redirects. A project with a
  longer chain then lost its saved graphics, opening cuts, saved materials,
  property sets and plan maps in one go, so its floors were drawn as their
  record boxes, with no openings. The walk now ends
  where the table does: every step moves to a later row, and a row past the
  table is refused. On a held-out multi-storey model whose chain is 203
  redirects long, 3,222 of 3,227 box bodies are now drawn from their saved
  graphics, and a floor slab that covered a multi-storey void as a box now
  has Revit's IFC export's top area to the square metre. None of the 445
  distinct public sample files routes through more than 75 redirects, and
  every one of their IFC exports is unchanged apart from its timestamp.

- **A stair landing of a Revit 2025 to 2027 save gets its type object.**
  On Revit 2024 a landing's type name and family were read from byte offsets
  measured on that release; on 2025 to 2027 the native reader named a stair, its
  flights and its stringers and left the landings out, so a landing was written
  with no `IfcSlabType` where Revit types it `LANDING`. A landing of a type that
  is not monolithic now takes its type's name and the family `Non-Monolithic
  Landing`, as on 2024, and its Name `<stair> Landing N`. On the Autodesk
  samples the five landings of `rac_advanced` carry the same type as their 2024
  save's, and no other export moves. A monolithic landing type's family is not
  measured and stays out, and no Revit export of a 2025 to 2027 model with a
  landing is in Measure to score the Name.

- **`--large-model` now raises the budget of the reads of native records,
  and a door or window is written as its opening alone only where its type's
  record was read.** Each native read took a fixed 256 MiB budget for one
  reassembled group, which `--large-model` did not raise. On a user's 438 MB
  Revit 2024 project a group over it stopped the read of the door types and
  of the saved graphics, even with `--large-model`. That project's 73 doors
  then fell back to the type-parameter scan, which misses
  maps, and were written as their openings alone. The default
  budget now follows the file's inflate limit, so `--large-model` raises it,
  and is never more than the partition's own inflated bytes. On Revit 2024
  to 2027, a door or window is written as its opening alone only where its
  type's native record was read with an empty geometry map; a type the read
  did not reach is not taken to draw nothing. Earlier releases keep their
  rule.

- **With `--saved-meshes`, a light fixture's light source is left out of
  its body, instead of keeping the fixture's box.** The light source is saved as a
  filter of its own: a `GImposter` (a rendering asset with no surface)
  with the shape and lines that draw the light, none of it in Revit's
  export. On the BIM4LCA office 43 more bodies are drawn from their saved
  meshes, all exact to 0.001 ft against Revit's export, as are RE1
  Electrical's 2. Snowdon Towers' electrical sample draws 1,324 of its
  1,465 bodies from saved meshes instead of 907; it has no Revit export,
  so those are counted, not scored.

- **A material's colour reaches IFC viewers.** rvt-open wrote each coloured
  material's surface style as an `IfcStyledItem` with no `Item`, which IFC4
  allows only inside an `IfcStyledRepresentation` of an
  `IfcMaterialDefinitionRepresentation`; none was written, so no viewer could
  find the colour, and elements showed in its default grey. Each coloured
  material now has that representation, naming the material, so a viewer
  colours every element associated with it. The glTF export already carried
  the colours.

- **The MCP server's levels and element lists are the ones the IFC export
  writes.** The scorer found that a part of a stair or a
  curtain wall had a level of its own in the server's rows, or none, where
  the IFC puts it on its whole's storey, so the levels' element counts
  differed from the export's (5 Revit 2025 models, 4 held-out, and
  the BIM4LCA office, 599 rows of each of its two files, 542 of them
  curtain-wall members at "Roof" where the IFC says Level_05), and that the
  office's lists held 47 `IfcCovering` rows the export does not write, the
  further pieces of an element of separate loops that it writes as items of
  the owner's body. Both are the writer's own decisions, now
  `rvt::ifc::step_writer::placements` (folded, a door's or window's opening,
  in a space, part of an aggregate, on a storey, in the building) and
  `storey_of`, which the writer places every element with and the server
  reads: an element's `level` and the levels' `element_count` are the storey
  the export contains it in, through its space, its whole or its host, and a
  folded piece is neither a row nor in `total` or `by_ifc_type`. The
  summary's `elements.folded_into_bodies` counts the folded pieces by IFC
  entity (the diagnostics' `exported` counts held them until). The tool
  output schemas change (`folded_into_bodies`), and so does the contract in
  `docs/mcp-tools.json`. The diagnostics' `storey_bound_elements`, the rooms
  schedule (`room_rows`) and `every_storey_holds_an_element` read
  `placements` too, so a part counts as bound to its whole's storey in all
  of them, and `folded_into_bodies` is always in the summary, empty where
  none is folded. Measured with the scorer and `base=none`, on code
  (this change merged with main):
  a run passes 32 of 32 models, the 6 reference models, the 24
  Revit 2025 models and the BIM4LCA office as built and at permit. On main's
  server before, the office failed the counts, element membership, element
  storeys and levels checks (47 coverings, and 599 of 12,974 and of 13,020
  rows, 542 of them curtain-wall members and the rest stair flights and
  landings, 8 and 7 of 10 levels) and the 5 Revit 2025 stair models failed
  element storeys and levels. The IFC
  text `rvt-ifc` writes is the same on 34 of 34 models, the reference
  models, the four office files and the 24 Revit 2025 models, in a run (`scorers=none`). In the
  diagnostics of that run only `exported.storey_bound_elements` moves, on 7
  of the 34 models: the office as built from 12,961 to 12,971 and at permit
  from 13,008 to 13,018, the Revit 2025 stair models 13 to 15 from 24 to 27
  and 16 and 17 from 24 to 25, the elements bound to a storey through their
  whole. The held-out models and Autodesk's samples were not run.

- **The Memory workflow's peak column is the run's peak again.**
  Printing the per-stage memory resets the kernel's peak at every stage, so
  the time measurement it also reads saw only the last stage's peak, which is
  the memory still held at the end; the column now takes the larger of that
  and the largest stage peak. On the BIM4LCA concrete housing model the
  column read 1,215 and 1,852 MiB for a run whose peak is 3,590 MiB both times.
- **The Memory workflow fails only on a difference nobody meant.** A head
  variant that only changes how the build runs must still write exactly what
  the head build writes; the head build itself may differ from the base on a
  pull request or with `outputs_may_change`, where the difference is reported
  instead of failing every model.

- **A curtain mullion that keeps a partner end gets its `NetSurfaceArea` from its saved mesh.**
  rvt-open reads a partner end that an oblique mullion or a mullion across inside
  lies at as one Revit's solid keeps, but the pass that draws a mullion's
  `NetSurfaceArea` from its saved mesh refused every mullion with a kept count
  of 2 and a partner end, as it could not tell such a partner from a
  continuation on another curtain wall that the wall's boxes had missed. The
  boxes now say which of a mullion's ends is kept with a partner, the mesh's two
  ends are told by the side of the mullion's axis each lies on, and only a
  partner at another end refuses it. 34 mullions of the BIM4LCA concrete office
  (as built and at permit) and 33 of the timber office gain a `NetSurfaceArea`
  equal to Revit's, none different, and 4 of Snowdon Towers Architectural gain
  one (its Revit export has none). The other 36 and 36 of the 70 and 69
  mullions that keep a partner end lie beside a mullion the reader leaves
  unread, which the report had taken for the mesh path's
  refusals.

- **A stair landing of a monolithic type gets its family on Revit 2025 to
  2027, as on Revit 2024.** A landing's family was named only where its landing
  type is not monolithic, so a monolithic landing read from a 2025 to 2027
  save had no family, and with no family no `ObjectType` and no `IfcSlabType`.
  Its landing type's `m_hasMonolithicSupport` now names the family `Monolithic
  Landing`. The family words of a stair's parts are the ones an English Revit
  writes: the file does not hold them, and a Revit in another language writes
  its own, so on such a model the type object is there and its family word
  differs from that export's.

- **A continuation bent off a curtain mullion's axis no longer hides its end face.** The
  8 `Qto_MemberBaseQuantities.NetSurfaceArea` values one end face short on each BIM4LCA office file (
  rule on the mullions newly meshes, which landed together unmeasured) all have a partner bent off the
  axis by 1.8 to 2.2 degrees, which counted as hiding the end, and Revit's solid counts the
  end faces of all 159 of the office's mullions that have one. A partner now hides an end only where it
  coincides with it (a cosine above 0.99999). The 8 read equal to Revit's on the concrete office as built and
  at permit (9 different quantities to 1 each), 7 of the timber office's 9 as built and 5 of its 11 at permit;
  30 mullions' values change and nothing else, and 122 of 126 exports are byte-identical.

- **A curtain mullion's box gives its `NetVolume` and `NetSurfaceArea` only
  where Revit's solid is that box.** A mullion whose box volume
  differs from its saved mesh's, as a mullion with a 45 degree end does, takes
  the mesh's volume, which is Revit's, and loses its `NetSurfaceArea`; an
  overlapped mullion is left out where a mullion with a box that is not its
  solid (a section that most boxes of its type do not have) lies over one of its
  ends. rvt-open had written 24 wrong values on the BIM4LCA timber office at
  building permit.

- **A curtain mullion's end beside an oblique mullion, or a partner end beside a mullion across inside, no longer hides it or leaves its mullion out, and a joint centred under a mullion across is hidden.**
  Revit's `Qto_MemberBaseQuantities.NetSurfaceArea` counts every end of the
  BIM4LCA concrete office as built that has only an oblique mullion at it (50
  of 50), a partner and an oblique one (76 of 76) or a partner and a mullion
  across inside (52 of 52), and hides the 4 ends of the timber office at permit
  where a partner meets a mullion across at its centre. The rule that read a
  mullion's ends hid the partner ends, kept those joints and left a mullion out
  for an oblique mullion or one across inside at an end (150 of the concrete
  office as built's 10,003, 153 of the timber office's 7,876). It now reads 131
  and 130 of them, with Revit's count on every one, and the offices gain 108
  (concrete, as built and at permit) and 107 (timber, as built and at permit)
  `NetSurfaceArea` values equal to Revit's, none different; the 4 values
  different at permit fall to 1, the 3 pieces of a chain of 50 x 50 mm
  mullions being Revit's. 9 of 126 exports move, by that value alone (the
  offices, 32 mullions of each `rac_advanced` save, 24 of Snowdon Towers
  Architectural); the 70 and 69 mullions whose partner end an oblique mullion
  keeps get none here.

- **A curtain mullion's `Length` and `Span` are its saved mesh's extent along its axis where the record box overruns the solid.**
  49 mullions of the BIM4LCA timber office at permit were written 0.01 m to
  0.279 m (0.49% to 14.3%) longer than Revit's export has them, because the
  record box they took their length from overruns the solid. A mullion whose
  box volume is not its mesh's now takes the extent of its mesh along
  the axis its record runs it along, where the mesh is a prism along it and the
  extent lies within 35% of the box's `Length`, and its `Span` the same;
  otherwise the box's length stays. 49 more of 7,872 read equal to Revit's, and no other value on
  that file or any model with a Revit export changes; none of Autodesk's 58 samples
  changes either.

- **A continuation of another section no longer hides a curtain mullion's end face.** The 2
  `Qto_MemberBaseQuantities.NetSurfaceArea` values one end face short on the BIM4LCA timber office as built are
  two pieces of a row where a 50 x 50 mm mullion meets a 150 x 50 mm one end to end, and Revit's value counts
  the end where the sections differ whole and hides the end where they match, as it hides an end only where it
  coincides with its continuation's end face. A partner now hides an end only where its section is the
  mullion's. The 2 read equal to Revit's as built and at permit (different 2 to 0 and 6 to 4); 4 values change
  and nothing else, and 124 of 126 exports are byte-identical.

- **A curtain mullion turned near 45 degrees about its own axis gets its `Span`
  and `Length`.** rvt-open draws such a mullion as the box along
  its own axes, but that box is not solvable from the record box where the turn
  leaves the box's two horizontal extents nearly equal, so `add_mullion_span`
  wrote nothing: 18 of the BIM4LCA office's 10,003 mullions as built. Where the
  mullion's own Z is one of the model's axes, the record box's extent along that
  axis is the mullion's length, its two other axes being square to it, and 6 of
  the 18 now read a `Span` of 0.7 m, equal to Revit's export's. The other 12,
  turned about a horizontal axis so that their own Z crosses the model's axes,
  keep no `Span` or `Length`.

- **A curtain mullion beside an overlapped mullion is read like any other, but for two kinds.**
  The rule that tells which end faces of a curtain mullion Revit's solid keeps
  left a mullion out whenever one of its ends lay within 6 cm of a mullion that
  was left out or overlapped (another lying over it). Applied to the 314
  mullions of the BIM4LCA concrete office as built and the 280 of the timber
  office whose only unread neighbours are overlapped ones, it gives Revit's
  count on 312 and 272, the others having no value or being of two kinds
  that, measured on the BIM4LCA offices, stay unread: a mullion with a
  mullion across centred on an end (3 of 28 wrong), and an end with no
  partner where an overlapped mullion's axis lies on the end's plane, a
  vertical standing on the bar's face (4 of 4 wrong, none of the 216 chain
  ends the rule gets right). The concrete office as built and at permit gain
  353 `NetSurfaceArea` values and the timber office 320 and 316,
  every one equal to Revit's, none different; 13 exports with no Revit export
  to meet gain 562 more (`rac_advanced`, `rme_advanced`, `rme_basic` and
  Snowdon Towers Architectural). The neighbours of a mullion left out stay
  unread.

- **A door or window is no longer written as its opening alone when its
  type draws geometry in no material of its own.** The exporter takes a type
  whose value block holds no geometry-material map as one that only cuts
  its host; the scan of that block missed a map whose values are all unset
  or name a material whose name it did not read. The type's native map
  now decides: it is empty on every door and window Revit exports as its
  opening alone (RE1's CasedOpening, Snowdon Towers' 47), and those keep
  their openings; no export of the reference models, the BIM4LCA office,
  the R2025 models or Autodesk's samples changes.

- **Of an element framed in several partitions, the exporter keeps the newest frame, not the one with the greatest height.**
  A Revit 2024 and later project rewrites an edited element into a newer
  partition and leaves the earlier frame in place, and the exporter kept the
  frame with the greatest vertical extent, so an element made shorter since kept
  its older, taller frame. On the BIM4LCA timber office at building permit 414
  elements with a body in Revit's export (251 curtain panels, 65 doors, 52
  mullions, 42 walls and 4 columns) were read from an older frame, the newest
  frame having Revit's height on 405 of them and the frame kept on 1: 3
  mullions and 2 columns had a `Length` 0.05 to 0.123 m too long, 20 members
  the type of an older frame, and 2 walls an older type's `Width`. The values of
  that file that differ from Revit's export fall from 18 quantities and 52
  properties to 1 and 1, and the BIM4LCA housing gains 25 quantities equal to
  Revit's. Five exports move, and in each only the elements whose frame
  changed: the timber office at permit (250 IfcPlate, 74 IfcMember, 66 IfcDoor,
  48 IfcWall, 7 IfcSpace, 4 IfcColumn and 1 IfcCurtainWall), the concrete
  housing as built (60 IfcPlate, 16 IfcCurtainWall, 13 IfcWindow, 8 IfcSlab,
  5 IfcCovering, 4 IfcWall, an IfcDoor and an IfcSpace) and at permit (20
  IfcWall, 7 IfcWindow, an IfcRoof and an IfcSpace), and the timber housing as
  built (4 IfcCovering, 2 IfcWall, an IfcDoor and an IfcSpace) and at permit (7
  IfcWindow). Five values that were equal on the timber office at permit are no
  longer written (two walls retyped since the earlier save take a type whose
  layers are not read, and two mullions stand beside a mullion whose
  frame moved), and one wall is drawn from its record box where it was
  drawn from its saved mesh. Within one partition the greater extent
  still wins. Revit 2008 to 2023 already kept the newest frame.

- **A roof, stair, stair flight or building element proxy with no "IFC
  Predefined Type" of its own or its type's is written `NOTDEFINED`, as
  Revit's export writes it,** on the releases measured, where it was
  written with none: roofs on Revit 2024 to 2026, stairs and flights on 2024,
  proxies on 2024 to 2027. Furniture already took this default.

- **NOTICE names the sample corpus's licences correctly.** It said
  phi-ag/rvt is under the Unlicense. GitHub reports that repository as MIT,
  and the Autodesk sample families in it are under CC BY-NC-SA 3.0 (its
  `examples/Autodesk/LICENSE`). The MCP crate's NOTICE is a link to the
  same file, so it says the same. The viewer's demo list called those
  families "redistributable", and its privacy note offered phi-ag/rvt's MIT
  licence as covering them; it now names the same licence. The viewer site's
  build staged the 2024 and 2026 families and published them, where NOTICE
  says they are not redistributed. They are now marked local only: the site's
  build leaves them out, and fails if one reaches the site. They still stage
  from a local checkout and in the viewer's CI tests.

- **A plane and a cylinder meet along a shared edge that crosses the
  cylinder's strips obliquely.** The cylinder cut its strips at points on
  straight chords between the edge's saved samples, off the plane, while
  the plane kept only those samples, so the two meshes did not share a
  boundary there. Both faces now draw the samples and a point on the plane
  and cylinder's own intersection at each strip cut, wherever every saved
  sample of both faces is one point on the plane; otherwise each keeps the
  saved samples as before. On a generated oblique cut the plane goes from
  2 segments to the cylinder's 13. On the 27 public models with Revit's
  export, 459 bodies change and every one has fewer open edges (1,714,883
  to 1,653,663 in the 19 models that change); the bodies within 1% and
  0.01% of Revit's volume and within 0.01 and 0.001 ft of its surface stay
  the same, no body changes its source, and export time is unchanged. On
  Autodesk's 105 samples from 2014 to 2027, 2,508 bodies change in the 84
  models scored against the earlier export, each with fewer open edges, by
  at most 0.0025 ft and 0.19% of their volume.

- **Families of Revit 2008 to 2011 draw their forms and nested families
  instead of boxes.** Those releases give the `ElementId` class schema tag 19
  (tag 20 from Revit 2012 on), so the schema reader read every id as an object
  wrapping it and no extrusion found its sketch: every form fell back to its
  bounding box. The reader now finds `ElementId` by its class name. With ids
  read, four families of Revit 2009 and 2011 measured draw every visible form
  as a solid. Three more causes are fixed with it: such families keep their
  nested families' documents among their own objects, which were drawn as the
  family's own forms at its origin (each element's `m_famId` now names the
  document that holds it, and each nested instance is drawn from its family's
  document by its transform, mirrored where it is flipped); their stored
  bounding boxes are faceted, so an extrusion with arcs may be up to 2.51% of
  its largest radius larger on a side than its box; a sketched circle saved
  as an arc a thousandth of a turn short now closes. Of a record kept in
  several partitions, only the newest copy is read, and the sample host a
  hosted family's template keeps (a door's wall, a face-based family's block,
  named by the family's `m_refs`) is not drawn as one of its forms. Their forms and nested
  instances take the material their record names (by the material's name, as
  the material resolver reads only 2015 and later), so colours and glass
  transparency show. The file's own family is the
  root family no family symbol names that holds the most elements; a nested
  instance is drawn with whatever of its family decodes (undecoded forms as
  their stored boxes) and the nested families that family places in turn;
  and solved forms of these releases accept a faceted stored box as
  extrusions do.

- **On a Revit 2015 to 2023 save, a wall foundation is an `IfcFooting`
  `STRIP_FOOTING`, as from 2024.** Those saves' element records name no class,
  so every Structural Foundations element was written as an `IfcFooting` with
  no predefined type; a wall foundation's class (`ContFooting`) now comes from
  its native record, read without decoding its graph. On a held-out Revit 2021
  project all 11 wall foundations read take the class and predefined type of
  Revit's own export. A family instance of the category stays an `IfcFooting`
  on those saves, as Revit 2015's export writes one (BIMcollab's structural
  example, 16 of 16), and does not take 2024's `IfcSlab` `BASESLAB`.

- **A wall end whose join step names an omitted target stops flat at its
  partner's near face.** At a layered butt join, rvt-open drew
  the end of a wall that stops to the layer that reaches furthest into its
  partner, as Revit cleans such a join layer by layer. Where the end's
  `JoinEndGStep` names an omitted target, Revit's export instead ends the whole
  wall flat at the partner's near face. Such an end now stops there with every
  layer, where its record joins no roof or floor to the wall: 8 ends of the
  BIM4LCA concrete housing at permit, 435 or 390 mm long before, are now
  Revit's, with nothing else moving. A roof-joined wall is left as it was,
  since Revit ran one such end on over the height its roof join shapes. The
  rule rests on one building (`docs/one-project-rules.md`).

- **A wall's quantities from its saved mesh set aside each opening at its
  real height.** Where a door's or window's opening starts above its
  placement, the box `wall_mesh_quantities` sets aside for it was as
  tall as its start plus its top, so the faces of the wall above a window up
  to that height were taken for the opening's. The box is now the opening the
  writer cuts: from its start, as high as it is.

- **Revit 2015 to 2023 doors and windows cut the outline their symbol cuts.**
  On those releases a door's or window's opening was its record
  box, frame and trim included, and its `OverallWidth` and `OverallHeight`
  were not written; the outline its symbol cuts and its own transform were
  read on 2024 to 2027 only. Both are now read on 2015 to 2023 too. On every
  save of Autodesk's `rac_basic` and `rac_advanced` from 2015 to 2023 each
  opening is the same project's 2024 save's in size, and in place but for 24
  `rac_advanced` windows 0.0075 m off it on the 2015 to 2020 saves, and its
  door or window has the 2024 save's `OverallWidth` and `OverallHeight`.

- **The 2024 rows read as an `ArcWallRectOpening` index are no longer
  elements, and the export no longer claims their host join is missing.**
  Every id those rows name is a system element: on Core
  Interior all 4,917 name `ConceptualConstructionType`,
  `ConceptualSurfaceType`, `GStyleElem`, `FillPatternElem`,
  `LinePatternElem` or `MaterialElem` records, and none names one of the
  192 elements that cut its walls. The other five 2024 projects measured,
  whose walls hold 165 `SWallRectOpening`s and 4 `ArcWallRectOpening`s,
  give no row. `iter_elements` no longer yields them (Core Interior's
  `production_class_counts` loses `ArcWallRectOpening` 3,777 and
  `source_coverage.exported_element_fraction` goes 0.20 to 0.92), and
  `unsupported_features` no longer lists
  `opening_index_to_ifc_openingelement_host_join`, which it did on every
  file: wall openings are written from the walls' own records.
  The `opening_index_without_host_geometry` gap, which nothing
  filled, is gone. The IFC is unchanged.

- **The viewer's schedule names a layered element's material, the diagnostics
  count what `--revit-property-sets` adds, and a few messages say what the
  export does.** No IFC value changes.
  - The viewer's schedule read only an element's single material, so a wall
    of layers showed none where the elements CSV names its layer set. Both
    now read one rule: profile set, then layer set, then single material,
    then constituents.
  - `rvt-ifc --revit-property-sets` added its sets after the export's counts
    were taken, so `exported.total_entities` missed them; the counts are taken
    again after it, as after every other step that changes the model.
  - With no Revit Level recovered, the warning said the IFC used a fallback
    storey. It has none, and its elements are contained in the building;
    the warning says so.
  - The element panel printed a length that rounds to zero as `-0.000 ft`, as
    its placement rows never do.
  - A glTF export drops a material index past the model's materials, which
    would have made the file invalid, as the IFC writer already drops it.

- **Four more mullions in each BIM4LCA office file get Revit's
  `NetSurfaceArea`.** A mullion beside an overlapped one is left out
  where an end has no partner and the overlapped mullion stands on that end's
  plane. A vertical overlapped only at its far end, its foot inside the
  mullion below, left out the short pieces on its top, as the timber office's
  3027086 did to 3028901 and 3028902 once its newest frame was kept. The rule
  now counts an overlapped mullion there only by its end nearest the joint. On
  the office in concrete and in timber, as built and at permit (one project),
  4 mullions in each file go from missing to equal, and none becomes different.

- **Family instances that use their own geometry take their own type
  GlobalId wherever the file holds them so.** Revit writes an instance drawn
  from its own geometry as its own type, and the reader took that from a slot
  near the end of the instance's `GElement` data object; on longer objects the
  slot sits inside other data, so on the BIM4LCA files 1,543 such columns,
  beams and a casework element took their symbol's shared type. An instance
  whose object lists both a `GInstance` and a `Geometry` sub-object is now
  taken as using its own geometry where it is a column, a structural column,
  structural framing or casework. Other classes keep the old reading: on
  Autodesk's `rst_basic` 2024 save, 26 foundation piles and pile caps hold both
  while Revit shares their type, as Revit's exporter also compares the
  instance's geometry with its symbol's, which isn't read.

- **A door that also cuts a second wall running along its own now gets that
  opening, where the two walls span the same heights.** Revit's
  export cuts it ten feet deep across the two walls, as wide and as tall as the
  door's own opening, centred on the face of the door's own opening on the side
  the door's local Y points away from. rvt-open counted these steps as
  `door_second_wall_parallel_to_door_wall` and wrote nothing. It now writes the
  opening where the second wall's base and top are the door's own wall's: of the
  BIM4LCA models' openings that lie within their wall's height, Revit writes
  every one in a wall of the door's wall's heights (23 of 23) and not the one in
  a wall of other heights. Of the openings that stand above or below a second
  wall of other heights, Revit writes 42 on the BIM4LCA models and 1 on Snowdon
  Towers Architectural but leaves out 4 and 3, and nothing read tells them apart,
  so those steps still write nothing and are counted, as are doors that face
  along their walls.

- **A part of an aggregate is no longer counted as written outside any storey.**
  `unsupported_geometry_missing_level` counted every element whose own
  storey is empty, so the flights and landings of a stair, which reach their
  storey through the stair as in Revit's export, were counted as storeyless: 28
  of the 79 elements a Revit 2027 structural model reported. The count now holds
  only the elements, and the wholes, that are in no storey. The IFC file does not
  change.

- **A saved planar face closes across a boundary point another triangle
  already uses.** Where the triangulation of a planar face uses a point of
  its boundary in one triangle but runs a longer edge of the next triangle
  straight past it, that edge is now split at the point, so the body has no
  crack there. No point moves or is added and the winding is kept; a split
  that cannot be proved safe keeps the triangles as they were. Over 31
  public models, 246 bodies gain 2,470 triangles and no vertex list changes.
  Against Revit's own exports of 10 of them, 547 more base quantities are
  equal to Revit's (walls' Height, side areas and volumes, beams' areas,
  volumes and cross-section area), 394 of them from different and 153 from
  missing, and none moves away from Revit's.

- **A plane keeps its own saved corner where a curved face's edge ends on
  the plane just off it.** Where the curved face's end sample lies on the
  plane but up to 3.9e-4 ft from the plane's saved corner, and that corner
  lies on the curved surface to within a tenth of the gap (so the two faces
  differ in where along their shared curve the edge ends, not across it),
  the plane's ring keeps its corner, which its other edges meet. Such a
  face was left out of the element's mesh as `shared edge surface samples
  disagree`. A gap across the curve is still refused. On the Snowdon
  Towers architectural sample a roof goes from 209 open edges to 51 and a
  bleacher slab edge from 72 to 8, with the same points and no edge shared
  by more than two triangles; no other sample changes.

- **A plane face whose loop's edges meet a hair apart is drawn.** The saved
  mesh of a face was refused when two edges its loop links met more than
  1e-7 ft apart, and the element fell back to its record's box. On the MEP
  advanced sample (Revit 2024 to 2027) floor 576122, a ring round the
  courtyard, has two edges 0.00019 ft apart on its top and bottom faces, so it
  was drawn as its 188.5 by 146.3 ft box, 27,575.6 ft² in plan over the open
  courtyard. On a plane, edges the loop links now meet within 0.0005 ft, and
  the floor is its saved ring, 4,644.6 ft² with its shafts and pipe holes.

- **A plane and a surface of revolution meet along a shared edge whose one
  saved end leaves the plane.** Where the revolution's end of such an edge
  lay off the plane by less than 0.00039 ft and every other saved point
  agreed, the plane kept only its saved points and the revolution drew its
  own end and its strip points, so the two meshes did not share a boundary
  there. Both faces now draw the plane's saved point at that end and the
  same points between; a gap at an interior point, at both ends or past the
  limit still leaves each face as it was. On a generated section of a
  cylinder the plane goes from 2 segments to the revolution's 13, either
  way round. Over 180 exports of public models (Autodesk's samples from 2014
  to 2027, the BIM4LCA models and Snowdon Towers) one edge is anchored, on
  the Snowdon Towers facades model, and every IFC is unchanged.

- **A wall profile region that a pocket equals stays that pocket.**
  A region of a wall's edited elevation profile that one of its pockets equals
  is written as that pocket's opening, with the wall left whole. The
  pass that carries a region on to the wall's end carried such a region
  too, after which it no longer equalled the pocket, so it was cut into the
  wall's body: the one case the profile rules say must not happen. A region a
  pocket equals is no longer carried.

- **A door or window of a Revit 2015 to 2023 file that the reference-list join
  leaves untyped is typed from its own native record.** The scan names a type
  only through a symbol record with a name entry, and for most windows of a
  Revit 2018 project the list holds only the type's master symbol, while
  Revit's own type is an id the scan knows nothing of. The instance's native
  record names it (`InstanceInfo.m_symbolId`), and its master symbol gives the
  type's name and the family. A member of a model group takes its master symbol
  as the type, as Revit's export does, and is left untyped where its symbol is
  not a copy of that master. Such doors and windows now have Revit's Name,
  `ObjectType` and type object, with the type's `Pset_WindowCommon.Reference`
  and `Pset_DoorCommon.Reference`. Their type objects' GlobalIds are not
  Revit's, and they take no material from the type map yet.

- **Stairs of a Precast Stair type that the type's record doesn't name are
  typed.** On `rac_basic`, two stairs of type 141749 had no type object and a
  name of `Stair-<id>` on every save from 2024 to 2027: on 2024 the type's
  record holds its name where the read expects parameter entries, and on 2025
  to 2027 the native read named only constructions 0 and 1. The native read
  now names construction 2 `Precast Stair`, as Revit's export names the BIM4LCA
  housing's type 462868, and a stair type the record read leaves out takes its
  family and name from its native record, which gives the same as the record
  read on every type both read.

- **A wall whose edited elevation profile closes below its record box ends at the
  profile's highest point, and its `Height` is the profile's.**
  The BIM4LCA office's terrain files hold a wall (1387731) whose profile closes
  3.6765 ft below its box over its whole 173.9 ft: Revit's body ends at the
  profile's highest point, 196.5223 ft, where rvt-open drew the box's 200.1988 ft,
  because its openings are cut from the profile's own bounding rectangle and left
  the strip up to the box solid, and it wrote the box's 5.520605 m as the wall's
  `Qto_WallBaseQuantities.Height` where Revit writes the profile's 4.4 m. The wall's
  body is now drawn to the profile's highest point, and it carries `ProfileTopSource`
  (`wall_top_at_profile_top`), counted in `exported.wall_profile_top_sources`. The
  rule rests on that one wall, so it is as narrow as the wall allows: the record
  names nothing joined to or cutting the wall, the profile spans the whole of it
  and starts at its base, and its highest point lies below the box. A wall that
  goes on past its profile keeps the box's top, as `rac_basic`'s wall 493612 does,
  whose box holds the profile's line carried on. Revit 2024 only.

- **A wall with an edited elevation profile carries the openings Revit's export
  writes for it, the pockets of the profile against its convex hull, and the
  rest of its profile's cut is made in its body.** read
  the profile as the box less one opening for each run of its lines that leaves
  its bounding rectangle. That matched Revit's export on Core Interior's wall
  55840 and wrote an opening Revit does not write on ten more walls:
  eight walls of the BIM4LCA office, in both office files, and both of its
  terrain files' walls, one of which, 1387731, has an opening in Revit's export
  that is the first three lines of its top closed by a chord. Revit writes an
  opening only where the profile has a pocket against its convex hull, none on a
  straight sloped top, and tags it with the first line of the pocket's stretch
  (12 of the 15 pockets measured; the last line on the 3 of one Snowdon Towers
  wall, which nothing read explains). A pocket is closed by the hull's edge, or
  through the profile rectangle's corner where the edge cuts it off, as on Core
  Interior's wall 55840 (301.65 ft2); a pocket whose edge ends otherwise is not
  written. A region that a pocket equals is no longer an opening of
  its own: the pocket is written in its place and the wall keeps its body. Any
  other region is taken out of the wall's body as one boolean difference
  (`ProfileCutSource` `wall_profile_cut_in_body`, counted in
  `exported.wall_profile_cuts`), so the shape is the one it had and the openings
  are Revit's. A wall the cut cannot be made for keeps its regions as its
  openings, as before.

- **A railing's `PredefinedType` is its own or its type's.** rvt-open
  wrote none on any railing. A railing now takes its own or its type's "IFC
  Predefined Type" where that is one of IFC4's `IfcRailingTypeEnum` enumerators:
  on the BIM4LCA office and housing files 360 railings read as Revit's export
  writes them and none differs. A railing with no such value stays unset:
  Revit's 2024 export writes `NOTDEFINED` on the 8 of those files, and its 2027
  exporter leaves the attribute off, so nothing is written there without a
  measurement per release. A Revit 2027 save still writes none.

- **A railing that names a ramp and has no level of its own is aggregated under
  the ramp on Revit 2024, as Revit's export aggregates it.** Revit's
  export writes the BIM4LCA housing's ramp as an `IfcRamp` with its two
  railings as parts, where rvt-open wrote them as plain elements of their
  storey. The office's eight railings that name a ramp each have a level of
  their own, and Revit's export leaves them plain, so they stay plain.

- **Revit 2015 files follow the export phase,** as Revit 2016 to 2023 files
  do.
- **A plumbing fixture whose type draws nothing visible is left out**, as
  Revit's export leaves it out; the diagnostics count what is left out.
- **An IFC export holding a number that is not finite is refused** instead of
  being written as `NaN` or `inf`, which no IFC reader opens.
- **A roof drawn as its record box no longer cuts the top of the walls under
  it**, unless the box is exactly the roof's layers and its outline is read.
- **A type's value block ends where the next native record starts**, so the
  two doors of `rac_basic`'s 2027 save keep their Width and Height.
- **A door set in no wall is placed at its stored origin**, which Revit's
  export gives its placement.
- **The sloped line of a wall's edited elevation profile goes on, along its
  slope, to the wall's end.**

- **Revit 2008 families draw their forms (measured on two private 2008
  families that drew nothing).** Revit 2008 writes its data objects with no
  ElementId: an object is Adler-32, size, payload and size. Read with a
  `u32` id in front, each object took the one before's trailing size for its
  id and overlapped it, so every second object went unread (929 of one
  family's objects were gaps, 1 now), and the rest were keyed by that size
  instead of their element's id: no sweep found its sketches. A 2008 object
  now takes its root's `m_id` as its id, and a 2008 sweep's profile fields
  (profile family, its plane, offsets, flip), kept on the sweep itself rather
  than in `m_profileData`, are read. The two families go from 0 of 12 and 0
  of 6 forms drawn to 21 of 24 (3 voids, all cutting) and 12 of 12. Files from
  2010 on are framed as before (every object's id equal to its `m_id` on 633
  published families and 65 manufacturer families).
- **Spline lines in family sketches are drawn as splines.** A sketch line
  drawn as a spline keeps the spline in its control data (a Hermite spline or
  a NURBS curve) and a straight line between its ends as its curve; the
  straight line was drawn, so a chair's bent tubes came out straight. The
  spline is now evaluated and thinned to the points its shape needs. On 65
  manufacturer families 12 gain 13 solved extrusions that were boxes, one
  nested box becomes its solid, and every overall size stays the same (60 of
  61 families with a CAD view still within 1% of it).
- **A sweep whose path crosses its profile's plane more than once is swept
  from the segment beside the profile.** The first crossing was taken, so a
  U-shaped seat cushion was pushed along the opposite side of the U and
  stood outside the seat it belongs to.

- **A revolved face whose trim loop steps along the surface's pole is
  read.** Where a revolved profile touches its axis (a dome, a rounded
  end), every `u` there is one point, and the loop runs along the pole from
  one edge's end to the next edge's start, whose parameters differ. The
  loop was refused as `disconnected UV boundary` and the element kept its
  record's box; both ends now stay where the surface is a surface of
  revolution, both have the same `v` and the profile's point there lies
  within 1e-7 ft of the axis, and the loop must still hold three distinct
  points in the model. A seam and every other surface are still refused.
  The hanging fireplace of Autodesk's basic architectural sample is drawn
  from its saved mesh on every save from 2015 to 2027, within 2 mm in each
  extent of Revit 2023's own export of the 2023 save, and the faucet of the
  Snowdon Towers architectural sample within 2 mm of Revit's export of
  that file.

- **A roof's sketch holes stay in its `GrossArea` and `GrossVolume`.**
  A flat roof Revit's export writes as a slab, drawn from a sketch with
  holes, gets its outline's area for `Qto_SlabBaseQuantities.GrossArea` and that
  area times its depth for `GrossVolume`, as Revit's export does: it writes the
  holes as openings and takes them off its `NetVolume` alone. A floor's holes are
  still taken off its `GrossArea`, which is Revit's on the 8 floors with holes of
  the BIM4LCA housing as built. The change moves one roof, in each of the four
  large saves of that project, whose two quantities were 0.9% to 2.9% under
  Revit's and are equal now; of 126 models no other export moves, so no second
  project exercises the rule.

- **A roof whose sketch is several loops is no longer sloped on its first loop
  alone.** Its first loop rose along the roof's slope while each further
  loop was written as a flat piece the height of the record box, so one roof was
  drawn two ways. Every loop of such a roof is now its plan's prism, as a roof
  sloped by arrows in several loops already was. No measured model holds one:
  120 of 120 exports, the Autodesk samples included, are unchanged.

- **The wall top and base passes tell a roof by its Revit record, not by the
  IFC entity it is exported as.** A wall is cut at a roof only where
  the roof is a level plate; a floor exported as `IfcRoof` now keeps
  its cut, and a roof exported as `IfcSlab` is held to the plate rule.

- **A plain footprint roof is written as its slabs, as Revit's export
  writes it.** Revit's export writes a gable, hip or shed roof as an
  `IfcRoof` with no body that aggregates one `IfcSlab` `.ROOF.` per
  slope-defining edge, each slab the part of the roof where that edge's plane
  is the top, typed by the `IfcRoofType`, with the roof's sub-element
  GlobalIds 2, 3, ... in the edges' order. rvt-open wrote one `IfcRoof` with
  the whole body. It now writes the same structure wherever it draws a roof
  from its slopes without a rafter cut and all its edges share one slope: on
  the tiny reference hip and gable roofs (fixtures-tiny-1) of 2024 to 2027,
  4 and 2 slabs, every slab's GlobalId and volume as in Revit's export (to
  0.0001 m³); on `R2025_Models.zip`, all 13 roofs Revit splits get its slab
  count and GlobalIds, 11 of them every slab's volume too (the two L-shaped
  hips with a raised edge put three slabs in another order), and the 9 roofs
  Revit keeps whole (rafter cuts, differing slopes, by extrusion) stay
  whole. The schedules list a roof once, and its quantities are its slabs'.
- **Hip roofs on Revit 2026 and 2027 are drawn from their slopes.** Their
  sketch lines' record boxes reach past the lines, so the record-box solve
  left them without an outline, and they were drawn from their saved mesh.
  A roof whose lines all carry slope blocks, one of them defining its slope,
  now takes its lines' exact ends on 2026 and 2027 too.
- **Roofs by extrusion are read on Revit 2024, 2026 and 2027.** Only 2025
  read a roof by extrusion's section. Its straight sketch lines are now read
  on every release their reader is measured on: the curved metal roof of
  `rac_basic_sample_project` saved by 2024, 2026 and 2027 is the 2025 save's
  body, vertex for vertex.

- **Roof slopes are read on Revit 2018 to 2023.** A footprint roof saved by
  2018 to 2023 was drawn from its saved mesh as one body. Its sketch lines'
  slope blocks (a shorter layout than 2024's) and ends are now read, with the
  lines its Sketch lists, so the roof is written as its slabs as on 2024 to
  2027: the tiny reference hip and gable roofs (fixtures-tiny-1) of 2018 to
  2023 get Revit's 4 and 2 slabs, every GlobalId and every volume as in
  Revit's export (24 known gaps closed). A roof whose read slopes do not
  draw it keeps its record box, which its saved mesh replaces, instead of
  standing as a level block of its outline.
- **Butterfly roofs.** A roof whose defining edges slope down into it
  (`rac_advanced_sample_project`'s roof 142430) was not read on any release.
  It is now drawn falling to its valley within its record box and written
  as Revit's two slabs, GlobalIds and volumes as in Revit's 2024 export.
- **Slab order of a raised edge.** A roof's slabs follow its edges by
  sketch-line id with a raised edge after the others, which gives Revit's
  GlobalIds on the L-shaped hips with a 300 mm raised edge of
  `R2025_Models.zip`.

- **Footprint roofs slope on Revit 2026 and 2027, and on 2024 where an edge's
  plane is not raised.** A roof sketch line's slope block is the same bytes
  on 2024 to 2027 on the tiny reference hip and gable roofs; 2026 and 2027
  were not read, and 2024 needed −rise/run at +0x3b where these roofs hold
  0.0. The 2024 hip and gable and the 2026 and 2027 gable now rise at 30
  degrees on every defining edge to their 6.2517 m top, as the Revit API
  reports, where they were written flat. The fascia depth and rafter cut stay
  read on 2025 only.
- **Doors and windows have their type's Width and Height on every release.**
  A family type's own slots hold its built-in Width and Height, which no
  definition record names, so they were not read; they are now, from the
  type's slot only. Each door and window of the tiny reference models on
  2018 to 2027 now has the Height its head height is computed from.
- **The `revit` convention writes only the types exported elements use.**
  All 105 type objects of Revit's own 50 IFC4 exports of the tiny reference
  models type an element; rvt-open also wrote every type the file defines
  (170 type objects and 381 property sets on the 2024 hip roof, now 4 and
  49; Revit writes 4 and 33). `--convention open` still writes every type.

- **A family instance Revit writes as a covering takes its saved mesh's face
  area where the mesh is one part.** Revit's export writes
  roof equipment such as ventilation units, snow guards and downpipe casings as
  `IfcCovering` `ROOFING` and gives each the area of the extrusion its body was
  exported as; rvt-open wrote none. Where the saved mesh is one connected part
  and its largest upper and lower horizontal faces are each one piece of the
  same area, that area is Revit's `GrossArea`: 72 values on the BIM4LCA office
  and housing, equal to Revit's on all 72, with nothing else moving. A body of
  several parts (a vent's plate and duct) and one whose faces differ (a
  downpipe, which Revit gives none) keep none.

- **A room bound by its parameter block says so, every refused wall end is
  counted, and a material layer's name is its `Name`.**
  - A room bound to the Level its own parameter block names, where its
    record names none, carried `LevelBindSource`
    `partition_element_record_reference_list`; it now carries
    `partition_room_parameter_block`.
  - A wall with one end refused with face evidence and the other without
    counted only the first: `exported.wall_end_reads_unmarked` now counts the
    second, as `docs/export-diagnostics.md` says every refusal is counted.
  - `IFCMATERIALLAYER` wrote a layer's name in its sixth attribute
    (`Category`). IFC4 puts `Name` fourth, and the name now goes there. No
    layer is named today, so no export changes from it.

- **Rooms on Revit 2026 and 2027 files take their outline, not their box.**
  The reader of a room's stored solid ran on Revit 2008 to 2025 only, so on
  a 2026 or 2027 file every room was its record box, and an L-shaped room's
  box covered its neighbours: Autodesk's `rac_basic` Entry Hall was 72.8 m²
  where its 2025 save gives 30.3 m². Every room of Autodesk's four sample
  projects with rooms (257) now gives the same verdict and area in its 2026
  and 2027 saves as in 2025.

- **A project with a single Level now exports it as its storey on every
  release, Revit 2023 and earlier included.** One Level was taken as the
  storey set only on Revit 2024 and later; on older files the storeys came
  from elements' base elevations instead. Einhoven (Revit 2023) wrote four
  empty storeys, `Level 1` and one per row of curtain panels (`Elevation
  6.562 ft`, `Elevation 13.123 ft`, `Roof`), and left its 28 elements outside
  any storey; it now writes one, `Level 1` at 0 ft with the GlobalId of
  Revit's own IFC4 exports, holding the wall, its two windows and the
  curtain wall with its 24 panels, as those exports do. The Level is read
  from its record and name block, and a single Level is still refused
  where any other Level record frames in the file. Of 379 public files
  from Revit 2010 to 2027, three exports change: Einhoven and two Revit
  2016 terrain files of one dataset, which gain their one Level as a
  storey where they had none; the other 376 are byte for byte as before.
- **Revit 2024 to 2027 curtain walls whose one panel is their only part
  are curtain walls, with their type's name.** A curtain wall with no grid
  line and no mullion was written as a wall named `Wall-<id>`: two on the
  `rme_basic` and `rme_advanced` samples of each of 2024 to 2027, now
  `Curtain Wall:Standard` aggregating their panel, 33 of the 33 curtain
  walls of Revit 2024's export of the project, and 14 on the DACH 2024
  sample, which writes 57 of its export's 59 (43 before), none extra. Its
  panel names the wall alone and lies in the wall's record box; a panel
  that is a basic wall beside another wall (Snowdon Towers) does not make
  it a curtain wall. The two DACH curtain walls still missing hold a door
  in place of a panel. Revit 2015 to 2023 are unchanged.

- **A round column no longer carries a square's quantities.**
  24 round columns of Autodesk's `rac_advanced` sample (450 mm, 6 in each save
  of Revit 2024 to 2027) hold a type whose one length is `b`, which the column
  quantity pass read as a square section, so each was written with the
  `CrossSectionArea`, `OuterSurfaceArea`, `GrossVolume` and `NetVolume` of the
  square that bounds it, 4/pi of the cylinder's. A column drawn from its saved
  mesh now keeps those four only where its box's volume is within 2% of the
  mesh's, and keeps its `Length`. No Revit export holds those saves to score the
  24 against; every model that has one is byte-identical.

- **A railing is not drawn twice where its continuous rail draws the same
  graphics, and a surface of revolution shares its edge points with a ruled
  face beside it.** A railing's top rail or handrail can draw a graphics node
  the railing's own graphics already hold, so that the body held the same
  triangles twice and read up to twice Revit's volume (the road-striping
  railing 2150302 of the Snowdon Towers architectural sample 2.000, the
  railings of the basic architectural sample 1.66 to 1.83); a rail primitive
  that is the same node of the same graph with the same points, triangles and
  placement as one the body already has is now left out once. A surface of
  revolution trimmed to a rectangle and a ruled face across an edge that runs
  along one parameter in both now each take the points the other draws along
  it, where the revolution had kept its own step count beside the ruled face's
  looser one: the trimmed ruled faces beside a revolution that met no vertex
  of it fell from 663 pairs to 0.

- **Surfaces of revolution and ruled faces of one connected group draw their
  shared edges through the same points.** A face took its neighbour's grid
  without the points that neighbour had itself taken, so a point a middle face
  took from one side did not reach the face on its other side, and two
  surfaces of revolution side by side exchanged nothing. The exchange now runs
  over the whole group of faces until no face takes a new point. It covers
  edges that run along one parameter in both faces; an edge that crosses both
  parameters of either face, a surface of revolution whose trim is not one
  rectangle, and two ruled faces neither trimmed to a rectangle keep their own
  points.

- **A surface of revolution whose trim is not one rectangle and a rectangular
  one beside it draw their shared edge through the same points.** The trimmed
  surface kept its own points, so where its rectangular neighbour had taken
  points from the faces beyond it, their shared edge was drawn through
  different points. The two now take each other's points; two trimmed
  surfaces of revolution still exchange nothing. On the 27 public models with
  Revit's own export, the pairs of one trimmed and one rectangular surface of
  revolution meeting at a point only one of them draws fall from 554 to 0, and
  those of two trimmed ones from 1,536 to 1,160; directed edges without their
  reverse fall from 2,065,164 to 2,055,267, with 0.8% more triangles, and no
  body scores worse.

- **Ruled faces that share an edge draw it through the same points, and a ruled
  face with curved profiles is cut into fewer steps.** A ruled face trimmed to a
  rectangle and one that is not (its trim is cut into strips) now take the points
  each draws along the edge they share, so they meet where each used to put its
  own. A face's grid took one step more than the face beside it where a trim end
  read 1.0000000000000029 instead of 1, which parted a ruled face from its
  neighbour along the whole edge; steps are now counted to 1e-9. The twist bound
  that sets how many `v` steps a ruled face with curved profiles takes is 0.007 ft
  (it was 0.001 ft): the timber office's two stair runs are drawn in 1,720
  triangles instead of 6,892 and keep Revit's volume to 0.005%, the ramp flight
  keeps no directed edge without its reverse, and the duct fittings of the two
  mechanical samples are drawn in 996 triangles instead of 5,532.

- **`rvt-sheet --list-views` lists only views `--view` draws.** Loaded
  families' own plan views (their `Ref. Level` plans) are no longer read as
  the project's, and view templates are left out: on BIM4LCA's Office
  Terrain project the list falls from 51 views to 12, and on RE1 Electrical
  from 69 to 2, with no listed view refused. `--view` takes a view's
  ElementId where views share a name (a floor plan and a ceiling plan of one
  level), and a sheet with no view placed on it says so.

- **A door's or window's `FireRating` is read from its saved parameter
  captioned Fire Rating on Revit 2024 to 2027.** Where its type's family
  type table gives no Fire Rating, the element's own value of that parameter,
  else its type's, is written as the `FireRating` of the standard sets that
  define one. A contributor's Revit 2025 window types hold their rating that way.

- **A body whose shared symbol the file holds but whose graph could not be
  decoded names the reader's own refusal, not a missing symbol.** The saved
  mesh refusal of such a body read `missing current symbol graphics N`, as if
  the file lacked the symbol. It now reads `current symbol graphics N not
  decoded:` and the reason the graph was refused, such as the graph value
  budget. On the BIM4LCA concrete housing at building permit, the 12 bodies
  that stayed boxes (7 doors and 5 sanitary terminals) now each say so. No
  body is drawn differently.

- **`Formats/Latest`: a `char` field is 1 byte and a `short` field 2, not 2
  and 4.** `FieldType::decode` gave the descriptors with base
  byte 2 a size of 2 (a `u16`) and base byte 3 a size of 4 (a "deprecated
  i32 alias seen in 2016 to 2018 only"); the native graph decoder had read
  them as 1 and 2 bytes. The schema names the types (every `std::pair<
  char, K >` slot carries base 2 and every `std::pair< short, K >` slot base
  3, in all 13 family files, 2014 and 2016 to 2027), and the instances settle
  the width: the 58 Autodesk sample projects of Revit 2015 to 2027 hold
  402,652 native records with an instance of such a field, 402,293 of them
  decodable without the extensible-storage catalog (the other 359 are
  Revit 2024 records that need it), and all 402,293 are read to their last
  byte at 1 and 2 bytes (683,250 instances of 20 fields). `FieldType`'s
  widths read 65 of them, those whose only instances are empty byte buffers,
  and each field rewritten alone to another width leaves none of its
  non-empty records whole. The byte buffers are files that frame their own
  length: 13,407 PNGs end with their IEND chunk at exactly the declared
  count, and 8,157 RTF streams open with `{\rt`. Base 3 is not confined to
  2016 to 2018: the schema has 24 to 27 `short` fields and three `short[3]`
  arrays in every release 2014 to 2027. `walker::read_field_by_type` reads a `0x02` primitive as a `u8` and a
  `0x03` primitive as an `i16`, and a `0x02` vector or container (a byte
  blob, which the walker could only skip the count of) as its whole bytes.

- **A column or beam drawn as its type's I or hollow section binds to a storey
  by its base elevation, as one drawn as its record box does.** The
  section replaces the record box's footprint and must fit it, and the element
  stays at the box's base. `record_base_elevation_feet` did not list the two
  section body sources, so such an element whose record names no single Level
  lost the base-elevation storey binding its record box had given it.

- **A shaft opening cuts the floors and ceilings it crosses along its sketch.**
  A shaft was cut as its record box, so a shaft sketched as several loops cut
  everything between them: on the advanced architecture sample (Revit 2024 to
  2027) shaft 156935, four rectangles in a 189.5 by 176.1 ft box, left 4,800.9
  of the 16,746.2 ft² Revit gives each of the hollow-core floors 139803 and
  139829, and two stair landings nothing. On Revit 2024 to 2027 each loop of
  the shaft's sketch that meets a floor or ceiling is cut from it, and a
  ceiling it crosses is cut as a floor is (a shaft whose sketch is not read
  keeps its box in floors and cuts no ceiling): the two floors are now Revit's
  Area to 0.1 ft², and the furred ceilings 242937 and 247617, 719 ft² over it,
  are now within 0.1 ft².

- **`rvt-ifc --mode typed-no-geometry` keeps the `PitchAngle` of a floor drawn
  along its shape-edited plane.** The geometry modes write it
  (`atan` of the plane's gradient), and a level slab keeps its 0 in the mode
  without geometry because the rule is read before the mode strips the body;
  the sloped floor's was read after, so the mode left it out. Revit's export
  writes the angle whatever the body.

- **A sheet's sections and details are drawn inside their viewports, with
  hidden lines removed and the section plane's cut drawn.** A section was
  placed on the sheet by the model's origin, where a viewport's offset places
  the view's crop box origin: on the Technical School sample's sheet A2 the
  1:10 details landed 0.4 m left of the sheet and 0.6 m above it, the 1:20
  wall section 0.2 m left, and their viewports showed nothing. The viewport
  now frames the view's crop (with its annotation crop when that is on), and
  all four of A2's viewports lie inside the sheet within 25 mm of the centres
  the authoring tool reports. A section draws each element's outline where
  its near crop face cuts it, at a 0.5 mm lineweight, and only the edges no
  nearer face hides, found with a depth buffer at 0.2 mm on the sheet; floors,
  roofs and slabs are drawn too. Its text notes and detail lines, and the
  levels and grids it crosses with their heads, are drawn in it. A drafting
  view draws its notes, detail lines and the lines of a drawing imported into
  it (A2's Roofing Termination Detail), and a schedule on a sheet is named as
  not drawn yet instead of being called a view that is not a plan.
- **A text note's size is its text's, not its box's, and a note that wraps is
  broken into lines.** A note's stored height is its box's, ascent to descent
  and all its lines; the em is that over 1.117, which gives the widths of the
  notes and labels in the authoring tool's PDF of sheet A2 to within 1%. The
  wrapped notes of A2's Detail At Grade were drawn several times too large.
- **SVG drawings hold no control characters and a sheet's SVG frames the
  sheet.** A text note's stream after its terminating zero wrote NULs, which
  XML forbids, so a browser drew none of sheets A1 and A2; and model space
  drawn for the viewports widened a sheet's view box, so the sheet showed as a
  speck beside the model.
- **A plan leaves out the property lines and topography its view hides.**
  Property lines were drawn in every plan and a topography surface, which
  has no category of its own in the export, was never hidden: the Technical
  School sample's floor plan, which hides both, drew a 319 m surface and the
  site's property lines around its building, so sheet A1's viewport reached
  far past the sheet.

- **A curtain mullion turned off the model's axes is measured along its own
  axes down to a nearer-degenerate turn.** On the BIM4LCA office 6
  mullions of each concrete file and 8 of each timber file, shorter than
  their own section and turned some 45 degrees, get their `Span` and
  `Qto_MemberBaseQuantities.Length` from the box along their own axes, within
  0.0003 ft of Revit's; the 6 and 4 nearer 45 degrees keep rule.

- **`IfcSite` latitude and longitude are cut as Revit's export cuts them.**
  `RefLatitude` and `RefLongitude` were rounded to the nearest millionth of
  a second; Revit's export cuts each of degrees, minutes, seconds and
  millionths toward zero, so one or both differed from it by one millionth
  of a second. Over the 27 public reference models with Revit's export
  (the BIM4LCA models and Autodesk's sample projects) the latitude
  and longitude now equal Revit's on every model, where they differed on
  20 before; the site's turn, position and true north were already equal
  on all 27.

- **On Revit 2025 to 2027, a wall under a roof drawn from its slopes is cut
  along the roof's underside.** Each piece of the wall's plan rises to the plane
  of the roof face above it, as Revit's export draws these walls; before, they
  stood level at their own top, through the roof. A wall the roof's underside
  does not cover once, or that the underside crosses above its top or below its
  base, keeps its body. Measured against Revit's exports on 2025; 2026 and
  2027 are held to the same project's 2025 save.

- **A spiral stair flight's `Pset_StairFlightCommon.NumberOfTreads` is
  written.** The BIM4LCA office's assembled stair flight 3057703 was
  the one flight of 35 whose tread count rvt-open left out, where Revit's export
  writes 18: a spiral run's plan is an arc, so its begin- and end-with-riser
  flags are not read and its count was not computed. A spiral run whose treads
  are drawn as its body now gives its flight the number of those treads, and
  with `--revit-set-placement` its stair's flight set sums it; no other value
  on that file changes.

- **A stair run is called spiral only where its treads lie about one centre.**
  A flight was written as `SPIRAL`, and its stair as `SPIRAL_STAIR`, wherever
  every tread of the run gives `m_runType` 2. Revit's export of a Revit 2027
  model with no spiral run does not call three such runs spiral (their flights'
  types are `USERDEFINED` with an `ElementType` of `NOTDEFINED`). Such a run is
  now a spiral only where its treads pass the spiral test the 2024 spiral
  treads are drawn with (one centre, one pair of radii, each tread beside and
  above the one before), and its flight and stair keep `NOTDEFINED` otherwise.
  On the public samples nothing changes: the spiral flights and stairs of the
  BIM4LCA office and of Snowdon Towers Architectural keep their types.

- **IFC4: each part of a textured mesh split by material carries its
  material's style.** A triangle mesh whose faces draw a textured material
  and another was already written as one face set per material, the
  texture map on the textured triangles only and a colour map on the rest,
  but no part named a style, so a reader that styles items drew every part
  in a default material. Each part now has an `IfcStyledItem` with its
  material's `IfcSurfaceStyle`; IfcOpenShell 0.9.0 draws the parts in their
  own colours, and its schema and rule validation finds no issue.

- **Statements the code had moved past are corrected.** The rooms page said
  both phase rules start at Revit 2016; they reach 2015. A room's `NetVolume`
  is written on Revit 2026 and 2027 as on 2025, held to the samples saved by
  2025, where three pages still said 2024 and 2025. The export diagnostics
  described `joined_wall_face_inside_the_wall` as it was before such an end
  was pulled in, and gave as an example a saved-mesh diagnostic the decoder
  no longer writes. The viewer page said the recovery over the element
  records reports no progress; it reports a stage of its own. The support
  matrix gave the old release range as the reason the 2014 family's 85 of
  86 extrusions is not reproduced; 2014 is read, and it is not measured.
  BIMcollab's Revit 2015 example no longer writes the 3 air terminals
  Revit's export leaves out, which the release criteria and the evidence
  page still counted; it writes 7 site elements that export does not hold.

- **A rectangular wall opening in a wall drawn stepped is written.** The
  openings took only walls drawn as one extrusion, so in a wall
  drawn stepped the opening was left out without a word. A
  stepped wall keeps its whole prism, and the opening voids every piece of
  its body, so it is written there too. An opening whose corners do not lie
  in one plane across the wall, as on a wall whose axis was not read, is
  left out.

- **A wall a floor covers in part is drawn stepped.** Revit
  cuts a wall's top at the underside of the floor, roof or footing its top
  join or a Join Geometry cut pair names, over the part of the wall's plan
  that element covers, and leaves the wall's own top over the rest; rvt-open
  drew that only where one element covers the whole plan. A wall
  such elements cover in part is now one `SweptSolid` body: its own plan up
  to the lowest underside and, over the part of the plan they do not cover,
  convex pieces up to the next underside or the wall's top. On the BIM4LCA
  office that is 49 walls as built and 46 at building permit. Against
  Revit's own export, rvt-open's top equals Revit's over the whole plan on 583
  of 607 walls as built (544 before) and 571 of 589 at permit (530), and the
  area drawn at a wall's full height where Revit's body is cut falls from
  1,915.8 to 238.2 ft2 as built and from 1,888.1 to 38.1 ft2 at permit; no
  wall that was equal moved, the 64 and 70 walls cut whole, every wall's
  lowest and highest point and the quantity, property set, layer and opening
  scores are unchanged, and Core Interior, RE1 Architecture and the R2025
  models export byte for byte as before. A stepped wall carries
  `BodyHeightSource` `wall_top_stepped_at_covering_floor` and
  `TopCoverElementId`, and gets no `Height`, side areas or volumes, as
  before. The glTF and the plan sheet still draw it in its layers and by its
  stepped plan.
- **An element that only a cut pair names cuts a wall's top only where it
  reaches it.** A Join Geometry cut takes the volume the two
  elements share, which is the wall's top only where the element rises to it.
  Three office walls as built (3484876, 3490093, 3490551) pass through a slab
  whose top is 0.984 ft below theirs, and Revit leaves their tops whole;
  the rule that cut a wall at any element it names would have cut them. The
  64 and 70 walls the earlier rule cuts whole are unchanged, and a cut-pair element
  that reaches the wall's top (20 walls as built, 10 at permit) still cuts.
- **Not drawn, and measured.** A wall whose layers Revit ends at different
  heights (the KS walls 1347198 to 1347201, taller in rvt-open by 102.9, 14.3,
  35.7 and 11.7 ft2 as built), a top Revit cuts at a height no join names,
  and the gaps and ends Revit's walls have where no floor reaches. One wall as
  built (3004978) keeps its full height: 0.0243 ft2 of its plan, all of it
  inside the wall it abuts, is cut by Revit, and no width, area or position
  of that piece separates it from the pieces Revit keeps, 0.032 ft slivers
  included (they are drawn). The room schedule leaves a stepped wall's
  Width, Depth and Height columns empty, since its body is no longer one
  extrusion, and the GLB's stepped tops are not scored.

- **A Revit 2023 save's storeys take their Level type's name as
  `Pset_BuildingStoreyCommon.Reference`, as from Revit 2024.** The shared
  native reader of an `ElementId` read only Revit 2024's `m_id.m_id64`; it now
  reads the older `m_id.m_id` too. On Autodesk's 2023 samples each storey's new
  `Reference` equals the same project's 2024 save. The walls reader keeps
  reading only the 2024 shape: reading the older one moved `rme_basic`'s walls
  to a flat cover where its 2024 save steps them.

- **The export's storey warning counts each way an element reached its
  storey, and no longer describes a count of zero.** It said "N building
  element(s) reached their storey through the Level ElementId their own
  element record names, the rest through a measured elevation match" even
  where N was every element, as on all 970 of Core Interior's, and it
  counted rooms as building elements. It now says "all N element(s)" where
  one join placed them all, and otherwise names how many reached their
  storey by the Level ElementId, by a measured elevation match, by another
  rule and by none, leaving out the parts of an aggregate.

- **Trim loops that cross are no longer filled where they overlap.** The
  strip mesher of cylinder, cone and other trimmed curved faces covers the
  region between crossings by the even-odd rule, which fills the part two
  overlapping cutouts share. Loops that cross are now found first, at both
  sides of every strip: cutouts that one loop crossing none of them
  encloses are cut as their union, and any other crossing (a cutout across
  the boundary, or edges that cross inside a strip) is refused rather than
  drawn wrong. Only loops whose boxes in the surface's parameters overlap
  are compared, so a face of many separate holes costs no more. No face of
  Autodesk's architectural and MEP samples (2015 to 2027) or of the Snowdon
  Towers architectural and plumbing samples has such loops: none of them
  changes.

- **The tag-drift table gives every class its own tag, for the whole
  schema.** `docs/data/tag-drift-2016-2026.csv` held 122 classes, read from
  the first 64 KB of each release's `Formats/Latest`, and each cell was the
  word after the class's name, which is the tag of the class's base: on all
  852 cells the old and new tables both fill, it is one more than the class's
  own tag. The table is now written by the schema grammar
  (`RevitFile::schema_classes`, where a tag is the class's definition
  ordinal) by a new example, `tag_drift`: 4,822 class names, 3,792 classes in
  2016 rising each release to 4,690 in 2026, 3,732 in every release and 33 of
  those on the same tag throughout. Every value in the old table changes, and
  of the 52 classes it showed as gone by 2026, 50 are still in the 2026
  schema. On the `rac_basic_sample_project` and `rst_basic_sample_project` of
  each release 2016 to 2027 the two schemas are identical, and the table is
  the same from either. `docs/data/tag-drift-heatmap.svg` now draws the 150
  classes defined earliest, is valid XML, and keeps its legend inside the
  figure. The ArcWall record docs now say that the tag those records carry,
  `0x0191` in 2023 and `0x019c` in 2024, is the tag `VWall` is defined under;
  `ArcWall`'s own is one less in both releases.

- **Bold, italic and underline of dimension and spot elevation styles are integers.** `TEXT_STYLE_BOLD`, `TEXT_STYLE_ITALIC` and `TEXT_STYLE_UNDERLINE` are kept as an integer in the Int set of some elements and as a whole-number float in the Double set of others (148,932 entries each on the 101 public sample files, none with a fraction); `SchemaObject::stored_parameters` and `nested_parameters` returned the float as a `Double`, where Revit shows an integer. They now return the integer. Revit's API reports an integer for all 2,382 values of these three parameters that the dump of the public samples holds.

- **The IfcSite stands at the project position.** Under `--convention
  revit` (the default) the site is placed at the shared coordinates of the
  internal origin and turned by the angle to True North, with the context's
  True North the shared Y axis, as Revit's IFC4 export writes it: all 10
  exports of the tiny reference models set 2 recipe 20 (2018 to 2027) put the
  site at E/W 10 m, N/S 20 m, turned 30 degrees, and rvt-open now does too.
  `--ifc-origin` still moves the origin from the internal frame.
- **Areas carry their category and area.** An Area's record has no box, so
  the record scan gave it no `Category`; it is now `Areas`, and an Area drawn
  from straight boundary lines has its `Area` (the tiny areas of 2018 to 2023
  and 2025 to 2027 within 0.01 m² of Revit's).
- **Shaft openings, rectangular wall openings, toposolids and topography
  surfaces.** A shaft opening is written as the `IfcOpeningElement` it cuts in
  each slab its record box crosses in a volume, named for the slab's type and
  tagged with the shaft, as Revit's export does (the Level 2 floor, not the
  Level 1 floor the shaft stands on); an element that only cuts openings is
  listed once in the element table under its category. A toposolid (2024 on)
  and a topography surface are `IfcGeographicElement .TERRAIN.` with their
  record box, which a topography surface's saved mesh replaces where site
  content is read.
- **A footprint roof with no slope-defining edge is its one slab on Revit
  2018 to 2023**, with Revit's GlobalId (the flat roof of the tiny reference
  models set 2 recipe 7, 2018 to 2020).
- **Grids** are read from their records (Revit 2023 to 2027 on the tiny
  reference models; 2018 to 2022 not yet) and written as
  one `IfcGrid` of named `IfcGridAxis` lines on the first storey, a row per
  grid in the element table.
- **A wall with an edited elevation profile** takes the location curve its
  record's driver names, so it has its `Axis` and length on 2024 to 2027.

- **Topography subregions and graded copies are no terrain elements of
  their own.** A topography surface read from its element record was
  written for every toposurface, so `rac_basic_sample_project` (2015 to
  2027) gained 2 and `rac_advanced_sample_project` 1 box-bodied
  `IfcGeographicElement .TERRAIN.` (subregions or graded copies), which Revit's
  export does not write: a subregion is drawn inside its surface's body and
  a graded copy not at all. Those records are now left out, which brings
  both samples back to their terrain counts before topography records were
  read.
- **The IfcSite is placed relative to the survey point.** It stood at the
  shared coordinates of the internal origin, which is Revit's placement only
  where the survey point is at the shared origin. It now stands at the
  internal origin's shared coordinates less the survey point's, as Revit
  2024's own exports place it: `rac_basic_sample_project` at (9.234, -11.277)
  m (it was at (-19.824, -18.808) m), Snowdon Towers Architectural at (0.68,
  0.43, 241.554) m, and `rac_advanced_sample_project`, `DACH_sample_project`
  and the BIM4LCA models unchanged. Where the survey point is not read the
  site stays at the internal origin.

- **A wall turned off the model's axes can get its side areas, gross volume and
  height when its mesh is a prism less its openings.** The rule that
  reads those walls compared each face with the openings' world boxes. A world
  box is the opening's own extent only when the wall lies along a model axis or
  across one, so a turned wall was refused. Each opening is now taken as the
  corners of its rectangle, read in the wall's own frame, which is exact at any
  turn of a wall whose openings turn with it.
  On the models Measure scores, one wall is reached, in a held-out Revit 2025
  file (counts only). It gains the four values, each equal to Revit's, and no
  other export moves.

- **A wall whose extra faces are the jambs of an opening rvt-open cuts with
  nothing filling it can get its side areas, gross volume and height.**
  The rule for a wall that is a prism less its openings counted only the
  openings of the doors and windows it hosts. A rectangular opening cut through
  the wall with no filler (a wall opening, a door's opening in a second wall)
  now counts too. A recess, which stops inside the wall, does not, and neither
  does an outline that is not a rectangle.
  On the BIM4LCA housing and office (two projects, eight files), 745 more of the
  walls' `GrossSideArea`, `NetSideArea`, `GrossVolume` and `Height` values equal
  Revit's, with no value different and none Revit's export does not write.

- **Every type object has a GlobalId of its own.** A type read for
  several symbols can leave several type objects of one entity and Tag that all
  take the writer's fallback GlobalId. The BIM4LCA office at permit (timber)
  wrote one mullion type as 7 `IfcMemberType` with one GlobalId, and their
  property sets and `IfcRelDefinesByType` repeated it too: 24 `IfcRoot.UR1`
  findings in IfcOpenShell's validation, one for each repeat. The first of them
  keeps the fallback and each later one takes a GlobalId that carries its place
  in the list.

- **A wall end is no longer drawn through a wall the end rule does not read.**
  A wall with an edited elevation profile now keeps the end its
  record gives where such a wall, one the record does not join there, stands
  where the end would be drawn. It is marked `unread_wall_stands_in_the_added_end`.
  That covers a wall drawn as a solid other than its plan's prism, one whose base
  join names elements, and one whose ElementId several entities hold. Before
  this, the end was drawn through it with no marker and no count. The wall is
  found from the plan and the heights of the body the export draws for it, and
  one whose body cannot be bounded is taken to stand there.

- **The viewer no longer calls a Revit 2008 to 2014 file an unsupported
  version.** Its file status warned "Unsupported Revit version" for any file
  before Revit 2015, though rvt-open reads 2008 to 2014 element records
  experimentally; it now warns only
  outside 2008 to 2027, as `rvt-inspect` decides. `rvt-inspect`'s
  `unsupported_revit_version` message, and the docs that quote it, name the
  same 2008 to 2027 range.

- **A vertical framing element gets no `Slope`.** rvt-open wrote the angle
  of its location line, 90 degrees, in its common set. Revit 2024's and
  Revit 2026's IFC4 exports of `rst_advanced`'s 2019 save write 0 on its 10
  vertical members, and the line's angle on its 12 sloped ones. Where
  Revit's 0 comes from is not read, so the value is left out.

- **A click in the viewer picks what is drawn.** A raycast does not look
  at `visible`, so with a category hidden a click on what is drawn behind it
  selected the hidden element instead, and a category hidden before the meshes
  arrived stayed drawn. A new browser test,
  `viewer/tests/folded-pieces.spec.ts`, opens the BIM4LCA office as built, hides
  every category but one, and clicks until a click lands on a piece folded into
  another element's body, read from the raycast's own hit: the panel, GlobalId
  and tree row are the owner's, it states no size, and the category and schedule
  counts are the elements the export writes, and a stair flight shows the storey
  of its stair. It runs in the viewer's browser
  tests on a hash-checked copy of the model, and says NOT MEASURED if the host
  of that copy cannot be reached. Before this, nothing in a browser exercised a
  folded piece.

- **The viewer's Schedule panel, element info panel and scene tree show each
  element on the storey the IFC writes it in, and list only the elements it
  writes.** `build_schedule`, `element_info_panel` and
  `build_scene_graph` took an element's level from its own storey and listed
  the further pieces of an element of separate loops, which the export writes
  as items of the owner's body and not as elements. They now read the
  writer's own decision, `rvt::ifc::step_writer::placements` and `storey_of`,
  as the MCP server, the rooms schedule and the elements CSV do:
  a part of a stair (a run, landing or stringer) or of a curtain wall
  is on the storey of its whole, an element in a room on the storey of the
  room, an opening on the storey of its host, and a folded piece has no
  schedule row and no tree node. An element the export contains in the
  building only is in the schedule with an empty storey and in the tree's
  `Unassigned` storey. An element with folded pieces has no size rows in its
  panel, as its CSV row has no size cells: its body is several items, which
  one width, depth and height cannot state, and the panel does not call the
  size missing. A folded piece is still drawn in the 3-D view, so a click can
  pick it; the click selects the element whose body it is part of (the panel
  names it in the new `entity_index`), with its tree row, its GlobalId, and a
  highlight and a zoom over the element and all its pieces, and a category's
  highlight and zoom cover the pieces of the elements in it. The category
  list counts the elements the tree lists. A part of several wholes sits
  under the first, as the export has it. A door or window is nested under its
  host wall in the scene graph only where both are on the same storey, an
  element whose host is not a node of its own is a node of its storey, and so
  is one of two elements that host each other. The JSON the bindings return
  keeps its shape, with `entity_index` added to the panel.
  `docs/viewer-api.md` says what the storey is. Measured with
  a probe in a run (code, `base=none`, `scorers=none`, nordic and
  r2025 on), where all 8 models pass the probe's 10 checks (the schedule's
  rows and the tree's nodes are exactly the written elements, each on the
  storey `storey_of` gives it, in level-elevation order; every sampled
  panel has that storey, names the written element in `entity_index` and,
  for an element with folded pieces, states no size and does not list
  `extents` as missing; a folded piece has the panel of its owner): on the
  BIM4LCA office as built the schedule goes from 13,021 rows to 12,974 and
  at building permit from 13,067 to 13,020, the 47 rows left out in each
  being `IfcCovering` pieces, and 599 rows of each change storey (542
  `IfcMember`, 35 `IfcStairFlight` and 22 `IfcSlab`, all parts of a whole):
  542 from one storey to another and 57 from none to a storey, and the tree
  and the panels move the same 599; the tree's `Unassigned` storey goes from
  60 elements to 3 as built and from 59 to 2 at permit. The panels of all 19
  elements with folded pieces as built and all 20 at permit have their size
  rows left out. On the Revit 2025 stair models r2025-13, r2025-14 and
  r2025-15 the 27 rows stay 27 and 3 take a storey, and on r2025-16 and
  r2025-17 the 25 rows stay 25 and 1 takes one, each from none to a storey;
  Einhoven's 37 elements move none and lose none, and neither it nor the
  Revit 2025 models has an element with folded pieces, a null result that
  does not exercise the fold path or the size rows. The IFC text `rvt-ifc`
  writes is the same on 8 of 8 of those models, in a run (head
  `scorers=none`). These figures cover the
  Rust side: the three functions' output and the panel's `entity_index` and
  extents. The probe did not count elements that host each other, so that
  path is not known to be exercised. Not measured: the viewer's TypeScript
  (the click selecting the written element, the highlight and zoom over its
  pieces, the category counts, the part under the first whole) in a real
  browser, since no browser test exercises the fold path; the held-out
  models and Autodesk's samples; 2024 Core Interior and RE1; and the
  viewer's saved-mesh model beyond what the probe builds
  (`ExportOptions::default()`). The probe's checks derive from `placements`,
  so they prove the viewer's views follow the writer's decision and not that
  the decision is right . The diagnostics' count of folded pieces is: before it
  the Schedule panel's total read 47 below the diagnostics' on the office.

- **`rvt::research::views` reads large schedules.** A schedule whose record
  holds more than 100,000 values was left out of the catalog; the reader's
  budget is now the saved-mesh reader's 1,000,000.
- **`rvt::research::views` gives what a sheet printer reads.** Each view's
  `Viewer` frame (`ViewFrame`: `m_boundedSpace`'s `m_orig` and `m_basis`)
  for plans, sections and elevations as well as 3D views; each side of the
  crop box's own active flag (`CropBox::active`); a sheet's revisions
  (`m_explicitlyPresentRevisionIds`) and its project and shared parameters
  with a text or integer value; and a viewport type's view title family
  (`ViewportAttributes.m_familyTagId`). On the BIM4LCA office all 21 placed
  views carry their frame and the 51 sheets 138 parameter values. Behind
  `unstable-research`.

- **A curved wall's chords stay within 0.0005 ft of its arc whatever its
  radius.** Each arc of a curved wall's outline was capped at 512
  chords, so a radius past about 100 ft over a half turn gave chords straying
  further inside the arc than the 0.0005 ft its doc and promise
  (0.0047 ft at 1,000 ft). The cap is now 8,192 chords, which holds the
  tolerance up to a radius of about 27,000 ft. An arc that would need more is
  not drawn as an arc, and the wall keeps the body it would otherwise have.

- **Walls drawn from a solid get their `Axis`, a disallowed end is no
  longer cut back on 2024 to 2027, and a join of three or more walls names
  them all.** A wall whose body is written as a solid (a stepped top, a
  mesh, a compound of extrusions) now gets the same `Axis` representation as
  one drawn as a single extrusion: on its location line, from end to end of
  its body along it, as Revit's export writes it. Where a wall's record
  disallows joins at an end, the cut the record-box join solver took there
  is given back, so the body runs to the end of its location line, as
  Revit's does. Where the record's join at an end holds two or more other
  walls, they are written as `JoinStartWallElementIds` /
  `JoinEndWallElementIds`. On the public Revit 2024 and 2025 sample projects
  with Revit's own IFC4 exports, walls with an `Axis` went from 5,554 to
  5,938 of 6,042 and axes within 0.001 ft of Revit's from 2,885 to 3,112;
  wall bodies whose ends are within 0.001 ft of Revit's went from 3,716 to
  3,719. The tiny reference models are unchanged.

- **A wall's base is not cut at the top of a roof drawn as its record box.**
  The base pass took any roof's top as a level a wall's base
  stops at. For a roof drawn as its record box (a roof by extrusion, or a slope
  its reader does not read) that is the box's top, not the roof's, which
  is a flaw the top pass already avoids. The base pass now
  takes a roof only where the top pass does: a level plate, its box exactly its
  type's layers and its outline read.

- **A wall whose base join names a floor or footing that covers its plan only
  in part is cut at that element's top over the part it covers.** Revit takes a wall's base up to the top of the element its base
  join names where the two share plan, and leaves it at the wall's own base
  where they do not. The BIM4LCA office's Basement walls 2058499 and 2058501
  as built stand past the edge of their footing (2058504, 0.24 ft of their
  plan lies outside it, 0.55 ft once their ends reach Revit's), so they kept
  their base, and the earlier end rule kept their ends 0.31 ft short of Revit's
  because the longer plan would only have added base. They are now the convex
  pieces of their plan inside the footing's outline, cut along its sloped top,
  and the rest of the plan from the wall's own base (`BodyBaseSource`
  `wall_base_sloped_at_floor_covering_in_part`; `wall_base_cut_at_floor_covering_in_part`
  for a level top), a wall whose covered part is not read keeps its base and says
  so (`BaseCoverRefusal` `partly_covered_plan_not_read`). Measured on the
  office as built against Revit's export :
  the two walls keep Revit's lowest point (174.2126 ft), take Revit's end
  (y 75.4183 ft), and their volume goes from 4.497 ft3 over Revit's (35.302
  against 30.805) to 0.147 ft3 under (30.658), a net of the upper step that
  the earlier end rule's end then omitted and the far end's sloped top, the same as
  wall 2057670's to 3e-5 ft3. No other wall of the office as built changes (607
  bodies compared), and the office at building permit is byte for byte what
  `main` writes. A wall whose base join names an element that covers the whole plan is decided by
  those alone, as before, and one that covers part counts only where none
  covers the whole; a cut that resolves and whose solid cannot be made keeps the
  prism and says so (`BaseCoverRefusal` `base_cut_solid_not_made`). No other
  model takes the rule . The level top of a partial cover, a
  partially covered wall with no end extension, a footing with an opening under
  a wall and a wall whose ring is clockwise or concave are exercised by no
  measured wall.

- **Layered walls on Revit 2024 to 2027 end layer by layer at more joins:
  walls of different heights, corners of three or more walls, and T joints
  beside a wall drawn over another.** At an L joint of two layered walls
  with the same layer functions from the outside of the corner, the layers
  now nest into the corner whatever the walls' heights, as at walls of one
  height; a taller wall that runs through a lower one reaches its far face
  with every layer, since above the lower wall nothing cleans its layers
  back. At a corner of three or more walls, a layered wall that stops
  against one layered wall listed before it nests its layers against that
  wall where that wall runs through the corner, and stops square at its
  near face where that wall is itself cut back by a wall listed before it.
  A wall drawn over another along the same line (a second wall on one
  line) no longer hides the join at the other's end, so its T joint or L
  joint is read. Matched by ElementId against Revit's own IFC4 export at
  0.001 ft, over 6,631 walls of the 2024 to 2027 tiny reference models, the
  R2025 set, Core Interior, RE1, the BIM4LCA models, the public 2024 sample
  projects and Snowdon Towers (2024): 4,848 walls have both body ends
  within 0.001 ft, from 4,683; 173 go from wrong to right and 8 from right
  to wrong. Ends at joins of three or more layered walls: 849 match, from
  794. The tiny reference models still match on every wall.

- **A wall's box gives its quantities and its `Height` only where Revit's solid
  is that box.** A wall whose saved mesh is whole and has
  another volume than its box (a wall with an angled end, a box longer than the
  wall) loses the quantities taken from the box and takes the mesh's
  `NetVolume` and, of a wall of no more than four vertical faces, its areas. A
  wall whose type has several layers is given none of its box's quantities and
  no `GrossFootprintArea`, which Revit's export omits on it, and takes the
  mesh's where that is whole. Its `Height` is written where the mesh's vertical
  span confirms the extrusion's height, and dropped where it does not, as on a
  wall whose lower part is cut away. On the BIM4LCA housing every wall `Height`
  that differed from Revit's is gone and several hundred are written.

- **A Revit 2023 curtain wall gets its `Length`, and a wall record of Revit 2015
  to 2023 is read with its control joins.** The native wall
  reader took every ElementId in the shape Revit 2024 writes, so a record of
  Revit 2015 to 2023 gave it no control joins, side joins, exposed faces, step
  partners or type. It reads either shape now. On Autodesk's three sample
  projects of Revit 2023 that hold curtain walls (34, 9 and 33 of them) each
  gets `Qto_CurtainWallQuantities.Length`, equal to the same project's 2024
  save's on all of them. One Revit 2021 project (counts only, its export
  through another tool) has 167 of its 390 angled walls' ends within 0.001 ft
  of Revit's, where it had 124. A wall's step ids are still read as before,
  because the wall top cover and the areas they start are not measured before
  Revit 2024. An ordinary wall of any release takes its `Length` only where
  its curve cut back at the reaches its joins give is as long as the curve;
  the side areas, footprint and volumes of 2015 to 2023 walls, and the
  curtain walls of the sample saves before 2023, stay out, as does
  everything that needs the steps.

- **A wall's end at a corner of three or more walls follows the order its
  record joins them in.** A join's walls are listed in the
  order Revit joined them, and an earlier wall wins: counting only the walls
  that overlap in elevation (the list also names the walls on other storeys
  that end at the same point), a wall stops at the near face of the
  perpendicular walls listed before it, meets flush a wall that continues it
  when that is listed before the next perpendicular wall, and otherwise runs
  through the perpendicular walls listed after it. The faces are those of each
  wall where its own line ends, since walls of different thickness are
  aligned on a face, not a centreline. It is read only where it is right on
  every measured end: a butt join, every wall straight and meeting at a right
  angle or straight on, no element but a wall cutting the wall, the faces that
  decide agreeing, and the wall single-layer or stopping against single-layer
  walls. An end it reads names the wall it stops at or runs through
  (`JoinStartWallElementId`) only where one perpendicular wall alone decides
  it. Against Revit's own export of the BIM4LCA office, 510 of 607 walls
  as built have both ends within 0.001 ft (482 before) and 430 of 589 at
  building permit (422); 30 and 8 ends go from wrong to right and none from
  right to wrong. Two single-layer walls that meet at a mitre (R2025
  `18_WallJoins`, the only one measured) end on the line through the two
  corners: 9 of its 9 walls, from 7. Core Interior and RE1 export byte for
  byte as before. Layered corners of two walls, a layered wall at layered
  walls and every corner a column cuts were measured and are not read.

- **Every wall-cut step that writes no opening is counted.** In a wall
  not drawn as an axis-aligned prism, `wall_body_not_an_axis_aligned_prism`
  counted a door's step only where its cut flag read 0 and never counted a
  shadow step, though a framed wall counts both. A cutter a wall's record names
  in two steps was written once and the second step dropped unseen; it is now
  counted as `cutter_named_again_in_wall`. No measured export holds either
  case: 61 of 61 exports and the counts in 43 of 43 `diagnostics.json` files
  are unchanged.

- **A wall end that a joined wall's face lies inside is cut back over that
  stretch of height.** The end rule read only faces that lie beyond the
  end the record box gives, and refused a wall where a face lay inside it
  (`joined_wall_face_inside_the_wall`). Revit cuts such an end back: on the
  BIM4LCA office at building permit, walls 2056705 and 2056770 by 0.0985 ft above
  182.087 ft. The wall's own plan now stops at that face, and a strip carries it
  out to the end below.

- **A profile-edited wall's end follows, at each height, the first wall its
  record joins there that stands.** Revit steps the
  ends of the BIM4LCA office's Basement walls 2057668, 2057670, 2058499 and
  2058501 up the wall's height, to the face of the Basement wall beneath, then
  of a wall between it and Level_01, then of Level_01's. Which of the walls
  that stand at a height it follows is the order in which the wall's record
  lists the walls joined at that end (`JoinEndGStep.m_realJoined`; the order of
  `m_geomJoined`, the last wall that stands and the least ElementId each give a
  different end on at least three of the four walls). **That order rests on 4
  walls in one project.** The end is now drawn as the wall's own plan to its
  top and one column from its base for each distance the end reaches beyond the
  next, each to the height the walls it follows stand to, from the plans of
  those walls: a plain rectangle, a layered profile, or a wall whose top a
  floor cut in steps, read by its pieces up to its own top. The labelled
  approximation (`BodyEndSource`
  `wall_end_to_base_wall_upper_step_omitted`, which omitted the steps above the
  wall beneath) is retired; a wall carries `BodyEndSource`
  `wall_end_stepped_to_joined_walls` or keeps the end its record gives with a
  counted reason. A kept end carries `BodyEndRefusal` (`joined_wall_not_read`,
  `joined_wall_top_not_read`, `joined_wall_does_not_meet_the_end`,
  `joined_walls_do_not_reach_the_wall_height`,
  `joined_wall_face_inside_the_wall`, `joined_wall_faces_overhang_the_lower_end`,
  `base_cut_lost_on_extended_plan`, `base_not_cut_over_the_extended_plan`,
  `base_solid_not_made_over_the_extended_plan`, `wall_stands_in_the_added_end`)
  only where the faces of the joined walls read before the refusal show it
  short of or past them: a wall that already has Revit's end carries nothing,
  and the reason is counted in `exported.wall_end_reads_unmarked`, which also
  holds `end_join_curve_not_at_the_box_end` and `end_join_list_not_read`. The
  diagnostics count the walls that take the rule and the ends that depend on the
  order (`exported.wall_end_sources`, `wall_base_sources`,
  `wall_ends_order_dependent`); only those ends test the order, and on the office
  they are the 4 as-built ends, 3 orderings chosen after about four alternatives
  had been tried. The rule is on its own release list (Revit 2024). Only the two
  BIM4LCA office files take it (4 walls each); no wall of the other 109 exports
  of the unfiltered run does.
  On the office  the four walls have Revit's end at every height and no point of
  their plan above Revit's top; 2058499 and 2058501 at building permit go from
  0.044 ft above Revit's lowest point to Revit's, and the wall beneath them
  (1347201, a layered wall whose top a floor cut in steps) is read. **Their
  volume is not Revit's to 0.01 ft3**: it is 0.209 ft3 over (0.207 at permit)
  on all four, which is the far end's sloped top that the profile line does
  not reach, not the ends. Walls 2056705 and 2056770 at permit keep
  their ends with `joined_wall_face_inside_the_wall`: Revit cuts them back
  above 182.087 ft and the rule only adds. No other wall's body in either
  office file changes, and every other export of the unfiltered run is byte for byte `main`'s but Autodesk's Snowdon
  Towers Architectural, whose two refusal markers the policy above removes where
  the wall already has Revit's end.

- **A wall with an edited elevation profile, cut back by its join from inside
  the wall beneath it, is drawn to that wall's face.** The
  Basement walls of the BIM4LCA office that stand on the sloped footings
  were cut back, by the join of their record, to the face of a Level_01
  wall that overlaps them by 0.66 ft of 9.5; Revit's body at the base runs on
  to the face of the Basement wall beneath, which the record box's end lies
  inside. A wall with an edited profile that is a plain rectangle along a model
  axis, drawn from its record box, with a join trim, now has its end drawn to
  the faces of the walls its record joins there, where the cut of the wall's
  base still resolves over the longer plan. A wall that keeps
  an end the rule would have drawn carries `BodyEndRefusal`, counted in
  `exported.wall_end_refusals` and logged as `wall_end_extension_refused`. A
  rule that did not ask the record's joins drew a Snowdon Towers soffit wall
  0.1016 m longer than Revit's. This corrects the earlier entry
  that says that 2 walls as built (4 at permit) are 0.123 ft
  (0.044 ft) off Revit's lowest point because their plans end short of Revit's:
  walls 2057668 and 2057670 have it as built and at permit, and 2058499 and
  2058501 with.

- **A wall foundation on a Revit 2015 to 2022 save is named from its native
  record too.** The native type reader reads every native release for wall
  foundations alone; Levels keep 2023 to 2027. On Autodesk's `rst_basic` 2016
  to 2022 saves the 4 wall foundations take the name, type and `Reference` the
  project's 2024 save writes for them.

- **A Revit 2023 save's wall foundations are named from their native record,
  as from 2024.** Recovery reads 2015 to 2023 saves in a branch of its own,
  which ran none of the steps that name types from native records; it now runs
  that step. On Autodesk's `rst_basic` 2023 save the 4 wall foundations take
  `Wall Foundation:<type>:<id>`, an `IfcFootingType` and
  `Pset_FootingCommon.Reference`, as the project's 2024 save writes them.

- **Wall foundations in Revit 2024 and later saves are named and typed as
  Revit names them.** A wall foundation's type is named only in its native
  record (a `ContFootingType`'s `SymbolInfo`), which wasn't read, so each wall
  foundation was written `StructuralFoundation-<id>` with no type object and no
  `Reference`. It now takes the type's name and the family `Wall Foundation`,
  and the type's name as its `Pset_FootingCommon` `Reference`, as Revit's IFC4
  exports of Autodesk's `rst_basic` 2024 save write them
  (`Wall Foundation:Bearing Footing - 900 x 300:<id>`, typed by one
  `IfcFootingType`). Saves from Revit 2015 to 2023 do not read this record yet.

- **Walls report how each end is joined, read from their own record on
  every release from 2018 to 2027, and have an `Axis`.** A wall's record
  lists the joins at its location curve's ends, the walls in each, the join
  type and whether joins are disallowed at an end. The export now writes
  `JoinStartType` and `JoinEndType` (`Abut`, `Miter`, `SquareOff` or
  `Disallowed`) beside `JoinStartWallElementId` and `JoinEndWallElementId`,
  in the element table and in the diagnostics (`decoded.wall_join_types`),
  and takes the partner from the record: 2018 to 2023 walls now have
  partners, a mitred corner names its partner, and an end with joins
  disallowed is no longer reported joined to the wall it touches, nor cut
  back against it. Each wall's `Length` (`Dimensions` set) is its location
  curve's on every release. Every wall drawn as an extrusion gets an `Axis`
  representation on its location line, from end to end of its body along
  it, as Revit's export writes it, and a 2018 to 2023 corner whose two
  record-box bodies the record joins by a mitre is cut on the corner's
  diagonal. On the tiny reference models of 2018 to 2027 every wall's join
  partners, join types, length and axis now match the Revit API answer keys
  and Revit's own IFC export.

- **More layered wall ends on Revit 2024 to 2027 match Revit's bodies: walls
  whose data copies disagree on their line, L joints whose layer functions
  differ, and T joints whose layers nest.** A wall whose data copies
  disagree on its location line now takes its native record's line, so its
  body is drawn from its centreline and the joins of the walls meeting it are
  read (on the BIM4LCA office, long exterior walls). At an L joint of layered
  walls whose layer functions differ from the outside of the corner (a finish
  1 on one face and a finish 2 on the other, or walls of different layer
  counts), the layers of like function are paired, the cores first, and each
  pair nests; the stopping wall's unpaired outer layers wrap the corner and
  the through wall's stop at the partner's first paired layer. At a T joint,
  a layer outside the core whose face side shows the same functions as the
  other wall's near side nests past that many of its layers.
  The wall's `Axis` ends where Revit's does at such joins, at the plain join
  (the other wall's far face where the wall runs through, its near face
  where it stops), not where its layers end. Matched by ElementId against
  Revit's own IFC4 export at 0.001 ft over 6,739 walls: 5,354 have both body
  ends within 0.001 ft, from 4,925 (454 go from wrong to right, 25 from right
  to wrong), and 5,673 have their `Axis` within 0.001 ft, from 3,950; walls
  with the right body ends but another axis drop from 1,357 to 84. The tiny
  reference models, the R2025 set and Core Interior still match on every
  wall.

- **A wall's quantities are no longer read from a saved mesh that failed to
  decode in a way that can leave part of the wall out.** A beam's
  and a column's mesh were already refused when any of their solids failed to
  decode. A wall's mesh is now refused for any failure but a view-resolved
  instance. That is the only failure on the 49 partial walls among the 7,406
  measured walls with a mesh, all in Autodesk's `rac_advanced` (2023 to 2027)
  and Snowdon Towers Architectural samples, and on the 17 of them checked
  against Revit's own drawn body the decoded mesh is that body. No measured
  export changes.

- **A wall's, ramp's, light fixture's and pipe segment's `PredefinedType` is
  its own or its type's.** rvt-open wrote none on every ramp, light
  fixture and pipe segment, and `NOTDEFINED` on 3,842 walls where Revit's
  export writes `PARTITIONING`, `SOLIDWALL`, `SHEAR`, `PARAPET`,
  `PLUMBINGWALL`, `STRAIGHT_RUN_RAMP`, `SECURITYLIGHTING` or `GUTTER`. Each
  now takes its own or its type's "IFC Predefined Type" where that is an
  enumerator of its IFC4 entity. A wall with no value keeps `NOTDEFINED`,
  which is what Revit writes there, and a ramp, light fixture or pipe segment
  with none stays unset, since Revit writes `NOTDEFINED` on some of them and
  no 2027 export of the three is measured. A Revit 2027 save still writes
  none on a wall.

- **A curved face and the plane beside it draw the edge they share the same
  way, so they meet.** Where a ruled face with a Hermite spline profile, a
  surface of revolution, or a cone shares an edge with a plane across both of
  the curved face's parameters, both faces now draw it straight between the
  points the file saves for it, and the plane has a point wherever the curved
  face's strips cross the edge. A trimmed curved face is meshed on points its
  triangles share, each strip side holding the grid's `v` steps and the
  loops' own points, and a plane beside a straight edge of its trim takes the
  same points. A ruled face with curved profiles takes the `v` steps its
  twist asks for. On the public models with Revit's export, the ramp flight
  of the office with terrain and the timber office's two stair runs have no
  directed edge without its reverse (552 and 1,088 before), as Revit's bodies,
  their volumes still read Revit's to 2 parts in 100,000, and Revit's
  vertices still lie within 0.0009 ft of the ramp flight, whose own
  vertices now lie within 0.0009 ft of Revit's (0.013 ft before).

- **Walls lose their curtain walls' regions and stop under their roofs as
  Revit's export draws them.** A curtain wall's opening in its wall is now
  written where it was left out: where the curtain wall comes within half a
  foot of the wall's end or beside another wall, clipped to the wall's body;
  where it rises past the wall's top or base, stopped there; and where its
  record's copies disagree, from the current partition's copy. Each such
  opening says so in `OpeningSource`, and a wall the clipped box would cover
  whole is left whole, as Revit leaves it. A wall under a roof drawn from its
  slopes is cut along the roof's underside on Revit 2024 too, and also where
  the roof is drawn from the mesh Revit saved for it. A wall whose base join
  names nothing takes its base up to a floor or roof plate its Join Geometry
  cut names where the plate reaches down to it. On the 27 public models with
  Revit's export, 712 of Revit's 1,420 unfilled wall openings are written
  with Revit's GlobalId (508 before), walls whose top stands more than 5 cm
  above Revit's fall from 100 to 45 and those whose base lies more than 5 cm
  below from 41 to 35, and the walls' elevation area, openings applied, is
  1,842 m2 above Revit's in all (4,480 m2 before). 111 walls are more than
  1 m2 below Revit's (104 before): of the 7 more, 6 by at most 1.9 m2, where
  Revit cuts a curtain wall's opening back or its body otherwise, and one
  whose opening boxes are Revit's own; one base now lies 0.16 m above
  Revit's. The window-to-wall
  ratio of the BIM4LCA permit models, measured the same way on both exports,
  moves from 27.85, 26.26, 17.41 and 17.44% to 27.94, 26.86, 19.24 and 19.74%
  against Revit's 27.99, 26.97, 19.55 and 19.55%.

- **The MCP server's element names, type objects, levels and element lists
  are the ones the IFC export writes**, and fields it leaves out when empty are
  optional in its output schema.
- **A floor's void is tagged with the sketch line Revit's export tags it
  with** where the lines run clockwise.
- **A floor whose corners are shape-edited is drawn along its sloped top**, and
  the walls that stand on it start from that top; it keeps its slab
  quantities, and a one-layer wall cut at it its layer colour.
- **Partition streams, and a family's embedded document, are read in the
  order Revit numbers their partitions**, not by name.
- **A room's outline takes off the round columns its stored solid holds.**
- **A plane face split into regions that tile it is drawn whole.**

### Security

- **Release assets you can verify.** Each CLI archive and the
  WebAssembly tarball now ships with a build provenance attestation
  (`gh attestation verify <file> -R helenkwok/rvt-open`), a CycloneDX
  SBOM and a Trivy report on that SBOM, next to `SHA256SUMS`. Every
  archive and its unpacked contents are scanned with ClamAV, and the
  release is not published if anything is flagged; when configured,
  each archive is also uploaded to VirusTotal, MetaDefender Cloud and
  Hybrid Analysis. The results are in the `scans.md` release asset,
  except Hybrid Analysis's, which are in the release workflow's log.
  SECURITY.md explains each check.
- **Repository scanning.** CodeQL (Rust, TypeScript and the workflows),
  cargo-deny, a Trivy filesystem scan and the OpenSSF Scorecard run on
  pull requests, on `main` and weekly, with results in the Security
  tab; CI also scans the Linux build with ClamAV. Dependabot proposes
  weekly grouped updates for Cargo, the viewer's npm packages and the
  pinned actions. Vulnerabilities are reported through GitHub's
  private vulnerability reporting.

- **The partition scanner stops at 16,777,216 candidates by default and says
  so.** `ScanOptions::default` kept every schema tag followed by two
  zero bytes, up to one for every four bytes of a stream, and each candidate
  holds about 250 bytes, so a crafted stream could take about 67 GB of
  candidates from the 1 GiB the reader lets a stream inflate to. Real files keep
  millions (at most 9,675,757 in a file and 6,531,651 in a stream, on the 28 files
  of Revit 2023 and 2024 measured), so the cap leaves 1.7 times
  the most any of them keeps and cuts none. A scan that reaches it returns the
  first candidates in stream order with `PartitionScan::truncated` set; a caller
  that needs more sets `max_candidates` to `None`. Nothing in the export or the
  CLIs calls the scanner, so no export changes.

- **serde_json 1.0.157.** The MCP server reads every request as JSON
  from its standard input, and serde_json 1.0.29 up to 1.0.156 let a
  crafted document get past the 128-level nesting limit and overflow the
  stack (RUSTSEC-2026-0650); the same release also validates a `RawValue`
  taken from a parsed map (RUSTSEC-2026-0649), a type rvt-open does not
  use. Every lockfile now holds 1.0.157, and the library, the MCP server
  and the DWG crate ask for at least that version, so a build without
  the lockfile cannot pick an affected one.
  The same serde_json release also fixes RUSTSEC-2026-0659 (1.0.105 up
  to 1.0.155): reading JSON text straight into a map with `bool` keys
  could build an error message that is not valid UTF-8. rvt-open reads
  no such map.
- **serde 1.0.230.** serde, serde_core and serde_derive 1.0.229 were
  withdrawn from crates.io, so every lockfile now holds 1.0.230, and the
  DWG crate's exact serde requirement moves with it. The library and the
  MCP server keep asking for serde `1`, which a build without the
  lockfile resolves to 1.0.230. 1.0.230 needs Rust 1.71, inside
  rvt-open's minimum of 1.89.

### Research

- **The beam-line scorer reads a cut beam's Axis curve and cut run.** For a
  beam a column cuts, `tools/re/beam_lines_vs_ifc.py` now says which IFC
  classes Revit's Axis representation holds, whether that curve's length
  equals the location line, Revit's `Length` or its `Span`, how many such
  lines are not level, and, where a probe prints the cut box's run, whether
  `Length` and `Span` equal that run instead of the line, with each distance
  counted by decade. Counts only, in `beam lines:` summary lines. The
  reader is unchanged.

- **The mesh body scorer takes an open body's volume about a point its own
  mesh does not move.** `mesh_bodies_vs_ifc.py` took each body's volume about
  its own vertex centre, which points added on the same surface of an open
  body move, so a mesh that only gained points on its own surface read a
  different volume. Both volumes are now taken about the centre of Revit's
  vertices: Revit's reads as before and a closed body's does not change.
  Measured on one export of `main` of the 27 public models with a Revit export
  (12 BIM4LCA, 15 Autodesk 2024 samples), old scorer against new, 27,064
  bodies: within 1% of Revit's volume 22,687 against 22,852, within 0.01%
  15,941 against 16,171, the distance columns unchanged; 16 class rows move,
  none down.

- **The mesh body scorer tests every vertex of a scored body and scores a large class's 300 bodies by the smallest CRC-32 of their Tag.** `mesh_bodies_vs_ifc.py` tested at most 400 vertices of each body against the other body's surface and scored a class of more than 300 bodies on an even stride by Tag. A body whose untested vertex failed a column passed, the columns moved when a mesh only gained vertices, and one body added to a class moved every chosen body after it in or out. Now every distinct vertex is tested and a class over 300 scores the 300 whose Tag has the smallest CRC-32 (`class_sample`), so one body more or less moves at most one other. Measured on the 27 public models with a Revit export (12 BIM4LCA, 15 Autodesk 2024 samples) on one export of `main`, old scorer against new: 24,439 against 27,178 bodies scored (the capped classes score up to 300 now, not about half), within 1% of Revit's volume 82.5% against 83.2%, within 0.001 ft 72.2% against 72.6%, within 0.01 ft 93.7% against 93.3%, Revit's body within 0.001 ft of ours 85.6% against 85.7%. Seven class rows count fewer bodies (the largest drops: cable carrier fittings 0.01 ft 117 to 93 of 342, flow terminals 290 to 267), the farthest body of 7 models moves by more than 0.001 ft (the office with terrain 0.081 to 0.126 ft), and earlier figures quoted here were measured with the old sampling.

- **A door's saved mesh, tried for its `OverallHeight`.** Where
  no cut loop gives a door's size, the height of its saved mesh is Revit's
  `OverallHeight` on the 65 doors of the BIM4LCA timber office at permit whose
  written height is 15 or 45 mm over it, and a rule that takes it makes those 65
  equal. It also turns the one door of RE1 Architecture's export that it reaches,
  equal before, 1.9 mm short, and the housing exercises it on no door, so nothing
  ships. `tools/re/door_window_mesh_extents_vs_ifc.py` reads, for each door and
  window, the size written and the mesh's extents against Revit's.

- **The research form reader rebuilds a blend of two straight-edged outlines
  from its records.** `FormDocument::blend` reads a `BlendElem`: its two
  sketches (`m_sketchIds`), their planes and the two offsets (`Double`
  parameters -1001804 and -1001805), and gives each section's vertices in the
  family's coordinates, the solid's exact volume (each corner runs straight
  to its counterpart, so Simpson's rule is exact) and its bounding box. On
  the five blends of two Revit 2020 families (one column family, four in a
  DynamoRevit test family) the volume agrees with the saved mesh to 3e-15 of
  it, the bounding box exactly, and every corner lies on a saved mesh vertex.
  Not read: arcs in a section, holes, sections of different vertex counts or
  not in parallel planes, a swept blend, and loops that start at different
  vertices.

- **Why saved pipe fittings measure 1.2 times Revit's volume.**
  Revit's export of a pipe elbow is a polyhedron of 6, 8 or 10 sides round
  the pipe and two segments along its bend, inscribed in the surface: 16 to
  26% short of the true torus, which rvt-open's mesh reaches to within 1 to 2%.
  The closet bends' wrong volumes (0.28 to 2.59, one negative) were the
  scorer's, which took a mesh with cracks between its faces about the file's
  origin; `mesh_bodies_vs_ifc.py` now takes it about the body's centre (the
  three RE1 Mechanical bends: 1.1431 each) and counts the bodies whose Revit
  vertices all lie on the mesh.

- **A scorer for where a GLB draws doors, windows and light fixtures
  see-through.** `tools/re/glb_see_through_vs_ifc.py`, run by
  `measure-reference-models.sh` on every model with a Revit export, sets each
  element's see-through area in an rvt-gltf GLB beside the area Revit's own
  IFC export styles see-through, checks that an element Revit draws opaque
  has nothing see-through, that each see-through part's material is a style
  Revit gives the element, and that every node of such an element carries its
  one identity. It reads instanced and per-element GLBs alike and counts
  triangles only. Measured on `main` over 18 public 2024 models with Revit's
  exports (12 BIM4LCA, DACH, three Snowdon Towers files, the rac and rme
  advanced samples): see-through area within 10% of Revit's on 1,488 of
  1,488 windows, 390 of 432 doors and 995 of 1,165 light fixtures; nothing
  see-through on all 1,613 elements Revit draws opaque; every see-through
  part material a style Revit gives the element. No export changes.

- **Revit 2027's `rac_basic` names another Level for 21 of its 144 mullions
  than its 2025 and 2026 saves do, and nothing else of them differs.**
  The records' boxes, their host walls (whose own records name the
  same Levels on all three saves) and the rest of their reference lists are
  equal, so the difference is in the files, which the 2027 save sets to the
  host's Level where the others name Level 1. The exports hold every member
  in the same storey on all three saves, and `LevelElementId` is the one Level or
  storey value that differs, as the records do. The other difference listed, a curtain
  wall of `rac_advanced` whose `Qto_CurtainWallQuantities.Length` the 2027
  save lacked, does not reproduce on `main`: 34 of 34 curtain walls have it,
  equal, on the 2025, 2026 and 2027 saves. No export changes.

- **`tools/re/port_places_vs_ifc.py` counts each of Revit's connectors once
  where its export writes a port name several times.** Revit's export can
  write one connector two or more times under the same name at the same
  place, and two of the scorer's groups (ports joined to a segment, ports
  no segment joins) counted each copy. They now count by name, ElementId and
  connector index, and a line before them says how many names repeat and how
  many extra ports that makes. The line on Revit's own joins still counts
  each connection.

- **Revit's body keeps a profile wall's top line on to the wall's end, measured
  at its stub ends.** On the BIM4LCA office's two files the
  highest point of Revit's body at the end of the 10 stubs of 9 walls is the
  top edge of the wall's sketch loop carried on to the end, to 0.0001 ft, and
  rvt-open's is Revit's to 0.0000 ft (rule); on 4 stub ends of 3 walls of
  Snowdon Towers Architectural, checked against Revit's own export locally, the
  same. No byte of the file states the rule: its inputs are the sketch's lines
  and the record's box. The report names what no file with a Revit export can
  test (a stretch longer than the wall is thick, an arc, an angled wall).

- **Nothing in Revit's own bodies or in the saved graphics tells which walls and
  mullions Revit leaves quantities off.** On the BIM4LCA
  office's two files Revit writes a `NetVolume` alone on 28 of 607 walls as
  built (24 of 589 at permit), and the body Revit draws a wall with does not
  separate them from the walls with the full set: 304 of the 331 walls with a
  face-set body have it, and so do 275 of the 276 extrusions. The saved graphics
  of the 10,003 curtain mullions flag no primitive hidden or filtered, so they
  say nothing of the end faces Revit's `NetSurfaceArea` leaves out. For columns
  Revit's body and its quantity set agree on every column, which is
  read from Revit's side. The report names what stays unmeasured; nothing
  rvt-open writes changes.

- **The 2018 `rac_basic` sample's rooms are paired by GlobalId with a public
  Revit 2018 export of it** (measurement only): a forum user's export,
  pinned by sha256 and byte count in `research/rac-basic-2018-export.tsv`, is
  fetched for a run by `tools/ci/fetch-rac-basic-2018-export.sh` and never
  stored, and `tools/ci/measure-reference-models.sh` scores the sample's
  export against it with `tools/re/spaces_by_globalid_vs_ifc.py`, counts
  only: all 14 of rvt-open's `IfcSpace` are among Revit's 17 (14 rooms
  and 3 MEP Spaces).

- **The mesh body scorer counts a ramp flight once, and the ramp flights of the public samples read their volume.** `mesh_bodies_vs_ifc.py` meshed the parts of every element that carries a Tag and joined the meshes of elements with the same Tag. Revit's export writes a ramp as an `IfcRamp` that aggregates an `IfcRampFlight`, both with the ramp's id as Tag, so the flight's one body was meshed under each and Revit's volume read twice what it holds: every ramp flight of the BIM4LCA housing and office scored 0.5000 (the housing's 0.5038) with its vertices within 0.0066 ft, and the shell reading blamed Revit's export for writing faces twice. A part already taken for a Tag is not taken again. Measured on the BIM4LCA housing with terrain (concrete and timber) and the office with terrain, before and after: the ramp flights read 1.0000 on the office's five (the ruled flight with a Hermite spline profile, 2,916.097 and 2,916.085 ft³, among them) and 1.0041 on the housing's (a prism of 174.9365 and 174.9354 ft³; the 0.4% is its two railings), the shell readings that called a body doubled fall from 4 to 0 on the office and from 1 to 0 on the housing, and no other line of the three outputs changes. An integration test on the office with terrain and on the office's timber version holds the volume of every ramp, and of the two monolithic stair runs, within 0.01% of the one body Revit's export writes. The timber office's as built model and Revit's export of it join the fetched samples.

- **The first measurement of the shipped rules on a second project, the
  BIM4LCA housing.** Of the 15 census lines the pre-registration
  reads, 5 hold on the housing where they are exercised, 9 do not and 1 is not
  exercised; on the concrete office the rules were developed on 13 hold and 2
  do not. Every wrong mullion value on the housing is one type, 0.005429 ft²
  above Revit's whatever its ends. rvt-open writes 24 wrong `NetSurfaceArea`
  values on the timber office at permit, a file it had not been measured on;
  its repair follows. The roof and duct scorers misread a project that Revit's
  export rotates and are repaired. Nothing rvt-open writes changes.

- **The mesh body scorer reads a round section's volume and the faces Revit's
  export writes twice.** `mesh_bodies_vs_ifc.py` read a volume
  ratio outside 1% as a difference where none is: Revit's export draws a round
  section as a polygon inscribed in the circle a saved mesh draws with more
  segments (a ratio of 1.1989 for a hexagon on the BIM4LCA housing's 30 mm rails,
  1.60 for the quadrilateral on the office's `KAI-3` posts, 0.9643 where rvt-open's
  circle has the fewer segments), and it writes some bodies with every face
  twice in the same winding, so that their volume is twice the body's (the roofs
  and ramp flights that read exactly 0.5000). A body outside 1% is now read
  shell by shell (`volume_readings.py`): a shell is `explained` only where
  Revit's end faces are polygons inscribed in rvt-open's circle (to 0.001 ft) and
  its volume ratio is their area ratio, and `doubled` only where its volume is
  rvt-open's once Revit's repeated triangles count once and every vertex of each
  lies within 0.01 ft of the other's surface; every other difference stays
  `other`. The class table is unchanged; a `shell readings:` line and `reading`
  rows follow it. On the BIM4LCA files, all 12 and 16 outlying railings of the
  housing, the office's `KAI-3` and `KAI-5` railings and every roof and ramp
  flight at 0.5000 or 0.5010 are explained; the housing's ramp flight, the
  doors with a shell Revit's export lacks and the walls stay `other`.

- **A sloped roof's volume in Revit's export is its saved mesh's times the cosine
  of its slope.** The 0.2% by which the BIM4LCA housing's roof
  1627602 read over Revit's is not a face or a shell: its surface and Revit's coincide
  to 7e-5 ft, and Revit's export writes the roof type's layers (24 and 10 mm) along the
  vertical where the saved mesh has them perpendicular to the slope (34.0000 mm),
  so its body is thinner by the cosine of the slope, 3.6436 degrees. The same holds
  on the 7 sloped roofs of Snowdon Towers Architectural (0.99939, the cosine of 2
  degrees) and the 3 flat ones match to 1e-6. Nothing in the reader changes.

- **The research form reader opens standalone families of Revit 2014.**
  `native_form_geometry::open` took releases 2015 to 2027 only; it now takes
  2014 to 2027 (`FAMILY_RELEASES`). On the three Revit 2014 families of
  DynamoRevit's test suite every plain group frames and the 12 extrusions
  they hold all rebuild. Revit 2013 stays refused: its schema does not parse
  within the field budget. The project readers keep `NATIVE_RELEASES`.

- **Measure scores the BIM4LCA terrain office, in concrete and in timber,
  against Revit's exports of them.** `-f nordic=true` now reads the two
  files at building permit and their IFC4 exports by byte range, beside the
  concrete office.

- **A tube beam's six base quantities are not its saved mesh's.**
  On the BIM4LCA office as built, the saved mesh of each of the 8
  hollow tube beams gives `CrossSectionArea`, `OuterSurfaceArea`,
  `GrossSurfaceArea`, `NetSurfaceArea`, `GrossVolume` and `NetVolume` within a
  relative 1.1e-4 to 4.4e-4 of Revit's export, short every time by the chords
  of its rounded corners, where the census reads equal within 1e-5: all 48
  values would read different, so none is written. The profile Revit's export
  draws (two rounded rectangles) and the length give all six within the
  tolerance, so they arrive with the tube's body. A probe,
  `probe_beam_tube_quantities`, prints what each beam's mesh gives.

- **Views, sheets and placed viewports as a catalog** (research, behind
  `unstable-research`): `rvt::research::views::read` and the `rvt-views` CLI,
  which builds only with that feature, list every view's kind, name, scale,
  plane and 3D camera, every sheet's number and title-block fields, and every
  viewport's sheet, view, offset and box centre. The centre rule was measured
  on one viewport against the Revit API; a turned viewport, an uncropped
  view and a view title's printed position are not read.

- **The wall-end rule's unexercised paths are stated, with what each export
  reaches.** now has a section for the paths no model
  exercised before.
  - A joined wall drawn as a solid is counted, as `joined_wall_not_read`.
    Depending on the order of the record's list, it lands in
    `exported.wall_end_refusals` (and the decisions log) or in
    `exported.wall_end_reads_unmarked`.
  - A wall in the way that the rule does not read is still found by
    nothing, and the end would be drawn through it.
  - `base_cut_lost_on_extended_plan` and `finish_wall_ends` are reachable
    and have no instance.

  On the 111 exports of Measure run 42567326561 (`main` at `83417fde`):
  - 15 of the 93 openly licensed exports are Revit 2024 saves, the only
    release the rule reads;
  - the rule draws, keeps or counts an end on 3 of them: the BIM4LCA
    office's two files and Snowdon Towers Architectural;
  - `joined_wall_not_read` and `base_cut_lost_on_extended_plan` appear on
    none;
  - all 8 walls whose end is drawn have their base cut, so
    `finish_wall_ends` makes nothing.

  No synthetic fixture can reach the pass: it reads Revit 2024 element
  records that `gen-fixture` does not write. `docs/export-diagnostics.md`
  now says which joined walls `joined_wall_not_read` covers, and that the
  decisions log leaves out the unmarked reads.

- **Revit keeps a wall's own height over the part of its plan outside the
  floors that cut it on 191 of 225 pieces of five buildings, and cuts it on
  5; nothing that rests on more than one wall separates them.**
  `tools/re/wall_outside_floor_vs_ifc.py` reads Revit's own bodies
  for those pieces. The stub of the BIM4LCA office's wall 3004978 as built,
  which leaves at its full height, is the one piece of them under
  0.05 ft² and inside other walls: Revit's roof leaves the same stub
  uncovered, the wall's Axis starts at the roof's edge, and Revit cuts the
  stub with the rest of the wall. Three readings fit it, and each holds one
  wall.

## [0.1.0] — 2026-11-02

The first release of rvt-open: command-line tools, a Rust library, Python
bindings and a WebAssembly package that read Autodesk Revit project, family
and template files (.rvt, .rfa, .rte, .rft) without Revit and export them to
IFCX, IFC4, ThatOpen Fragments, OpenUSD, glTF, plan SVG and CSV schedules.
CLI archives for Linux (x86_64, arm64), macOS (Apple silicon, Intel) and
Windows (x86_64) and the browser package `rvt-open-wasm-v0.1.0.tar.gz`, each
with `SHA256SUMS` and a build provenance attestation.

### Added

- **A read-and-convert WebAssembly package.** `rvt-wasm` adds
  `convert_ifc`, `convert_ifcx`, `convert_frag`, `convert_usda`,
  `convert_usdc`, `convert_glb`, `schedules_csv`, `elements_json`,
  `diagnostics_json`, `info` and `convert_all` (one open, every output, a
  `progress(step, of, label)` callback), through `rvt::convert`, the pipeline
  `rvt-ifc`, `rvt-elements` and `rvt-info --json` now share.

### Reader and exporter updates

These updates write much more of what Revit's own IFC4 export writes, each value
where the model's records show what Revit writes, and leaves a value out
where Revit's own exporters disagree on it.

Base quantities Revit computes from its joined geometry are written where
the records decide them:
- walls' side areas, volumes and `Height`, and the `GrossFootprintArea` of a
  wall nothing joins to or cuts;
- the areas and volumes of box-drawn columns nothing cuts or crosses;
- floors' `NetVolume` and flat roofs' slab quantities where nothing cuts
  them, and ceilings' `GrossArea`;
- spaces' `NetVolume` where the room's solid is a prism of its outline;
- curtain mullions' `NetSurfaceArea` where their wall's mullions say which
  ends Revit keeps.

A floor's and a covering's `Width` are left out: Revit 2024's exporter writes
them, later ones do not.

These property values are written:
- unrotated beams' `Roll`, level beams' `Slope` and the `Span` of beams drawn
  along their location line (a rotated beam gets no `Roll`, a sloped one no
  `Slope`);
- storeys' `Reference` and `EntranceLevel`;
- structural columns' and framing's `LoadBearing`;
- type objects' common sets, without `IsExternal`, which Revit's newer
  exporters leave out;
- a stair's `TreadLengthAtInnerSide`, and with `--revit-set-placement` its
  flights' `Pset_StairFlightCommon`, measured on 14 and 5 stairs;
- curtain members' `IsExternal` by their curtain wall's value. Exterior
  members' values are checked against the source of Revit's IFC exporter only, since no
  newer exporter's model has an exterior curtain wall.

A pipe's `InvertElevation` is now its height above the model's zero, as
Revit's export writes it.

On the BIM4LCA office as built, counting the objects rvt-open writes:
- 29,262 of the 39,388 base quantities Revit's export writes are equal;
- with `--revit-set-placement`, 45,235 of the 45,525 property values are
  equal;
- 1 differs in each.

What the census counts apart is not in those totals:
- values Revit's export gets wrong (10,390 quantities as built: mullions'
  `CrossSectionArea`, door openings' `Width` and `Height`, floors'
  `Perimeter`);
- openings rvt-open does not write;
- the values the project's own property-set file places;
- the curtain members' values the exporter took from its cache.

No quantity is written that Revit's IFC4 exports leave out. rvt-open writes 10
property values Revit's export does not as built and 14 at permit:
- 9 and 8 on openings and, at permit, 5 on one column, all on elements
  Revit's export does not hold;
- one on a fixture Revit's export writes as another class.

`docs/release-1.0-criteria.md`, W7, has the details.

Native records are read on Revit 2015 to 2022 too: each element's saved
parameters, experimentally, and the phase order, measured against the same
projects saved by Revit 2023. Records that need the extensible-storage
catalogue before Revit 2021, and 2015 to 2017 `VarSketch` records, are
refused. On Revit 2015 to 2023, experimentally, walls' `IsExternal` and
`ExtendToStructure` and structural columns' and framing's `IsExternal` are
written. They are measured against:
- the same projects' later copies;
- modelo_bim's Revit IFC4 export;
- Revit 2015's IFC2X3 export of BIMcollab's example, passed through an
  optimizer and counted apart.

`ExtendToStructure`'s joined value is measured against an export only on
Revit 2024 and 2025.

A model with a partition over 512 MiB no longer loses every value the native
records give. Those readers read under the file's own limits, and name a
partition over the limit. That is not yet measured on a model over
the limits.

Python and the browser viewer draw the doors and windows of Revit 2023 to
2027 files from Revit's saved meshes where the whole mesh decodes, as
`rvt-ifc` already does. A wall's top is cut at the floor that covers its
whole plan. A wall a floor covers only in part keeps its full height where
Revit steps its top: 29 office walls as built and 26 at permit.

Exports of Revit 2015 to 2023 files take longer. The time comes with the
native records now read on those releases, and is not yet broken down by
stage. Timed on one runner against the previous version,
on Autodesk's sample projects:
- 2015 to 2022 projects take 2.1 to 3.9 times as long, 0.9 s to 5.6 s more
  each (2.8 to 3.4 times over each release's samples together);
- 2023 projects take 1.6 to 2.4 times as long;
- peak memory is up to 19% higher.

Revit 2024 to 2027 exports take as long as before in total per release,
within 4%. Single files take 0.93 to 1.15 times as long, and small ones about
0.1 s more.

The public API that nothing used is removed, and other public types change;
"Upgrading" lists each.

#### Upgrading

- Rust code that names a removed public item stops compiling. "Removed"
  below lists each one and what to use instead. `rvt::capability`'s
  relation-domain types and `ifc::NotYetImplemented` are gone.
- `FieldType::ElementIdRef` has no `sub`, and `referenced_tag` no longer keeps
  bit 15.
- Code that builds an `IfcModel` with a struct literal adds
  `storey_properties` and `type_entity_sets` (`Default::default()`), and
  `PropertySet::storey_sets_for` takes the storey properties.
- `rvt-capabilities --json` writes `schema_version` 2, without the
  `relation_domains` section. `rvt-schema --json` writes no `sub` on an
  `ElementIdRef` field. The diagnostics' `parameter_value_count` counts the
  values on type objects too.
- Python's `write_ifc()` and `rvt_to_ifc()` draw doors and windows from their
  saved meshes. Pass `saved_meshes=False` for their boxes, as before.
- The viewer draws them from saved meshes too, with a File status option.
  `?savedMeshes=0` starts it off, and `openRvtBytesWithDiagnosticsModeAndOpenLimits`
  takes `savedMeshes`.
- The native-record readers read partitions under the file's own stream
  limit (no fixed size cap by default), where they had a separate 512 MiB
  cap before.
- A pipe on a raised storey gets a different `InvertElevation`: its height
  above the model's zero, not above its storey.
- An export no longer writes a floor's or a covering's
  `Qto_*BaseQuantities.Width`, which Revit's exporters disagree on.
- Exports of Revit 2015 to 2023 files take 1.6 to 3.9 times as long, 0.9 s
  to 5.6 s more on Autodesk's sample projects, with up to 19% more peak
  memory.

#### Added

- **Unrotated beams' `Pset_BeamCommon.Roll` (W7).** Revit's export
  writes a beam's Cross-Section Rotation, in radians, as its `Roll`. A
  beam's native record holds it in the `m_rotation` of its
  `FamInstCurveDriver`. rvt-open reads it and writes `Roll` 0 for the beams it
  writes an extrusion length for whose rotation is exactly 0: on the BIM4LCA
  office, 8 of 8 beams as built and at building permit, each Revit's value. A
  rotated beam gets none, as no measured beam is rotated.

- **Level beams' `Pset_BeamCommon.Slope` (W7).** For a beam it exports as an
  extrusion, Revit's export takes the slope from a parameter named `Slope`,
  then from the extrusion's own slope, and otherwise as the angle between the
  beam's location line and the horizontal, 0 for a line in the plan. rvt-open
  writes 0 on the beams it writes an extrusion length for whose location line
  stays in the plan: on the BIM4LCA office, 8 of 8 beams as built and at
  building permit, each Revit's value. A sloped beam gets none, as the
  extrusion's slope it would take is not measured.

- **Beams' `Pset_BeamCommon.Span` (W7).** Where it draws a beam as an
  extrusion and no parameter gives the span, Revit's export writes the
  extrusion's length as the beam's `Span`, the length its
  `Qto_BeamBaseQuantities.Length` holds. rvt-open writes it for the beams it
  writes that length for, those drawn along their location line: on
  the BIM4LCA office, 8 of 8 beams as built and at building permit, each
  Revit's value.

- **Ceilings' `GrossArea`.** Revit's export writes a
  compound ceiling's `Qto_CoveringBaseQuantities.GrossArea` as the area of
  the profile its sketch gives, less the cut where Revit cuts it, and a cut
  shows in the ceiling's native record as a `CutPairGStep`. A ceiling drawn
  as one extrusion of its sketch whose record holds none carries that area,
  its holes taken off: 57 of the 90 values Revit's export writes on the
  BIM4LCA office as built and 45 of 75 at building permit, none different.
  The area of a ceiling in pieces (Revit's export gives one piece's), of a
  cut one and of the office's roofing coverings, ventilation units drawn as
  boxes, is not written.

- **A box-drawn column's areas and volumes.** A column
  rvt-open draws as its record's box, whose type is a plain rectangle (its
  length parameters are exactly `b` and `h`, or `b` alone, the box's sides),
  carries the box's `CrossSectionArea`, `OuterSurfaceArea`, `GrossVolume` and
  `NetVolume` when its pair steps are all read and every slab they name lies
  wholly above or below it, with no wall or covering cutting it, whether or
  not a clean pair joins it. On the BIM4LCA office (Revit 2024, the one
  building measured), Revit's export draws a column as a cut mesh, whose
  quantities are not the box's, exactly where a slab its cut pair names lies
  across an end of it; a round column's type holds a `Diameter` and gets
  none. They are Revit's on all 199 such columns of the office as built and
  265 at building permit, none different and none that Revit's export
  leaves out: the office goes from 28,329 to 29,125 of the 39,388 quantities equal
  as built. A joined column's `Length`, the
  round column and the 18 meshed columns stay unwritten.

- **Curtain mullions' and panels' `IsExternal` by their curtain wall's value
  (W7).** Revit's `IsElementExternal` gives a family instance
  with no parameter and no type Function its host's value, which exporters
  from IFC_v24.2.20 on give a curtain wall's members; the exporter that made
  the BIM4LCA office's exports caches types instead and is counted
  apart. rvt-open writes each member's curtain wall's value, and none on the
  member types: 10,262 values on the office as built, 10,299 at permit and
  12 on RE1 Architecture, whose 12 members are equal to its export's (0 of 12
  before). Only those three exports change. The exterior members' values are
  checked against the source of Revit's IFC exporter only: no model of a newer exporter has
  an exterior curtain wall.

- **Floors' `NetVolume`.** Revit's export writes a floor's
  `Qto_SlabBaseQuantities.NetVolume` as the volume of its solid: its
  `GrossArea` times the total thickness of its type's layers, flat or
  sloped, unless something cuts it. A floor whose native record holds
  neither a `CutPairGStep` nor a `WallCutoutGStep` carries that. On the
  BIM4LCA office that is 31 of the 63 `NetVolume` values Revit's export
  writes, as built and at building permit, none different and none that
  Revit's export leaves out. The volumes of the stair landings Revit draws
  as a mesh and of the roofs written as slabs are not written.

- **Curtain mullions' `NetSurfaceArea`.** Revit's export
  sums the faces of a mullion's Revit solid, so an end face is not counted
  where the mullion meets its own continuation end to end, nor where it stops
  inside a crossing mullion, and is counted where it butts against a crossing
  mullion's side face. rvt-open's boxes of a curtain wall's mullions are those
  solids, so it reads which ends are kept from where they meet and writes
  `Qto_MemberBaseQuantities.NetSurfaceArea` as the section's perimeter times
  the length plus that many of the section's areas, on the mullions drawn as
  an extrusion of their section. On the BIM4LCA office that is 6,606
  of 10,003 mullions as built and 6,636 of 10,031 at building permit, each
  Revit's value. Left out are the mullions with an end that meets a mullion
  lying over another, an oblique one, a crossing one that holds the end off
  its axis and faces, one shorter than its section or one left out for
  these reasons, and every mullion on a curved or edited curtain wall.

- **Saved parameters and the phase order are read on Revit 2015 to 2022.** `rvt-elements` and Python's `decoded_elements` list
  each element's saved parameters by name on those releases, experimentally,
  and `rvt-ifc --revit-property-sets` writes them. Against the same project's
  Revit 2023 copy, 932,645 parameters of Autodesk's sample projects read by
  name and value are equal and 243 differ, over 23 projects, each an edit
  between the saves. `native_element::decode_base` took `Identifier` for
  Revit 2024's 8-byte `m_id64` and refused every Element base of 2015 to
  2023, so the project's phase order was not read on Revit 2023 either; it
  takes the 4-byte `m_id` too, and the order reads on all 33 sample projects
  of 2015 to 2023 with no element left out of the last phase, so no export
  changes. A record that needs the extensible-storage catalogue before Revit
  2021, or a 2015 to 2017 `VarSketch` record, is refused, and every other
  native reader (types, stairs, symbol cuts, mullion hosts, ports, saved
  meshes) stays on 2023 to 2027. BIMcollab's 16 footings name no Level, so
  they need another rule.

- **Flat roofs' slab quantities.** Revit's export writes a
  flat roof as a slab, and gives it `Qto_SlabBaseQuantities`: its `GrossArea`
  (its sketch's profile's area), its `Depth` (the layers' total, however
  many there are) and `GrossVolume` (the area times that depth), and its
  `NetVolume` where its record holds no cutting step. rvt-open writes them on
  all 10 of the BIM4LCA office's flat roofs, as built and at building
  permit, none different and none that Revit's export leaves out; the roof a
  hatch cuts keeps Revit's smaller `NetVolume` unwritten, and a roof's
  `Width` (its profile's extent) stays unwritten. A level floor of several
  layers gets no `Depth` or `GrossVolume`: the office's export (Revit
  24.0.5) gives it its last layer's thickness, but Revit 26.4's export of
  the held-out Revit 2026 house writes another value on 2 such slabs, so
  rvt-open leaves it out.

- **Spaces' `NetVolume`.** Revit's export writes a space's
  `Qto_SpaceBaseQuantities.NetVolume` as the volume of the room's closed
  shell. Where the room's stored solid is a prism of its outline, every
  vertical face running from the floor of its record box to the ceiling and
  no face slanted, that volume is the outline's area, its holes taken off,
  times the box's height, and rvt-open writes it. On the BIM4LCA office that
  is 167 of the 278 values Revit's export writes as built and 178 at
  building permit, and both rooms of each of six of the R2025 sample models
  with rooms, none different and none that Revit's export leaves out. The
  volume of a room whose ceiling steps (54 as built), of the mapped
  accessibility volumes and of the rooms whose outline does not close is not
  written; nor is `GrossVolume`, which Revit's export writes on 88 of the
  167 prisms only and which nothing in the file tells from the 79 it leaves
  out.

- **A stair's `TreadLengthAtInnerSide` and flight set (W7).**
  Revit's export writes on each `IfcStair` a `Pset_StairCommon.
  TreadLengthAtInnerSide` and, by the exporter's matching of a set to an entity
  by the start of its name, a `Pset_StairFlightCommon` holding the sums of its
  flights' risers and treads and their common riser height, tread length,
  nosing length and tread lengths at offset and at the inner side. rvt-open
  writes the first always (the stair's tread depth, as a flight's) and the
  second with `rvt-ifc --revit-set-placement`: 111 values on each of the
  BIM4LCA office's two files (14 stairs; the spiral stair's tread count is
  not read) and 8 on each R2025 stair model, 7 on the spiral one, all equal
  to Revit's export's, none different. No other model's export changes. The
  mechanism in the exporter that fills the container's flight set is not read:
  the rule is measured on 14 and 5 stairs of one to three flights.

- **Storeys' `Pset_BuildingStoreyCommon.EntranceLevel` (W7).**
  Revit's IFC exporter's definition of the set gives `EntranceLevel` no calculator, so
  Revit's export reads a yes/no parameter named
  `Pset_BuildingStoreyCommon.EntranceLevel`, then `EntranceLevel`, on the
  Level. rvt-open writes the value the Level's own record holds, where it holds
  one: on the BIM4LCA office, as built and at building permit, 9 storeys (the
  Level_01 yes, 8 more no) and none for Sea Level, which holds no value, each
  Revit's. A file whose Levels declare no such parameter, as the R2025
  models', gets none.

- **Storeys' `Pset_BuildingStoreyCommon.Reference` (W7).** Revit's
  export writes the name of a storey's Level type as its `Reference`. A
  Level's native record names its type in `m_attrId`, and the type's record
  holds the name: `Korkomerkintä` on each of the BIM4LCA office's 10 Levels,
  as built and at building permit, and `Level 1` on the R2025 models'. rvt-open
  writes it on each storey, 20 on the office and 110 on the R2025 models, each
  Revit's value. `IfcModel` gains `storey_properties`, by storey index, and
  `PropertySet::storey_sets_for` takes it.

- **`LoadBearing` on structural columns and framing.**
  Revit's exporter calls a structural column or structural framing element
  load bearing by its category alone. rvt-open now writes that `LoadBearing`
  in its common property set on every release, unless a parameter named for
  it says otherwise, and on Revit 2015 to 2023, experimentally, the
  element's `IsExternal`, not external, as the calculation's last step gives
  it. Against Revit's exports: BIMcollab's Revit 2015 example 91 of 91 beams
  and 15 of 15 columns for each property, and modelo_bim (a Revit 2023 file,
  Revit 26.2's exporter) 8 of 8 beams and columns for `IsExternal` and 9 of 9
  for `LoadBearing` (the ninth on the type objects); on the
  BIM4LCA office as built one column with no such parameter gains Revit's
  value. None different, and no new value that Revit's export leaves out.

- **Type objects' common property sets (W7).** Revit's IFC4
  export gives each type object the common set of its entity, with the
  properties its entries give the type itself. rvt-open now writes them: the
  type's Fire Rating, `LoadBearing` for the structural column and
  framing categories, and a stair type's and flight type's dimensions (a
  stair type's `NosingLength`, `NumberOfRiser` and `NumberOfTreads` at 0, in
  `Pset_StairFlightCommon` too with `--revit-set-placement`). These are equal
  to Revit's export on 34 of the 182 values it writes on the BIM4LCA office's
  type objects as built (29 of 154 at permit), on 34 on the R2025 models and
  on modelo_bim's column and beam types, none different and none that Revit's
  export leaves out. No type object gets `IsExternal`: the office's and the
  R2025 models' exporters write it, Revit's newer ones (the held-out models',
  RE1 Architecture's) do not, and nothing in a file says which exporter will
  read it. `IfcModel` gains `type_entity_sets`, by type and type entity,
  which the export adds to the type object's `HasPropertySets` (code that
  builds an `IfcModel` with a struct literal adds
  `type_entity_sets: Default::default()`), and the diagnostics'
  `parameter_value_count` counts a type object's `Pset_` values. Core
  Interior's `IFCPROPERTYSET` count goes from 6,508 to 6,510.

- **More roof-joined walls' side areas and volumes.** The
  longest vertical face of Revit's solid for a plain wall is as long as the
  centreline cut back where the wall meets the walls joined at its ends,
  which rvt-open reads wherever both ends agree with the record's join reaches.
  A wall joined to roofs, floors or footings that lie clear of it, whose
  body is its record's box, now carries `GrossSideArea`, `NetSideArea`,
  `GrossVolume` and `NetVolume` when that length is its box's long side, not
  only when the record confirms its `Length`. They are Revit's on all 29 such
  walls of the BIM4LCA office as built and 36 at building permit, none
  different and none that Revit's export leaves out: the office goes from
  28,162 to 28,278 of the 39,388 quantities equal as built.

- **A roof-joined wall's side areas and volumes.** A wall
  joined to roofs, floors or footings that rvt-open draws as plain extrusions
  lying wholly above its top or wholly below its base (after the top cut at
  the floor that covers it), with its length confirmed by its record
  (the curve cut back at its joins as long as the curve), and no step in its
  record but those and a clean join, carries the same `GrossSideArea`,
  `NetSideArea`, `GrossVolume` and `NetVolume` as a wall nothing joins to or
  cuts. They are Revit's on all 18 such walls of the BIM4LCA office as built
  and 22 at building permit (2 of each cut at a floor), none different and
  none that Revit's export leaves out: the office goes from 27,948 to 28,020
  of the 39,721 quantities equal as built and from 27,878 to 27,966 at
  permit. A wall a floor passes through, one cut
  by a pair or a cutout, or one joined to a sloped roof (the R2025 models')
  stays unwritten.

- **A wall's side areas and volumes.** A wall whose native
  record holds no step that cuts, embeds or sweeps it and whose body is its
  record's box cut back at its joins, a rectangle, carries
  `Qto_WallBaseQuantities.GrossSideArea`, `NetSideArea`, `GrossVolume` and
  `NetVolume`, as Revit's IFC exporter's `CreateWallBaseQuantities` works them out of
  the wall's solid: the longer side's area, the rectangle times the height,
  and the wall type's width times the side area. They are Revit's on all 49
  of the BIM4LCA office's such walls as built, 48 at building permit and 91
  of the R2025 sample models' walls, none different and none that Revit's export
  leaves out; the office as built goes from 27,752 to 27,948 of the 39,721
  quantities equal, at permit from 27,686 to 27,878 and the R2025 models
  from 411 to 775. Revit writes the four on
  exactly the walls it writes a `Height` on, and a `NetVolume` on the rest;
  the walls with a top join, openings, cut pairs, embedded walls or sweeps
  stay unwritten.

- **Walls' `Pset_WallCommon.ExtendToStructure` on Revit 2015 to 2023,
  experimentally.** Whether a wall's top is joined to a roof
  or floor is read from its native record (a `JoinToRoofGStep` with
  `m_baseOrTop` 1), as on Revit 2024 and 2025. Against the same project
  saved by a later release it is equal on all 1,983 walls both files hold,
  over 24 pairs of Autodesk's sample projects of 2015 to 2022 and their 2023
  copies, with both values present (124 of the 2015 `rac_advanced`'s 180 walls
  are joined). Revit's own exports agree on the 114 walls of BIMcollab's
  Revit 2015 example and the 4 of modelo_bim, which are all not joined; the
  joined value is measured against an export only on 2024 and 2025. A wall's
  height, top cut and side quantities are still read from 2024 on.

- **A wall's `GrossFootprintArea`.** A wall nothing joins
  to or cuts, whose body is its record's box cut back at its joins and that
  is more than three times as long as it is thick, carries `GrossFootprintArea`,
  its length times its width, beside the side areas and volumes it already
  gets. Revit's export writes it on the walls it draws as an extrusion, and
  it is Revit's on all 48 such walls of the BIM4LCA office as built, 47 at
  building permit and 91 of the R2025 models', none different and none that
  Revit's export leaves out (the one wall as long as it is thick, which it
  gives none, is not written): the office goes from 28,162 to 28,210 of the
  39,388 quantities equal as built. Walls joined to roofs
  or floors get one from Revit on 78 of 85 as built and nothing in the
  record tells which, so they stay unwritten.

- **A roof-joined wall's `Height`.** A wall joined to roofs,
  floors or footings that lie clear of it, which gets `GrossSideArea`,
  `NetSideArea`, `GrossVolume` and `NetVolume` from its record's box , now also carries `Qto_WallBaseQuantities.Height`, the body's:
  Revit's export writes it on exactly those walls, and rvt-open's extrusion is
  as tall as Revit's solid on every one. 47 more walls of the BIM4LCA
  office as built and 58 at building permit carry it, Revit's on every
  one, none different and none that Revit's export leaves out: the office
  goes from 28,278 to 28,492 of the 39,388 quantities equal as built.

- **Walls' `IsExternal` and the parameters named for a standard property
  on Revit 2015 to 2023, experimentally.** A wall's type
  Function (`BasicWallType.m_function`) is read from its native records on
  those releases, and the project and shared parameters named `IsExternal`,
  `<set>.IsExternal` or for a property of one of IFC4's sets are read from the
  saved parameters, so a wall's `IsExternal` and those properties are written
  as on 2024 and 2025. The Function is equal to the same project's later
  copy on 1,982 of 1,983 walls over 24 pairs of Autodesk's samples (the other
  is an edit between the saves). Revit's own exports agree on the 114 walls of
  BIMcollab's Revit 2015 example (`IsExternal` and `LoadBearing`, which two
  parameters on its walls give) and the 4 walls of modelo_bim, a Revit 2023
  file (`IsExternal`, from the Function), none different. Doors, windows and
  slabs get none: their Function is not read on these releases.

#### Changed

- **`FieldType::ElementIdRef` is a class reference and nothing more.** A schema field's by-value reference
  is the type word `0e 00 00 00` and a `u16` naming the referenced class,
  six bytes; where its bit 15 is set the class is defined inline after it.
  The variant's `sub` read the two bytes after those six, which belong to
  whatever follows: the next field's name length on about 1,900 fields of a
  2024 to 2026 schema, the pad before an inline definition on about 240,
  and a class's GUID-list count on about 600. `sub` is gone from
  `ElementIdRef` and from `rvt-schema --json`, `referenced_tag` no longer
  keeps bit 15, and every reference to the root `ElementId` class reads as
  `ElementId`, where that used to depend on the next field.
  Code that names `sub` stops
  compiling: drop it. No export changes (every
  reference model, the R2025 models, Autodesk's samples and the family
  corpus); the walker's schema scan finds fewer low-confidence candidates,
  which the default export already left out, so the diagnostics count fewer
  suppressed ones (1,138 to 91 `HostObjAttr` on Autodesk's 2027 MEP sample,
  on 39 files in all).

- **A pipe's `InvertElevation` is the height above the model's zero, and a
  Revit 2024 vertical pipe has one (W7).** Revit's export writes the
  lower end's height in the model's frame, not above the pipe's storey: the
  BIM4LCA office's 12 vertical pipes stand on a storey 55.5 m up and carry
  55.32 m. RE1's pipes are all on the storey at zero, which hid the
  difference. rvt-open no longer takes the storey's elevation off, and a
  vertical pipe's invert, its lower end, no longer waits for an inner
  diameter that Revit 2024 pipes do not have read, so the office's 12 pipes
  as built and at building permit have Revit's value where they had none.

- **The property census counts curtain members' `IsExternal` apart, as the
  exporter's own output (W7).** The exporter that made the BIM4LCA
  office's exports gives a curtain mullion or panel its curtain wall's
  `IsExternal` and then caches each member type as not external, so every
  later wall's members of that type read false: a value the model does not
  hold, which rvt-open does not write.
  `tools/re/psets_vs_ifc.py` no longer counts those values as missing, nor
  the mullion types' own: 10,267 on the office as built (10,003 mullions,
  260 panels, 4 mullion types) and 10,304 at building permit are listed
  apart, with the other values Revit's export gets wrong. It
  counts them only where the export's own type objects hold the value, so
  RE1 Architecture's 12 members, exported by a later exporter, are still
  scored. On the office as built the census goes from 12,672 missing of
  57,773 to 2,405 of 47,506 with `--revit-set-placement`, and from 13,638
  to 3,371 without it; equal (45,045 and 44,079) and different (56) do not
  move, and no export changes.

- **The property census counts what a project's own export-time property set
  file places apart, as out of W7's scope.** `tools/re/psets_vs_ifc.py` now
  lists those values apart instead of as missing: in an IFC4 Reference View export,
  the glazing set on elements that are not doors or windows, and the space
  occupancy set. On the BIM4LCA office as built that is 1,981 values (1,907
  at permit); with `--revit-set-placement` the census's missing values go
  from 2,381 to 455 and its different ones from 56 to 1, and equal is
  unchanged on every model. No export changes.

- **`psets_vs_ifc` scores each opening against the opening it corresponds to
  (W7).** Revit's export writes several openings with one `Tag`, the
  ElementId of the element they belong to: a door drawn as an opening, filled
  by its door, and, in each further wall or door that element cuts, an
  opening with no filling that holds `Pset_OpeningElementCommon.Reference`
  and `FireExit`. Keyed by `Tag` alone, the census scored those values
  against rvt-open's filled opening, or against a curtain wall that shares the
  Tag, and listed them as missing: on the BIM4LCA office as built, 140
  `Reference` values and 31 `FireExit` values that sit on openings rvt-open
  does not write (a curtain wall's 69 cuts, 39 fire hose cabinets' and 31
  door openings' cuts in further walls). An opening is now keyed by whether
  something fills it, and the values on openings rvt-open does not write are
  counted apart, not dropped.

- **Python draws doors and windows from their saved meshes, as `rvt-ifc`
  does.** `rvt-ifc` and `rvt-gltf` draw the doors and windows
  of Revit 2023 to 2027 files from the meshes Revit saved for them, where all
  of a mesh decodes; Python's `write_ifc()` and `rvt_to_ifc()` still drew
  their bounding boxes, so the same file gave a different IFC (found checking
  the previous wheel against the CLI). They now draw the same bodies, and
  `export_diagnostics()`, `export_diagnostics_json()` and
  `rvt_to_ifc_diagnostics()` describe that export. `saved_meshes=False` on
  each keeps the boxes, as `rvt-ifc --no-saved-meshes` does; a
  `RuntimeWarning` says when the saved graphics could not be read.
  `rvt::ifc::saved_meshes::default_scope` gives the default to Rust callers.

- **The quantity census keys an opening by whether something fills it, as
  the property census does.** `tools/re/qtos_vs_ifc.py` keyed every
  opening by its `Tag` alone, so the further cuts Revit's export writes for
  a door or a curtain wall were scored against rvt-open's door opening. Each
  opening now carries the classes of what fills it, so a door's opening is
  still known for the swapped `Width` and `Height` of Revit's export, and the
  quantities on openings rvt-open does not write are counted apart.
  On the BIM4LCA office as built that line lists 527 quantities (some of
  them were hidden before, a later opening of the same `Tag` overwriting an
  earlier one); missing goes from 11,700 to 11,367, the swapped door-opening
  `Width` and `Height` set aside from 191 to 187 each (the 4 others are a
  door's further cuts), and equal and different are unchanged on every
  model. No export changes.

- **The viewer draws doors and windows from their saved meshes, with a
  toggle.** `rvt-ifc` and `rvt-gltf` draw the doors and windows of
  Revit 2023 to 2027 files from the meshes Revit saved for them, where all of a
  mesh decodes; the browser viewer still drew their bounding boxes, so the
  model on screen, its glTF and its IFC differed from the command line's for
  the same file. It now draws the same bodies, and File status has a "Draw
  doors and windows from saved meshes" option, on by default; changing it
  reopens the open file, and `?savedMeshes=0` in the address starts with it
  off. `openRvtBytesWithDiagnosticsModeAndOpenLimits` takes `savedMeshes` for
  it. The cost, measured in Playwright (Chromium on a 4-CPU runner, one open
  each, `tests/saved-meshes-measure.spec.ts`, which Deploy viewer runs and
  uploads): Core Interior (32 MiB, 138 doors and windows, all drawn from
  their meshes) loads in 25.6 s against 24.5 s with boxes, and the wasm
  memory after the load is 324 MiB either way; Einhoven and RE1
  Architecture load 0.1 s and 0.3 s slower with the same memory, and the three
  RE1 models with no doors or windows read nothing extra.

#### Fixed

- **A partition over 512 MiB no longer stops every reader of native records.**
  The readers
  of native records (types, materials, stairs, phases, saved parameters and
  others) kept a stream cap of their own, 512 MiB, that `--large-model` did
  not raise. A model with a larger partition got none of their values, not
  only that partition's, and the diagnostics did not say so. They now read under the file's own
  limits: `--large-model` raises theirs too, and a partition over the limit is
  named in the diagnostics and skipped while the rest of the file is read.
  An element whose current record sits in that partition is left out rather
  than read from an older copy in another partition. At
  the default limits they now stop at 256 MiB, as the rest of the reader
  does, where they read up to 512 MiB before. Not yet measured on a model
  over the limits.

- **A wall's top is cut at the floor that covers it.** A wall
  whose top join or Join Geometry pair names a slab, roof or footing is drawn
  up to that element's underside when the element's outline covers the whole
  of the wall's plan, clear of its holes and openings, as Revit's export draws
  it: on the BIM4LCA office 64 of the 65 tops Revit cuts as built and 70 of 70
  at building permit are now Revit's, no other wall's base or top moves, and
  the exports of Core Interior, RE1 Architecture and the R2025 models are
  byte-identical. A wall that a floor covers in part
  keeps its full height, where Revit steps the top (29 office walls as built
  and 26 at permit), and so does the one wall as built whose plan lies
  0.0243 ft² outside the floor and which Revit cuts all the same. A cut wall
  carries `BodyHeightSource` `wall_top_cut_at_covering_floor` and
  `TopCoverElementId`, the element it is cut at, and no `Height`, which
  Revit's export omits on 2 of them as built and 4 at permit.

#### Removed

- **`rvt-capabilities` no longer lists relation domains, and
  `ifc::NotYetImplemented` is gone.** The
  capability manifest's `relation_domains` section and its
  `relations.typed_domains` row described the typed-relation module that
  an earlier version removed: the row claimed a registry and "SCC/condensation/
  quarantine stubs exist", which was no longer true. The section leaves
  `rvt-capabilities` (text and `--json`) and
  `docs/schemas/capability-manifest.schema.json`, whose `schema_version` is
  now 2 (a consumer that reads version 1 sees the section is gone), and
  `rvt::capability::RelationDomain`, `RelationDomainRegistry`,
  `RelationDomainEntry` and `DomainStatus` leave the API. Nothing replaces
  them: no code read or wrote a relation domain. `ifc::NotYetImplemented`,
  an error no exporter returned, goes with them. Two remaining rows of the
  manifest say in plain words what they meant: nothing reads the compound
  ArcWall variant's openings, and remapping Extensible Storage ElementIds
  needs Revit API output the project does not have.

- **A floor's and a covering's `Width`.** Revit 2024's
  exporter (24.0.5) writes `Qto_SlabBaseQuantities.Width` on a compound
  floor and `Qto_CoveringBaseQuantities.Width` on a ceiling and on a wall
  it exports as a covering; the exporters that wrote two held-out models (a
  Revit 2025 and a Revit 2026 file) write none on them, so rvt-open wrote
  values Revit's export omits there. Where Revit's exporters disagree on a
  value, rvt-open leaves it out, and these are no longer written, including
  the ceilings' `Width` written before: the BIM4LCA office loses 113
  quantities that were equal as built and 89 at building permit (they
  become missing, none different), and the held-out models go from 2 and 3
  values Revit's export omits to none.

- **Public API nothing in the workspace used is removed, as planned before
  1.0.** No exporter, CLI, binding, test,
  example, benchmark or fuzz target called these, so 1.0 doesn't promise
  them. Most were convenience wrappers over fields that stay public:
  - `Floor::is_depressed`, `Door::is_flipped`, `Window::sill_height_inches`,
    `Wall::is_unconnected` and `WallType::width_inches`: read the field
    they wrapped.
  - `WallKind::is_basic` and `WallFunction::to_ifc_predefined`: match on the
    enum.
  - `FloorBoundaryLoop::area_sqft` and `to_curve_loop`: the loop's points
    stay public, so compute the area from them.
  - `Extrusion::t_shape`, `l_shape`, `u_shape`, `rectangle_hollow`,
    `circle_hollow` and `arbitrary_with_voids`: build the `ProfileDef`
    variant directly.
  - `MaterialLayerSet::total_thickness_feet`: sum the layers.
  - `ifc::category_map::is_ifc_member`, `EvidenceTier::meets_verified_gate`,
    and `InflateShortfall::is_complete`.
  - `RevitFile::preview_png_untrimmed`, `preview_raw` and
    `transmission_data_probe`: `preview_png` remains, and
    `transmission_data::probe_transmission_data` is what the last one
    wrapped.
  - `WalkerControl::cancel_token`: keep a clone of the `CancelToken` you
    pass to `with_cancel`.
  - `SchemaTable::tagged_ancestor_map` and
    `ADocumentInstance::elem_table_pointer`.

#### Research

- **Why Revit's export writes `IsExternal` true on 528 curtain members.** The value is not in the model: Revit's IFC exporter's
  `IsElementExternal` gives a curtain mullion or panel its curtain wall's
  value, and the exporter that made the BIM4LCA office's exports (24.0.5.432)
  also caches each member type as not external once the first wall that uses
  it is done, so every later wall's members of that type read false. Replaying
  that cache over the walls in ElementId order is Revit's value on all 10,263
  members and panels of the office as built (498 mullions and 30 panels true)
  and all 10,300 at building permit, none different; the host rule is Revit's
  on 1,651 and 1,691. rvt-open still writes no `IsExternal` on curtain mullions
  and panels: the exporter version is not in the model, and exporters from
  24.2.20 on do not cache types.

- **Reading an ElementId in a 4-byte `Identifier` in every native reader
  moves three Revit 2023 exports no export checks.** Revit
  2015 to 2023 save `Identifier` as a 4-byte `m_id`, 2024 and later as an
  `m_id64`, and every native reader but the Element base and the phase order
  reads only the second. Reading both shapes everywhere leaves 91 of 94
  exports byte-identical on a full measurement run (all 30 samples of 2015
  to 2022, BIMcollab, the held-out models, all 25 samples of 2024 to 2027,
  the R2025 models, the offices, Core Interior and RE1) and moves Einhoven
  and two of Autodesk's 2023 samples: 36 and 30 connector ports, a wall
  layer set and material associations appear that nothing measures on
  Revit 2023. So each reader is
  admitted to 2015 to 2022 on its own measurement, reading the ids it needs
  itself, and the other readers stay silent on 2023.

- **The native record framing holds on Revit 2015 to 2022.**
  On Autodesk's 30 sample projects of those releases and BIMcollab's
  Revit 2015 example, every one of 27,762 record groups frames under the
  layout Revit 2023 uses (a `u32` id, a word, the length, the body and the
  length again), the five global streams parse (the extensible-storage
  catalogue on 22 of 31), and 98.8 to 100 per cent of the declared
  elements' object graphs decode, with the owner id agreeing on every one.
  Before Revit 2018 a group's declared body size counts each record's
  trailing length word, on all 12,005 groups of 2015 to 2017. Against the
  same project's 2023 copy, every ElementId both files hold has the same
  class on 23 pairs, and every saved parameter of 2021 and 2022 has the same
  value. Nothing is admitted yet: `native_element::decode_base` refuses
  `Identifier` as 2015 to 2023 write it (a 4-byte `m_id`), which also keeps
  the phase filter from reading Revit 2023, and the extensible-storage
  catalogue needs `m_specTypeId`, which 2021 introduced.

- **Three BIM4LCA office properties the file does not decide (W7).**
  Columns' `Pset_ColumnCommon.Slope` (73 of 279 as built, 101 of 345 at
  permit, all 0.0) comes from the last geometry object Revit's exporter sees
  for the column, and the file does not fix it: six columns have a native
  record identical in both files and Revit gives them the property only at
  permit, and twelve identical columns on one level split 5 to 7 by whether a
  join is user-set. The building's `Reference` (`Project Information`) is a
  string the file does not hold. The door openings' 140 `Reference` and 31
  `FireExit` values are on the openings Revit writes where a door cuts a
  further wall, which rvt-open does not write. None is written.

- **What Revit's wall areas and volumes are.** In Revit's IFC exporter
  24.1 and 24.2 (the office's exporter) a wall's `GrossSideArea` is the
  largest vertical face's outer boundary and `NetSideArea` the largest face
  with its holes out, the solid's volume is `NetVolume`, and `GrossVolume` is
  the wall type's width times the `GrossSideArea`. Worked out of Revit's own
  bodies they give 435 and 430 of the office's 579 walls as built (grouping
  the faces by normal, as 25.2 does, gives 270 and 276) and all 138 of the
  R2025 models'; `GrossFootprintArea` is `Length` times `Width` on all 279
  walls that carry it. Revit writes the four on exactly the walls it writes
  a `Height` on, and `NetVolume` on every wall, 28 more as built.

- **Revit cuts a wall's top only where the floor covers it.**
  The 5 walls per stage that an earlier measurement found Revit leaves whole are cut over the
  part of their plan the floor covers and left at full height over the rest,
  so the highest point does not move: on the BIM4LCA office the area of
  Revit's body at the wall's full height equals the wall's plan outside the
  floor on 79 of 83 walls as built and 83 of 87 at permit. A rule that cuts a
  top where the floor named by its top join or a cut pair covers the wall's
  whole plan gives 64 of the 65 cut tops as built and 70 of 70 at permit,
  and cuts no wall Revit leaves whole; one wall's 0.085 ft stub past the
  floor's edge is cut by Revit and unexplained, and a part-covered wall
  needs a stepped top, which this export does not draw.
