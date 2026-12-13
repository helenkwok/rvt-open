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
