- **Render appearances give their textures as typed values.**
  `Asset::textures` in `rvt::appearance` lists the images connected to an
  asset's properties: each one's slot, image names, size and offset in feet,
  turn and repeat. It converts lengths saved with a unit identifier (Revit
  2021 on) or a unit number (before), and reads the older `unifiedbitmap_`
  property names too. Exports are unchanged.
