- **NOTICE names the sample corpus's licences correctly.** It said
  phi-ag/rvt is under the Unlicense. GitHub reports that repository as MIT,
  and the Autodesk sample families in it are under CC BY-NC-SA 3.0 (its
  `examples/Autodesk/LICENSE`). The MCP crate's NOTICE is a link to the
  same file, so it says the same. The viewer's demo list called those
  families "redistributable", and its privacy note offered phi-ag/rvt's MIT
  licence as covering them; it now names the same licence. The viewer site's
  build staged the 2024 and 2026 families and published them, where NOTICE
  says they are not redistributed. They are now marked local only: the site's
  build leaves them out, and fails if one reaches the site. They still stage
  from a local checkout and in the viewer's CI tests.
