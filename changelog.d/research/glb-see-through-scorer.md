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
