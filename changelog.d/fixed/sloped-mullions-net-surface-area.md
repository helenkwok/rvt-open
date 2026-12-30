- **Curtain mullions along a gable have Revit's `NetSurfaceArea`.** Where a
  mullion goes on in a straight line, Revit leaves the two end faces that meet
  there out of `Qto_MemberBaseQuantities.NetSurfaceArea`, but not where the
  mullion slopes. They were left out there too: on every save from 2024 to
  2027, ten mullions each of Autodesk's `rac_advanced` and `Technical_school`
  samples were 0.9% to 4.1% short, and three of `DACH` 0.4% to 9.7%.
