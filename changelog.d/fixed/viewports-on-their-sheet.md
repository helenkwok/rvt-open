- **`rvt-views` lists what's on a sheet, and places turned viewports.** A sheet's `viewport_ids` held the sheet's own
  internal viewport alone; they're now the viewports placed on it. A viewport turned on its sheet has a `center` too,
  where its crop region is on. `Viewport::on_sheet` gives where any point of a view lands, and `None` where the placement
  isn't read or the orientation isn't one of the three known. `center` is the middle of the crop region:
  `Viewport.GetBoxCenter()` also counts annotation past it, and the documentation says so. A view with its annotation crop
  on has the four margins in `viewer.annotation_crop`, where they're read. All of this is in the research module
  (`unstable-research`).
