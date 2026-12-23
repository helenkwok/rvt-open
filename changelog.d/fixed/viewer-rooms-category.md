- **The viewer can show rooms, Areas and spaces.** They are in every GLB,
  but outside its default scene, as Revit's 3D views leave them out, and
  the viewer drew only that scene: the IfcSpace category's checkbox did
  nothing, and a model holding only Areas opened to an empty view. The
  viewer now adds them to the model, hidden at first, and the IfcSpace
  checkbox shows them; a model that draws nothing else opens with them
  shown. Framing the model leaves hidden categories out of its extent.
