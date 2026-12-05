- **`tools/re/port_places_vs_ifc.py` counts each of Revit's connectors once
  where its export writes a port name several times.** Revit's export can
  write one connector two or more times under the same name at the same
  place, and two of the scorer's groups (ports joined to a segment, ports
  no segment joins) counted each copy. They now count by name, ElementId and
  connector index, and a line before them says how many names repeat and how
  many extra ports that makes. The line on Revit's own joins still counts
  each connection.
