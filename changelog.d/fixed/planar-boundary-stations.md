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
