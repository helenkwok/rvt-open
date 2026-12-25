- **`rvt-views` lists what's on a sheet, and places turned viewports.** A sheet's `viewport_ids` held the sheet's own
  internal viewport alone; they're now the viewports placed on it. A viewport turned on its sheet has a `center` too, and
  `Viewport::on_sheet` gives where any point of a view lands. `center` is the middle of the crop region:
  `Viewport.GetBoxCenter()` also counts annotation past it, and the documentation says so. A view with its annotation crop
  on has the four margins in `viewer.annotation_crop`. All of this is in the research module (`unstable-research`).
