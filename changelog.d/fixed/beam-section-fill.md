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
