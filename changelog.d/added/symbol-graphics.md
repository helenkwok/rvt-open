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
