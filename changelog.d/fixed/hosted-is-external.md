- **What is placed on an external element is external.** A building element
  proxy on a curtain wall, or on an outside wall's face, had `IsExternal`
  false. Revit's exporter asks the host where nothing on the element or its
  type says, and the host's host after it, and rvt-open does now too. A part
  nested in another family, such as a window's trim, stays not external.
