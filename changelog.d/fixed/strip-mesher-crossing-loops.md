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
