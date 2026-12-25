//! The field names, class lists, tolerances and Revit-version lists the partition recovers share.

use super::*;

/// Field naming the IFC entity an element's "Export to IFC As" override,
/// or its type's "Export Type to IFC As", names. The decoder
/// does not act on it; [`crate::ifc::category_map::lookup_export_override`]
/// decides which values the IFC writer honours.
pub const IFC_EXPORT_AS_FIELD: &str = "m_ifc_export_as";

/// Field naming the IFC predefined type an element's or its type's export
/// parameters set. The IFC writer uses it only when it is an
/// enumerator of the entity the element exports as.
pub const IFC_PREDEFINED_TYPE_FIELD: &str = "m_ifc_predefined_type";

/// Whether an element of `class` exports as the
/// entity its "Export to IFC As" value (`entity`, the element's own or its
/// type's) names. Revit's exporter applies the value to every element except:
/// - a ceiling naming anything but `IfcCovering`: Revit's IFC exporter's
///   `CeilingExporter` writes `IfcCovering` whatever the value (it reads only
///   the predefined type), in the 24.1 tag and on master; Revit 2024's and
///   Revit 2027.1's exports write the one ceiling naming `IfcSlab` as
///   `IfcCovering` (Nordic LCA housing, timber, as built), 2027.1 with its
///   type's predefined type `USERDEFINED`, 2024 with `CEILING`. A ceiling
///   naming `IfcCovering` keeps taking the value, as before;
/// - a floor naming `IfcFurniture`: Revit 2024's and Revit 2027.1's exports
///   both write the 4 such floors (Nordic LCA housing, concrete, permit) as
///   `IfcSlab`.
///
/// entity, which is a Revit 2024 exporter limitation, not Revit's rule: Revit 2027.1's export of the Nordic LCA offices writes their 248
/// curtain walls set to `IfcShadingDevice` as `IfcShadingDevice`, their 84
/// set to `IfcWall` as `IfcWall` and their 32 wall sweeps set to `IfcCovering`
/// as `IfcCovering`, where Revit 2024's wrote `IfcCurtainWall` and proxies;
/// Revit's IFC exporter 24.1 hard-coded both, and master takes them from the export type
/// like any element. The rule is the exporter's, not the file's: it does not
pub fn export_parameters_apply(class: &str, entity: &str) -> bool {
    let entity = entity.trim();
    // `IfcSpace` applies to every class now that each value is
    // generic models and masses only, because the nearest-header owner
    // put it on mullions, plumbing fixtures and sketch lines).
    !((class == "Ceiling" && !entity.eq_ignore_ascii_case("IfcCovering"))
        || (class == "Floor" && entity.eq_ignore_ascii_case("IfcFurniture")))
}
/// Field carrying the Revit release that saved the file, beside
/// [`IFC_EXPORT_AS_FIELD`]: whether Revit's exporter acts on the value can
/// depend on it ([`crate::ifc::category_map::export_override_applies`]).
pub const IFC_EXPORT_RELEASE_FIELD: &str = "m_ifc_export_release";

/// The family Revit names its empty curtain panel type after. Revit's
/// IFC4 export leaves every panel of it out: all 24 on Snowdon Towers. The
/// name is Revit's English one, so a file saved in another language keeps
/// its empty panels. The panel type's unset material
/// ([`crate::partition_names::find_panel_type_materials`]) is only a
/// cross-check, since a panel set to "By Category" may store no material
/// either.
pub const EMPTY_PANEL_FAMILY_NAME: &str = "Empty System Panel";

/// Field marking a curtain panel that holds a basic wall.
pub const CURTAIN_PANEL_WALL_FIELD: &str = "m_curtain_panel_is_wall";

/// Class of a curtain panel that holds a basic wall. Revit's IFC4 export
/// writes each as an `IfcCurtainWall` with its own body, nested under the
/// curtain wall it is a panel of: all 18 on Snowdon Towers.
pub const CURTAIN_PANEL_WALL_CLASS: &str = "CurtainPanelWall";

/// Field naming an element-record element's type, from the partition name
/// entries.
pub const TYPE_NAME_FIELD: &str = "m_type_name";

/// Field naming the family of that type.
pub const FAMILY_NAME_FIELD: &str = "m_family_name";

/// Field carrying the type's ElementId.
pub const TYPE_ID_FIELD: &str = "m_type_id";

/// Field set (true) on a Revit 2015 to 2023 door or window whose
/// [`TYPE_ID_FIELD`], [`TYPE_NAME_FIELD`] and [`FAMILY_NAME_FIELD`] come from its
/// own native record because the reference-list join found no type
/// ([`crate::native_instance_types`]). The scanned material map of that
/// type id is not the type's: on the spent Revit 2018 project it names a set
/// apart from Revit's for 53 of 55 windows, so the element takes none.
pub const TYPE_FROM_NATIVE_RECORD_FIELD: &str = "m_type_from_native_record";

/// Give each element-record element its family and type names.
///
/// The record's reference list is read again at its source offset. Its type
/// is the one reference with a name entry of the record's category, and
/// the family is the one such id in the type's own partition record
/// ([`crate::partition_names::resolve_type`] /
/// [`crate::partition_names::resolve_family`]). An element gets the fields
/// only when both joins are unique.
/// Field carrying the class tag an element record holds at `+0x4a`.
pub const CLASS_TAG_FIELD: &str = "m_class_tag";

/// Field carrying the name of that class in the file's own schema.
pub const REVIT_CLASS_FIELD: &str = "m_revit_class";

/// Field carrying a wall foundation's class from its native record
/// (`ContFooting`), on a save of 2015 to 2023 whose element records name no
/// class; read only where [`REVIT_CLASS_FIELD`] is absent.
pub const NATIVE_RECORD_CLASS_FIELD: &str = "m_native_record_class";

/// Fields holding the three axes of a curtain mullion or panel turned or
/// tilted off the model's axes, from its transform: X, then Y,
/// then Z, each as model x, y and z.
pub const CURTAIN_AXES_FIELDS: [&str; 9] = [
    "m_curtain_axis_xx",
    "m_curtain_axis_xy",
    "m_curtain_axis_xz",
    "m_curtain_axis_yx",
    "m_curtain_axis_yy",
    "m_curtain_axis_yz",
    "m_curtain_axis_zx",
    "m_curtain_axis_zy",
    "m_curtain_axis_zz",
];

/// Classes whose turned or tilted instances carry [`CURTAIN_AXES_FIELDS`].
pub const CURTAIN_AXES_CLASSES: [&str; 2] = ["CurtainWallMullion", "CurtainWallPanel"];

/// The class of a curtain wall panel, whose material is not read on
/// Revit 2015 to 2023.
pub const CURTAIN_WALL_PANEL_CLASS: &str = "CurtainWallPanel";

/// Field holding the model axis (0 for X, 1 for Y, 2 for Z) a curtain
/// mullion on the model's axes runs along: the one its transform's Z axis
/// lies on. A turned or tilted mullion carries
/// [`CURTAIN_AXES_FIELDS`] instead.
pub const CURTAIN_MULLION_ALONG_FIELD: &str = "m_curtain_mullion_along";

/// Set on a curtain mullion that stands on a straight curtain wall with an
/// unedited profile and whose type has its own rectangular section:
/// Revit's export draws it as an extrusion of its box's section along its
/// length.
pub const MULLION_PLAIN_HOST_FIELD: &str = "m_mullion_plain_host";

/// How many of its two end faces the Revit solid of a curtain mullion keeps,
/// 0, 1 or 2, where that follows from the boxes of the mullions of its curtain
/// wall (`kept_ends`). Its `NetSurfaceArea` is its section's
/// perimeter times its length plus that many of its section's areas.
pub const MULLION_KEPT_ENDS_FIELD: &str = "m_mullion_kept_ends";

/// Fields holding a door's or window's facing: the plan direction of
/// its transform's Y axis, which Revit's exporter sets against its
/// host wall to decide whether the door's symbol is flipped.
pub const OPENING_FACING_FIELDS: [&str; 2] = ["m_opening_facing_x", "m_opening_facing_y"];

/// Fields holding a door's or window's hand flip and facing flip
/// (`FamilyInstance.HandFlipped` and `FacingFlipped`), from the
/// `m_flippedX` and `m_flippedY` booleans of its native record. The stored
/// transform is never a reflection, so neither flip is in it: its X and Y axes
/// (and [`OPENING_FACING_FIELDS`]) are a half turn from the unflipped ones
/// where `m_flippedX` is set. For an element set in a plain wall rvt-open binds
/// (`OPENING_HOST_FIELD`), Revit's own placement is the stored axes reversed
/// where the two flips differ, so the direction it faces, the placement's +Y,
/// is the Y axis reversed there; that was exact on every such door and window
/// measured. For a door rvt-open binds to no plain wall it was not (49 of 160
/// doors disagree), and nothing is claimed.
pub const OPENING_FLIP_FIELDS: [&str; 2] = ["m_hand_flipped", "m_facing_flipped"];

/// Fields holding the plan direction of a straight wall's level line, from
/// the wall's native `SWall` record: the unit vector from its start
/// to its end, on a wall whose record gives exactly one such line and a flip.
/// A door or window is bound to a plain wall for
/// [`OPENING_PLACEMENT_X_AXIS_FIELDS`] only where its host has these.
pub const WALL_NATIVE_DIRECTION_FIELDS: [&str; 2] =
    ["m_wall_native_direction_x", "m_wall_native_direction_y"];

/// Fields holding the plan direction of the X axis of a door's or window's
/// `IfcLocalPlacement` in Revit's own export: the X axis of its
/// stored transform, reversed where `m_hand_flipped` differs from
/// `m_facing_flipped`. Present only where the element is set
/// in a plain wall rvt-open binds, whose native record gives a straight level
/// line the stored X runs along, and the transform is upright and its X axis
/// within [`INSTANCE_TURN_MIN_RADIANS`] of the model's axes.
pub const OPENING_PLACEMENT_X_AXIS_FIELDS: [&str; 2] = [
    "m_opening_placement_x_axis_x",
    "m_opening_placement_x_axis_y",
];

/// Field holding a straight wall's or curtain wall's native flip
/// (`m_isFlipped`), beside [`WALL_NATIVE_DIRECTION_FIELDS`] on every wall that
/// has them.
pub const WALL_NATIVE_FLIPPED_FIELD: &str = "m_wall_native_flipped";

/// Field set (true) on a door or window whose
/// [`OPENING_PLACEMENT_X_AXIS_FIELDS`] come from the curtain wall its own
/// native record names (`m_hostId`), where rvt-open binds it to no plain wall
///: the stored X axis, reversed where its two flips differ or that
/// curtain wall is flipped, but not both.
pub const OPENING_PLACEMENT_FROM_STORED_HOST_FIELD: &str = "m_opening_placement_from_stored_host";

/// Field carrying a family instance's original symbol: the
/// FamilySymbol `ExporterIFCUtils.GetOriginalSymbol` returns, whose GlobalId
/// Revit's export gives the instance's type object while its `Tag` stays the
/// instance's symbol.
pub const ORIGINAL_SYMBOL_FIELD: &str = "m_original_symbol";

/// The [`ORIGINAL_SYMBOL_FIELD`] of an instance that has no original symbol
/// because it uses its own geometry (Revit's invalid ElementId, -1): its
/// `GElement` object holds `0xffffffff` there. Revit's export then gives its
/// type a sub-element GlobalId of the instance's own: all 164 such
/// columns of Core Interior.
pub const INSTANCE_GEOMETRY: u32 = u32::MAX;

/// The schema classes of the elements an original symbol may be: a family's
/// symbol, and the mullion and panel types curtain parts take theirs from
/// (RE1 Architecture's mullions' original symbols are
/// `SysMullionFamSym` objects, its panels' `SysPanelFamSym`).
pub const ORIGINAL_SYMBOL_CLASSES: [&str; 3] =
    ["FamilySymbol", "SysMullionFamSym", "SysPanelFamSym"];

/// Bytes before the end of a family instance's `GElement` data object
/// where it holds its original symbol's ElementId: at +300
/// of 320 bytes on RE1 Architecture, +330 of 350 and +392 of 412 on the MEP
/// models.
pub const ORIGINAL_SYMBOL_FROM_END: usize = 20;

/// Fields holding the plan direction of a family instance turned off the
/// model's axes, from its transform: its X axis where its Z axis is
/// the model's, or else its first flat axis where one axis is vertical, as
/// for a fixture hosted on a ceiling or a wall.
pub const INSTANCE_X_AXIS_FIELDS: [&str; 2] = ["m_instance_x_axis_x", "m_instance_x_axis_y"];

/// Fields holding the plan origin of a turned family instance, model feet,
/// from its transform: the point a window's opening in a tapered
/// wall is centred on.
pub const INSTANCE_ORIGIN_FIELDS: [&str; 2] = ["m_instance_origin_x", "m_instance_origin_y"];

/// How far off the model's axes a family instance must be turned to be
/// drawn turned: 1e-4 radians, 0.001 ft at 10 ft. RE1 Architecture
/// holds 34 instances off them by less than 0.001 degrees, round-off rather
/// than a turn; Snowdon Towers' 628 turned ones are all 0.01 degrees or more
/// off.
pub const INSTANCE_TURN_MIN_RADIANS: f64 = 1e-4;

/// Fields holding a window's or door's opening as Revit's export cuts it
///: the plan point it is centred on (the element's origin),
/// its plan direction (the element's X axis), its base elevation (the
/// origin's, plus a window type's Default Sill Height), and its width and
/// height, feet: a window type's Width and Height, a door type's Rough
/// Width and Rough Height.
pub const FILLER_OPENING_FIELDS: [&str; 7] = [
    "m_filler_opening_x",
    "m_filler_opening_y",
    "m_filler_opening_axis_x",
    "m_filler_opening_axis_y",
    "m_filler_opening_base",
    "m_filler_opening_width",
    "m_filler_opening_height",
];

/// How close a door's record box height must be to its type's Rough Height
/// for the door to take its rough opening, feet.
pub const DOOR_ROUGH_HEIGHT_TOLERANCE_FEET: f64 = 1e-3;

/// Give each upright door whose record box is its type's Rough Height tall
/// its type's rough opening, from its origin up (
/// [`crate::partition_type_parameters::type_door_openings`]). On Snowdon
/// Towers every door Revit cuts at its rough opening has a body that tall,
/// and every other door a body its frame's height instead.
/// Fields carrying a beam's I section from its type: flange
/// width, overall depth, web thickness and flange thickness, feet.
pub const BEAM_I_SECTION_FIELDS: [&str; 4] = [
    "m_i_section_width",
    "m_i_section_depth",
    "m_i_section_web",
    "m_i_section_flange",
];

/// Fields carrying a hollow-section column's outside width and height, wall
/// thickness and outside corner radius, feet
/// ([`crate::partition_type_parameters::type_hollow_sections`], W6).
pub const HOLLOW_SECTION_FIELDS: [&str; 4] = [
    "m_hollow_section_width",
    "m_hollow_section_height",
    "m_hollow_section_wall",
    "m_hollow_section_radius",
];

/// Set on a column whose record holds no `CleanPairGStep`
/// ([`crate::native_column_joins::ColumnJoins::without_clean_steps`]):
/// Revit's export draws it as an extrusion, and gives it the extrusion's
/// depth as its `Qto_ColumnBaseQuantities.Length`.
pub const COLUMN_UNJOINED_FIELD: &str = "m_column_unjoined";

/// Fields holding the ElementIds a column's `CutPairGStep` and
/// `CleanPairGStep` objects name, on every column whose pair steps all name
/// an element ([`crate::native_column_joins::ColumnJoins::cut_partners`]).
/// The export reads the elements' extents to tell the columns Revit
/// cuts at an end from the ones it draws as their extrusion.
pub const COLUMN_CUT_PARTNERS_FIELD: &str = "m_column_cut_partners";
/// See [`COLUMN_CUT_PARTNERS_FIELD`].
pub const COLUMN_CLEAN_PARTNERS_FIELD: &str = "m_column_clean_partners";

/// Fields holding the two sides, feet, of a column's plain rectangular
/// section, read from its type's parameters `b` and `h`
/// ([`crate::partition_type_parameters::rectangular_section`]).
pub const COLUMN_RECTANGLE_FIELDS: [&str; 2] = ["m_column_rect_b", "m_column_rect_h"];

/// Field holding the diameter, feet, of a column's round section, read from
/// its type's length parameter `Diameter` (with at most the family's two zero offsets)
/// ([`crate::partition_type_parameters::round_section`]).
pub const COLUMN_DIAMETER_FIELD: &str = "m_column_round_diameter";

/// Field holding the Revit release (its version, 2024) of the file a column
/// was read from, beside the elements its pair steps name: what the
/// rules measured on one release only are gated on.
pub const COLUMN_RELEASE_FIELD: &str = "m_column_release";

/// Classes whose type's hollow section is read (W6).
pub const HOLLOW_SECTION_CLASSES: [&str; 2] = ["StructuralColumn", "Column"];

/// The releases whose rectangular tube beams are drawn as their type's tube
/// and given the six base quantities of a profile: Revit 2024, the
/// BIM4LCA office's 8 beams of the `Putkipalkki - suorakaide` family, the only
/// file they are measured on against Revit's export. A release's reader is a
/// decision, so a later one is not taken until a file of it is measured
pub const TUBE_BEAM_REVIT_VERSIONS: &[u32] = &[2024];

/// The releases whose hollow-section columns get the four base quantities of
/// section 8 (`CrossSectionArea`, `OuterSurfaceArea`, `GrossVolume` and
/// `NetVolume`): Revit 2024, the BIM4LCA office, the only file they are
/// measured on against Revit's export. None of Autodesk's 54 sample saves of
/// 2015 to 2027 holds a hollow-section column (Snowdon Towers' structural
/// sample of 2024 holds one, with no Revit export), so no later release has a
/// file to hold them to. A release's reader is a decision, so a later one is
/// not taken until a file of it is measured.
pub const HOLLOW_SECTION_QUANTITIES_REVIT_VERSIONS: &[u32] = &[2024];

/// Field marking a column whose release is one of
/// [`HOLLOW_SECTION_QUANTITIES_REVIT_VERSIONS`], set beside
/// [`COLUMN_UNJOINED_FIELD`].
pub const COLUMN_HOLLOW_QUANTITIES_FIELD: &str = "m_column_hollow_quantities";

/// The releases whose wall sweeps and ramps take their type from their own
/// native record: Revit 2024, where it is Revit's type for the
/// BIM4LCA office's 9 sweeps and 5 ramps. The 8 sweeps of `rac_advanced` get
/// no type from it on any release, and no file of a later release is measured
/// to name one. A later release is not taken until a file of it is measured
pub const SWEEP_RAMP_NATIVE_TYPE_REVIT_VERSIONS: &[u32] = &[2024];

/// Fields carrying the plan direction of an I-section structural column's
/// X axis, from its transform: its flanges run along it.
pub const COLUMN_I_AXIS_FIELDS: [&str; 2] = ["m_i_section_axis_x", "m_i_section_axis_y"];

/// Classes whose type's I section is read.
pub(super) const I_SECTION_CLASSES: [&str; 2] = ["StructuralFraming", "StructuralColumn"];

/// Fields carrying a door's Width and Height from its type, feet.
pub const DOOR_TYPE_SIZE_FIELDS: [&str; 2] = ["m_door_type_width", "m_door_type_height"];

/// Fields carrying the Width and Height of the symbol that draws a door or
/// window (its `InstanceInfo.m_symbolId`): its type's, or the symbol its own
/// parameters make, which Revit's IFC exporter's `WidthCalculator`, `HeightCalculator`
/// and `AreaCalculator` read for its base quantities, feet.
pub const DRAWN_SIZE_FIELDS: [&str; 2] = ["m_drawn_symbol_width", "m_drawn_symbol_height"];

/// Releases a door's or window's `Area` quantity is written on, its Width
/// times its Height: measured against Revit's own exports of 2024 and 2025
/// files and of the held-out 2026 ones (a house and a second project's
/// 2026 pair: none different). Revit 2027's export gives the same Width and
/// Height and an Area that is not their product (the second project's 2027 pair: every
/// window's and door's differs), so a 2027 door or window gets its
/// Width and Height and no Area.
pub const DOOR_WINDOW_AREA_REVIT_VERSIONS: &[u32] = &[2024, 2025, 2026];

/// Field marking a door or window whose `Area` is left out
/// ([`DOOR_WINDOW_AREA_REVIT_VERSIONS`]).
pub const DRAWN_AREA_LEFT_OUT_FIELD: &str = "m_drawn_area_left_out";

/// Fields carrying the extent along X and along Z of the outline a door's
/// or window's symbol cuts in its host, feet.
pub const CUT_LOOP_SIZE_FIELDS: [&str; 2] = ["m_cut_loop_width", "m_cut_loop_height"];

/// Fields carrying a door's or window's record box extent along its own X
/// axis and its height, where its symbol cuts no loop, feet.
pub const INSTANCE_BOX_SIZE_FIELDS: [&str; 2] = ["m_instance_box_width", "m_instance_box_height"];

/// Field carrying the extent along X of the lines of no category in the
/// saved graphics of the symbol that draws a door or window whose symbol cuts
/// no loop: the edges of its bounding boxes, feet.
pub const SYMBOL_WIRE_WIDTH_FIELD: &str = "m_symbol_wire_width";

/// Fields carrying the extents along X, Y and Z of the solid a door's or
/// window's symbol cuts where it cuts no loop, feet.
pub const CUT_SOLID_SIZE_FIELDS: [&str; 3] = [
    "m_cut_solid_width",
    "m_cut_solid_depth",
    "m_cut_solid_height",
];

/// Field holding the Revit release (its version, 2024) of the file an element
/// whose predefined type defaults to `NOTDEFINED` was read from:
/// the default is written on the releases its entity has in
/// [`NOTDEFINED_DEFAULTS`] only. Carried by furniture and casework, and by the
/// classes whose mapping is one of those entities.
pub const FURNITURE_RELEASE_FIELD: &str = "m_furniture_release";

/// The entities whose occurrence Revit's export writes with the
/// `PredefinedType` `NOTDEFINED` where the element has no "IFC Predefined Type"
/// of its own or its type's, with the releases each is measured on (
/// revit-ifc's `IFCExportInfoPair`, CLEANROOM.md source 5):
/// - furniture: [`FURNITURE_DEFAULT_REVIT_VERSIONS`];
/// - roofs: the same releases, written so by Revit's export on the BIM4LCA files,
///   the R2025 models and the held-out pairs (table: 25 roofs), 2022's among
///   them;
/// - stairs and stair flights: 2024 only, the BIM4LCA timber files (6 stairs,
///   4 flights). On 2025 and 2026 Revit's export gives every stair and flight
///   of the measured files a derived type rvt-open already writes, so no file of
///   those releases exercises the default, and it is not taken there.
///   The 2027 export leaves the value off roofs, stairs and flights,
///   and before 2024 the derived types aren't read;
/// - building element proxies: 2024 to 2027, `NOTDEFINED` on every proxy of
///   every pair, 2027's included;
/// - railings: the same releases as furniture, `NOTDEFINED` on every railing of the measured files
///   that has no value of its own or its type's: the 8 of the BIM4LCA office
///   files, the 10 of the R2025 models 13 to 17 and the 2 of each held-out pair
///   of 2022, 2024, 2025 and 2026 (18 unset). The 2027 export writes none on
///   a railing, so that release doesn't take the default;
/// - ramps: 2024 only, `NOTDEFINED` on the one ramp of each BIM4LCA housing file
///   (6 in all) that has no value of its own or its type's, where the office's
///   ramps carry one. The 2 ramps of Autodesk's Snowdon Towers 2024 sample
///   take it too and agree with Revit's own export of that sample, which is
///   local only, so no Measure scorer reads it. No other measured file and no
///   held-out pair holds a ramp in both exports, so no other release takes the
///   default;
/// - geographic elements: 2024 only, `NOTDEFINED` on the 3 elements of each
///   BIM4LCA terrain file (6 in all) that have no value, where the other 20 of
///   each file carry `USERDEFINED`. No other measured file and no held-out pair
///   holds one in both exports.
pub const NOTDEFINED_DEFAULTS: [(&str, &[u32]); 8] = [
    ("IFCFURNITURE", FURNITURE_DEFAULT_REVIT_VERSIONS),
    ("IFCROOF", FURNITURE_DEFAULT_REVIT_VERSIONS),
    ("IFCSTAIR", &[2024]),
    ("IFCSTAIRFLIGHT", &[2024]),
    ("IFCBUILDINGELEMENTPROXY", &[2024, 2025, 2026, 2027]),
    ("IFCRAILING", FURNITURE_DEFAULT_REVIT_VERSIONS),
    ("IFCRAMP", &[2024]),
    ("IFCGEOGRAPHICELEMENT", &[2024]),
];

/// Releases whose furniture and casework take `NOTDEFINED` where they have no
/// predefined type of their own or their type's: 2024 (the BIM4LCA
/// housing and office) and the held-out house and office pairs of 2024, 2025
/// and 2026 are written it by Revit's export on every such element. So are the
/// 2022 pair's, and up to that release the parameters that set one are read by
/// their names ([`NAMED_EXPORT_PARAMETER_REVIT_VERSIONS`]). Revit 2023 takes no
/// default: none of its exports has been measured for it. The two
/// 2027 pairs write none on any furniture, stair, slab or member.
pub const FURNITURE_DEFAULT_REVIT_VERSIONS: &[u32] = &[
    2015, 2016, 2017, 2018, 2019, 2020, 2021, 2022, 2024, 2025, 2026,
];

/// Releases a door's or window's cut loop is measured on: 2024
/// (Core Interior) and 2025 (RE1 Architecture, the R2025 models). 2026 and
/// 2027: Autodesk's samples saved by them cut their walls as their
/// 2025 saves do.
pub const CUT_LOOP_REVIT_VERSIONS: &[u32] = &[2024, 2025, 2026, 2027];

/// Releases before 2024 whose doors and windows take the outline their
/// symbol cuts as their opening: the symbol's `m_pCutLoops` and the
/// instance's `InstanceInfo.m_Trf` are read from the native records there,
/// and on Autodesk's `rac_basic` and `rac_advanced` saves by 2015 and 2023
/// the openings they give are the 2024 saves'.
pub const CUT_LOOP_32BIT_REVIT_VERSIONS: std::ops::RangeInclusive<u32> = 2015..=2023;

/// How closely an instance's plan X axis must lie along a model axis for
/// its record box to be along its own axes.
pub const INSTANCE_AXIS_TOLERANCE: f64 = 1e-6;

/// Prefix of the fields carrying an element's type text parameters:
/// `m_type_parameter:Type Mark` and so on.
pub const TYPE_PARAMETER_FIELD_PREFIX: &str = "m_type_parameter:";

/// Releases whose walls under a roof drawn from its slopes are cut along the
/// roof's underside: Revit 2025, where Revit's exports of public 2025
/// models cut them so and rvt-open's roofs have Revit's underside over the
/// walls' plans, and 2026 and 2027, whose saves of Autodesk's `rac_basic`
/// sample hold 13 walls under its sloped roof whose cut bodies match their
/// 2025 save's, and 2024: Revit 2024's own exports cut the walls under a
/// sloped roof so, on `rac_basic`'s 2024 save (12 walls cut here, 6 of them
/// from more than 1 m2 over Revit's body to within it, one 1.9 m2 under) and
/// on the BIM4LCA housing models at building permit, whose shed roofs are
/// drawn from their saved graphics (`cut_wall_tops_under_meshed_roofs`).
pub const SLOPED_ROOF_WALL_TOP_REVIT_VERSIONS: &[u32] = &[2024, 2025, 2026, 2027];

/// Field marking a roof on one of [`SLOPED_ROOF_WALL_TOP_REVIT_VERSIONS`].
pub const ROOF_CUTS_WALL_TOPS_FIELD: &str = "m_roof_cuts_wall_tops";

/// The caption of the text parameter a door's or window's `FireRating` is
/// read from where its type's family type table gives none.
pub const FIRE_RATING_CAPTION: &str = "Fire Rating";

/// Releases whose doors and windows take their Fire Rating from a saved
/// parameter captioned [`FIRE_RATING_CAPTION`]: Revit 2024 to 2027,
/// the releases the saved parameters are read on with the type-table scan's
/// 64-bit layout. Held to a contributor's Revit 2025 models (models 12 to 17, whose
/// window types hold `0.5h` that way) and to the held-out 2024 to 2027 pairs,
/// counts only.
pub const SAVED_FIRE_RATING_REVIT_VERSIONS: std::ops::RangeInclusive<u32> = 2024..=2027;

/// Give each element the text parameters of its type ([`TYPE_ID_FIELD`]),
/// as Revit shows a type's parameters on its instances.
/// Field carrying, once per material, the name of a material an element's
/// type draws its geometry in, in the order the type names them.
pub const TYPE_MATERIAL_FIELD: &str = "m_type_material";

/// Field set on an element whose type has a parameter value block with no
/// geometry-material map: a type that draws no geometry. Revit's
/// export writes such a door or window as its opening alone.
pub const TYPE_WITHOUT_GEOMETRY_FIELD: &str = "m_type_without_geometry";

/// Fill in, from the type's native record, the materials of a door or window
/// type the value-block scan reads as drawing no geometry.
/// The scan misses the map of some manufacturer families: DACH's 38
/// doors and 38 windows (Golden Nugget 2024: 37 and 39; 2026: 38 and 38) were
/// written as their opening alone, while each of their types' native
/// `FamilySymbol.m_geomTag2MaterialId` (member named by the file's own schema)
/// maps 7 to 37 geometry tags, and Revit's export of DACH writes the doors and
/// windows (`IfcDoor`, `IfcWindow`, by Tag). The types the scan rightly reads
/// as drawing nothing (Snowdon Towers' openings) have an empty native map and
/// are left as they are. Each map value that names a material gives its name,
/// in map order, once; a map with entries but no named material gives
/// [`crate::partition_type_materials::UNNAMED_MATERIAL`].
pub(super) fn native_door_window_maps(
    rf: &mut RevitFile,
    revit_version: u32,
    type_materials: &mut BTreeMap<u32, Vec<String>>,
    out: &PartitionSchemaMvp,
) {
    let types: BTreeSet<u64> = out
        .doors
        .iter()
        .chain(&out.windows)
        .filter_map(|element| {
            element.fields.iter().find_map(|(name, value)| match value {
                InstanceField::ElementId { id, .. } if name == TYPE_ID_FIELD => Some(*id),
                _ => None,
            })
        })
        .filter(|id| type_materials.get(id).is_some_and(Vec::is_empty))
        .map(u64::from)
        .collect();
    if types.is_empty() {
        return;
    }
    let names = crate::elem_table::parse_records(rf)
        .ok()
        .map(|records| crate::elem_table::declared_ids(&records))
        .and_then(|declared| {
            crate::partition_materials::scan_material_names(rf, revit_version, &declared).ok()
        })
        .unwrap_or_default();
    let options = crate::native_document::Options {
        selected_ids: types,
        ..crate::native_document::Options::default()
    };
    let mut found: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let read = crate::native_document::extract_graphs(rf, &options, |record| {
        let entries = record
            .graph
            .as_ref()
            .and_then(|graph| graph.objects.first())
            .and_then(|root| root.fields.get("m_geomTag2MaterialId"))
            .and_then(crate::graph_value::Fv::as_array);
        let (Some(entries), Ok(type_id)) = (entries, u32::try_from(record.identity.element_id))
        else {
            return Ok(());
        };
        if entries.is_empty() {
            return Ok(());
        }
        let mut list: Vec<String> = Vec::new();
        for entry in entries {
            let name = entry
                .pointer("/second/m_id/m_id64")
                .and_then(crate::graph_value::Fv::as_i64)
                .and_then(|id| u32::try_from(id).ok())
                .and_then(|id| names.get(&id));
            if let Some(name) = name.filter(|name| !list.contains(name)) {
                list.push(name.clone());
            }
        }
        if list.is_empty() {
            list.push(crate::partition_type_materials::UNNAMED_MATERIAL.into());
        }
        found.insert(type_id, list);
        Ok(())
    });
    if read.is_ok() {
        type_materials.extend(found);
    }
}

/// Field naming the ElementId of the stair a run, landing or stringer
/// belongs to.
pub const AGGREGATE_WHOLE_FIELD: &str = "m_aggregate_whole";

/// Field set on a ramp Revit's export writes as a container: an `IfcRamp` with
/// no body of its own and one `IfcRampFlight` that carries it
/// ([`crate::native_stairs::RailingRecords::container_ramps`]).
pub const RAMP_CONTAINER_FIELD: &str = "m_ramp_container";

/// A container ramp's width, feet, from its own parameter values
/// ([`crate::native_stairs::RAMP_WIDTH_PARAMETER`]), written as its flight's
/// `Qto_RampFlightBaseQuantities.Width`.
pub const RAMP_WIDTH_FIELD: &str = "m_ramp_width";

/// Classes that aggregate parts instead of carrying a body of their own.
pub const AGGREGATE_WHOLE_CLASSES: &[&str] = &["Stair", CURTAIN_WALL_CLASS];

/// Class of a wall that is a curtain wall: one a curtain-wall
/// mullion names in its reference list.
pub const CURTAIN_WALL_CLASS: &str = "CurtainWall";

/// Releases a curtain wall is told by its parts in the 32-bit records, against
/// the same Autodesk samples saved by Revit 2024.
pub const CURTAIN_32BIT_REVIT_VERSIONS: std::ops::RangeInclusive<u32> = 2015..=2023;

/// Where a curtain mullion or panel type's data names its family on a 32-bit
/// release, as a `u32` past the data's ElementId and four bytes.
pub const CURTAIN_TYPE_FAMILY_OFFSET_32: usize = 265;

/// Classes that are parts of a curtain wall when their reference list names
/// exactly one.
///
/// Doors are not among them: of the doors whose lists name a Snowdon
/// curtain wall, Revit's export aggregates only the panel doors, and nothing
/// read so far tells those from doors inserted in the wall.
pub const CURTAIN_WALL_PART_CLASSES: &[&str] = &["CurtainWallPanel", "CurtainWallMullion"];

/// Classes that are parts of a stair when their reference list names one.
///
/// Railings are not among them: a railing's reference list does not decide
/// it (: Revit's export aggregates 65 of the 70 Snowdon railings whose
/// lists name a stair). A railing joins the stair its own record names
/// (`BaseRailing.m_stairsId`) unless it sits on one of the stair's
/// components (`m_stairsComponentId`): `attach_railing_lengths`.
pub const STAIR_PART_CLASSES: &[&str] = &["StairsRun", "StairsLanding", "StairsStringer"];

/// Field holding an element's IFC `Name` where Revit's export does not name
/// it `Family:Type:ElementId`: a stair and its parts.
pub const ELEMENT_NAME_FIELD: &str = "m_element_name";

/// Value of [`FAMILY_NAME_SOURCE_FIELD`] for a stair component's family,
/// read from its type's construction flag.
pub const TYPE_KIND_FAMILY_SOURCE: &str = "system_family_by_type_kind";

/// Field holding a stair's or flight's number of risers.
pub const STAIR_RISER_COUNT_FIELD: &str = "m_stair_riser_count";

/// Field holding a stair's or flight's riser height, feet.
pub const STAIR_RISER_HEIGHT_FIELD: &str = "m_stair_riser_height";

/// Field holding a stair's or flight's tread depth, feet.
pub const STAIR_TREAD_DEPTH_FIELD: &str = "m_stair_tread_depth";

/// Field holding a flight's number of treads: its risers, one fewer when it
/// begins and ends with a riser, one more for each end that is a tread.
pub const STAIR_TREAD_COUNT_FIELD: &str = "m_stair_tread_count";

/// Field holding how far a flight's treads overhang its risers, its run
/// type's nosing length, feet; on a stair, the one every run of it has.
pub const STAIR_NOSING_LENGTH_FIELD: &str = "m_stair_nosing_length";

/// Fields holding the unit plan direction from a wall's inside to its
/// exterior face, model axes.
pub const WALL_EXTERIOR_FIELDS: [&str; 2] = ["m_wall_exterior_x", "m_wall_exterior_y"];

/// Field holding a wall's layers, exterior first: each a vector of width
/// (feet), shading colour (`0x00BBGGRR`, or -1 for the category's) and
/// transparency.
pub const WALL_LAYERS_FIELD: &str = "m_wall_layers";

/// Fields holding a wall's centreline start and end in plan, model feet.
pub const WALL_AXIS_START_FIELDS: [&str; 2] = ["m_wall_axis_start_x", "m_wall_axis_start_y"];

/// See [`WALL_AXIS_START_FIELDS`].
pub const WALL_AXIS_END_FIELDS: [&str; 2] = ["m_wall_axis_end_x", "m_wall_axis_end_y"];

/// Fields holding a curved wall's location arc, in plan: its centre
/// `x` and `y`, radius, start and end angle (radians), and the `x` and `y`
/// of its unit X and Y axes. The arc runs from
/// `centre + radius · (cos a · X + sin a · Y)` at the start angle to the end
/// angle.
pub const WALL_ARC_FIELDS: [&str; 9] = [
    "m_wall_arc_centre_x",
    "m_wall_arc_centre_y",
    "m_wall_arc_radius",
    "m_wall_arc_start_angle",
    "m_wall_arc_end_angle",
    "m_wall_arc_x_axis_x",
    "m_wall_arc_x_axis_y",
    "m_wall_arc_y_axis_x",
    "m_wall_arc_y_axis_y",
];

/// Field holding a wall's thickness, its type's layers summed.
pub const WALL_TYPE_THICKNESS_FIELD: &str = "m_wall_type_thickness";

/// Field holding how far a tapered wall's exterior face leans from
/// vertical, radians, wider at the base. Its line and
/// [`WALL_TYPE_THICKNESS_FIELD`] give the body at the wall's top.
pub const WALL_EXTERIOR_FACE_ANGLE_FIELD: &str = "m_wall_exterior_face_angle";

/// Fields holding how far past the start and the end of its centreline a
/// wall's body reaches at a butt join, feet, negative where it stops short,
/// or at a T joint. Absent at an end neither decides.
pub const WALL_JOIN_REACH_FIELDS: [&str; 2] = ["m_wall_join_start_reach", "m_wall_join_end_reach"];

/// Fields holding the one wall a wall butt-joins at its start and at its
/// end, where the join lists decide which of the two runs through,
/// or the wall it stops against at a T joint.
pub const WALL_JOIN_PARTNER_FIELDS: [&str; 2] = ["m_wall_join_start_wall", "m_wall_join_end_wall"];

/// Fields holding every other wall in the join at a wall's start and at its
/// end, in the record's order, where that join has two or more of them (a
/// tee or cross of three or more walls meeting at one point): the Revit API's
/// `LocationCurve.get_ElementsAtJoin` less the wall itself. A vector of
/// ElementIds; absent where the join has one other wall or none.
pub const WALL_JOIN_WALLS_FIELDS: [&str; 2] = ["m_wall_join_start_walls", "m_wall_join_end_walls"];

/// Fields holding how each end of a wall's location curve is joined, as its
/// native record gives it ([`crate::native_walls::wall_ends`]): one of
/// [`WALL_JOIN_TYPE_NAMES`], or [`WALL_JOIN_DISALLOWED`] where joins are not
/// allowed there. Absent at an end that is not joined and allows joins.
pub const WALL_JOIN_TYPE_FIELDS: [&str; 2] = ["m_wall_join_start_type", "m_wall_join_end_type"];

/// The names of Revit's `JoinType` values 0, 1 and 2, as
/// [`WALL_JOIN_TYPE_FIELDS`] gives them.
pub const WALL_JOIN_TYPE_NAMES: [&str; 3] = ["Abut", "Miter", "SquareOff"];

/// [`WALL_JOIN_TYPE_FIELDS`] at an end where joins are disallowed.
pub const WALL_JOIN_DISALLOWED: &str = "Disallowed";

/// Field holding, as a flat vector of floats `[x0, y0, x1, y1]`, the plan
/// start and end of a wall's location curve from its native record
/// ([`crate::native_walls::WallEnds::curve`]), on every release the record
/// is read: the line the export writes the wall's `Axis` on.
pub const WALL_LOCATION_LINE_FIELD: &str = "m_wall_location_line";

/// Fields holding how far past the start and the end of its centreline
/// each of a wall's layers reaches at a layered butt join or T
/// joint, exterior first, feet.
pub const WALL_JOIN_LAYER_REACH_FIELDS: [&str; 2] = [
    "m_wall_join_start_layer_reaches",
    "m_wall_join_end_layer_reaches",
];

/// Fields holding, where a wall's layers end apart at a layered join, how
/// far past the start and the end of its centreline the plain join lies, feet:
/// the other wall's far face where this wall runs through, its near face
/// where it stops. Revit's export ends the wall's `Axis` there, not where its
/// layers end.
pub const WALL_JOIN_AXIS_REACH_FIELDS: [&str; 2] =
    ["m_wall_join_start_axis_reach", "m_wall_join_end_axis_reach"];

/// Fields holding, at a wall's start and its end, whether every layer
/// stops flat at the partner's near face because the end's join step names
/// an omitted target.
pub const WALL_JOIN_FLAT_STOP_FIELDS: [&str; 2] =
    ["m_wall_join_start_flat_stop", "m_wall_join_end_flat_stop"];

/// Fields holding, at an angled join, how far past the start and the end of
/// its centreline each of a wall's layers reaches along its exterior-side
/// and its interior-side edge, exterior first, two values per layer, feet.
pub const WALL_JOIN_LAYER_EDGE_REACH_FIELDS: [&str; 2] = [
    "m_wall_join_start_layer_edge_reaches",
    "m_wall_join_end_layer_edge_reaches",
];

/// Fields holding whether a wall runs through that join (true) or stops at
/// it (false).
pub const WALL_JOIN_THROUGH_FIELDS: [&str; 2] =
    ["m_wall_join_start_through", "m_wall_join_end_through"];

/// Field holding a floor's, roof's or ceiling's layers, top first, in the
/// form of [`WALL_LAYERS_FIELD`].
pub const SLAB_LAYERS_FIELD: &str = "m_slab_layers";

/// Field holding the total thickness of a floor's type's layers, feet,
/// whether or not the floor's record box is that deep.
pub const SLAB_TYPE_THICKNESS_FIELD: &str = "m_slab_type_thickness";

/// Field holding how many layers of that thickness a floor's type has.
pub const SLAB_TYPE_LAYER_COUNT_FIELD: &str = "m_slab_type_layer_count";

/// Set on a floor, ceiling or roof whose native record was read and holds no
/// step that cuts its solid, a `CutPairGStep` or a `WallCutoutGStep`.
pub const SLAB_UNCUT_FIELD: &str = "m_slab_uncut";

/// Field holding, as a vector of three floats `[a, b, c]`, the plane
/// `z = a·x + b·y + c` (model feet) of the top of a floor whose native record
/// shape-edits its corner vertices (`SlabShapeEditGStep`).
pub const SLAB_TOP_PLANE_FIELD: &str = "m_slab_top_plane";

/// Releases whose sloped floors (a top along [`SLAB_TOP_PLANE_FIELD`]) take
/// `Qto_SlabBaseQuantities.Depth` and `GrossVolume` from their layers and slope:
/// Revit 2024, the BIM4LCA office, whose Revit 24.0.5 export writes
/// them on all 8. No export of another release is measured to write them, so
/// those keep neither until a file of theirs is.
pub const SLOPED_FLOOR_QUANTITIES_REVIT_VERSIONS: &[u32] = &[2024];

/// Field marking a sloped floor on one of [`SLOPED_FLOOR_QUANTITIES_REVIT_VERSIONS`].
pub const SLOPED_FLOOR_QUANTITIES_FIELD: &str = "m_sloped_floor_quantities";

/// Field set on a floor, ceiling or roof whose native record was read, with
/// the shape it holds (or none) given by [`SLAB_TOP_PLANE_FIELD`] or
/// [`SLAB_SHAPE_UNREAD_FIELD`] or by neither: the mark that its top is
/// known to be flat where it has neither. A plate without it was not read.
pub const SLAB_SHAPE_READ_FIELD: &str = "m_slab_shape_read";

/// Field holding, as a flat vector of floats `[x0, y0, x1, y1, ...]`, the plan
/// place of each corner vertex of a floor whose shape-edited corners lie in one
/// plane ([`SLAB_TOP_PLANE_FIELD`]): the places the plane is made from,
/// which the floor's plan outline must have as its vertices.
pub const SLAB_SHAPE_CORNERS_FIELD: &str = "m_slab_shape_corners";

/// Field holding, as a code, why a floor whose native record edits its shape
/// (`SlabShapeEditGStep`) has no [`SLAB_TOP_PLANE_FIELD`]: the edits are not
/// of its corners alone, or its corners do not lie in one plane.
pub const SLAB_SHAPE_UNREAD_FIELD: &str = "m_slab_shape_unread";

/// The value-source reader of the native record whose `SlabShapeEditGStep`
/// gave a floor the plane of its top ([`SLAB_TOP_PLANE_FIELD`]).
pub const SLAB_SHAPE_READER: &str = "native_slab_shape";

/// Field holding, as a vector of ElementIds, the elements a wall's base join
/// (`JoinToRoofGStep` with `m_baseOrTop` 0) names
/// ([`crate::native_walls::WallRecords::base_cutters`]): the floors and
/// footings the export may cut its base at.
pub const WALL_BASE_CUTTERS_FIELD: &str = "m_wall_base_cutters";

/// Field holding, as a flat vector of floats `[x0, y0, x1, y1]`, the plan
/// places of the start and the end of a wall's location curve
/// ([`crate::native_walls::EndJoins::curve`]).
pub const WALL_CURVE_FIELD: &str = "m_wall_curve";

/// Fields holding, each as a vector of ElementIds, the walls joined at the
/// start and at the end of a wall's location curve, in the order the record
/// lists them ([`crate::native_walls::EndJoins::real`]). A field is
/// absent where the record does not give that end's list.
pub const WALL_END_JOINS_FIELDS: [&str; 2] = ["m_wall_end_joins_start", "m_wall_end_joins_end"];

/// Field holding a railing's height, its type's top rail height, feet
///.
pub const RAILING_HEIGHT_FIELD: &str = "m_railing_height";

/// Field holding a stair railing's `Length`, its path along its stair,
/// feet.
pub const RAILING_LENGTH_FIELD: &str = "m_railing_length";

/// Field recording that [`FAMILY_NAME_FIELD`] is a system family's name
/// derived by [`super::system_family`], not read from the file.
pub const FAMILY_NAME_SOURCE_FIELD: &str = "m_family_name_source";

/// Field naming the inference rule that gave a family name no file field
/// a rule measured against Revit's own export.
pub const FAMILY_NAME_RULE_FIELD: &str = "m_family_name_rule";

/// Field naming the rule behind the family in an element's own name: a stair
/// part is named after its stair, and so after the stair's inferred family.
pub const ELEMENT_NAME_RULE_FIELD: &str = "m_element_name_rule";

/// The rules of [`FAMILY_NAME_RULE_FIELD`]: a flag or a layer reading mapped
/// to Revit's family name, each checked only against the Revit API on the
/// of 101 models: every one of the 73 places a rule fires agrees with the API
/// (22 of the 73 outside the 27 models they were fitted on; precast-stair
/// fires on none of those, so it is still untested on new stair data). At run
/// time a rule reads only the file; the API was the answer key, never an
pub const RULE_PRECAST_STAIR: &str = "precast-stair-by-construction";
/// See [`RULE_PRECAST_STAIR`].
pub const RULE_MONOLITHIC_LANDING: &str = "monolithic-landing-by-flag";
/// See [`RULE_PRECAST_STAIR`].
pub const RULE_FOUNDATION_SLAB: &str = "foundation-slab-by-layers";
/// See [`RULE_PRECAST_STAIR`]: a layered type whose partition copies disagree.
pub const RULE_COPIES_DISAGREE: &str = "system-family-copies-disagree";

/// Value of [`FAMILY_NAME_SOURCE_FIELD`].
pub const SYSTEM_FAMILY_SOURCE: &str = "system_family_by_category";

/// Give each wall its type's layers, exterior first, each with its
/// material's shading, and the plan direction of its exterior face: the
/// right of its location line's direction when its flip flag is set, the
/// left otherwise ([`crate::partition_compound_structure`],
/// [`crate::partition_materials`]). A wall whose word is 1 also gets its
/// centreline and its type's thickness, from which the exporter builds its
/// body. A wall without a type, a location line or an orientation
/// gets none of these. Membranes, which have no width, are left out.
/// The field prefix of the openings a wall's edited elevation profile cuts
///: `m_profile_opening_<k>`, the opening's outline as model-feet
/// points in the wall's vertical plane, and `m_profile_opening_<k>_tag`, the
/// ElementId it is tagged with.
pub const PROFILE_OPENING_FIELD: &str = "m_profile_opening";

/// The field prefix of the pockets of a wall's edited elevation profile against
/// its convex hull, the openings Revit's export writes:
/// `m_profile_pocket_<k>`, the pocket's outline as model-feet points in the
/// wall's vertical plane, and `m_profile_pocket_<k>_tag`, the ElementId of the first
/// of the profile's lines it follows.
pub const PROFILE_POCKET_FIELD: &str = "m_profile_pocket";

/// The field holding the two ends of the elevation profile the openings of
/// [`PROFILE_OPENING_FIELD`] are cut from, as model-feet points: the profile's
/// lowest and highest along its own axis, which are where its edge runs and a
/// wall that goes on past them can be told apart.
pub const PROFILE_EXTENT_FIELD: &str = "m_profile_extent";

/// The field holding the lowest and highest height of the elevation profile the
/// openings of [`PROFILE_OPENING_FIELD`] are cut from, as two floats in model
/// feet. A profile edited down from the wall's unconnected height closes below
/// the top of the wall's record box, and its highest point is then where Revit's
/// body ends.
pub const PROFILE_HEIGHT_FIELD: &str = "m_profile_height";

/// How far apart two sketch points may lie and still meet, and how far off a
/// plane or a side a point may lie and still be on it, feet.
pub(super) const PROFILE_EPS_FEET: f64 = 1e-3;

/// Field holding a wall's Length, feet: its curve's length, where the curve
/// cut back at its joins is as long ([`crate::native_walls::trimmed_ends`]),
/// so Revit's export gives it either way; on a curtain wall, its
/// curve's length, which Revit's export writes as its
/// `Qto_CurtainWallQuantities.Length`.
pub const WALL_LENGTH_FIELD: &str = "m_wall_length";

/// Field set on a wall whose native `SWall` record names, in
/// `m_WallAttributesId`, the type rvt-open picks for it ([`TYPE_ID_FIELD`]):
/// the wall's type as its saved file states it. The export's
/// diagnostics list these walls for the quantity census.
pub const WALL_TYPE_CONFIRMED_FIELD: &str = "m_wall_type_confirmed";

/// Field holding the length of a wall's native curve, feet, on every wall with
/// a centreline whose native curve is the same line: one of the two
/// lengths Revit's export may write as its `Length`. The export's diagnostics
/// list it (`wall_curve_lengths_feet`), not its IFC file, for the census to
/// compare with the other, Revit's own cut-back `Axis`, and count apart a
/// wall whose two lengths differ.
pub const WALL_CURVE_LENGTH_FIELD: &str = "m_wall_curve_length";

/// Field holding the length of a wall's centreline cut back where its body
/// meets the walls joined at its ends, feet, on every wall whose two ends the
/// record and the join reaches read alike ([`crate::native_walls::trimmed_ends`]):
/// Revit's exported `Axis`, and on a plain wall the length of the
/// longest vertical face of its solid. Unlike
/// [`WALL_LENGTH_FIELD`] it is given whether or not the curve is as long.
pub const WALL_CUTBACK_LENGTH_FIELD: &str = "m_wall_cutback_length";

/// How close a wall's native curve's ends must be to its centreline's to be
/// taken as the same line, feet.
pub(super) const NATIVE_WALL_LINE_TOLERANCE_FEET: f64 = 1e-4;

/// Fields holding where a stair run's sketch starts, model feet.
pub const STAIR_RUN_ORIGIN_FIELDS: [&str; 3] = [
    "m_stair_run_origin_x",
    "m_stair_run_origin_y",
    "m_stair_run_origin_z",
];

/// Fields holding the unit plan direction a stair run climbs in.
pub const STAIR_RUN_CLIMB_FIELDS: [&str; 2] = ["m_stair_run_climb_x", "m_stair_run_climb_y"];

/// Fields holding the unit plan direction across a stair run.
pub const STAIR_RUN_ACROSS_FIELDS: [&str; 2] = ["m_stair_run_across_x", "m_stair_run_across_y"];

/// Field holding a stair run's width, feet.
pub const STAIR_RUN_WIDTH_FIELD: &str = "m_stair_run_width";

/// Field holding a stair run's side view, `[along, up]` feet from its
/// sketch origin.
pub const STAIR_RUN_PROFILE_FIELD: &str = "m_stair_run_profile";

/// Field carrying the side views of a run's further solids, after the first
/// in [`STAIR_RUN_PROFILE_FIELD`]: a riserless run's treads.
pub const STAIR_RUN_PIECES_FIELD: &str = "m_stair_run_pieces";

/// Field holding the distance along a stair run's climb from its first
/// riser line to its last, feet: its flight's `Length` as Revit's export
/// gives it, with or without a riser at its top.
pub const STAIR_RUN_LENGTH_FIELD: &str = "m_stair_run_length";

/// Fields holding a spiral run's centre, model feet.
pub const SPIRAL_RUN_CENTRE_FIELDS: [&str; 2] = ["m_spiral_run_centre_x", "m_spiral_run_centre_y"];

/// Fields holding a spiral run's inner and outer radius, feet.
pub const SPIRAL_RUN_RADII_FIELDS: [&str; 2] =
    ["m_spiral_run_inner_radius", "m_spiral_run_outer_radius"];

/// Field holding a spiral run's treads, each `[bottom, top, down-run angle,
/// up-run angle at the outer radius, up-run angle at the inner radius]`, feet
/// and radians about the centre.
pub const SPIRAL_RUN_TREADS_FIELD: &str = "m_spiral_run_treads";

/// Bottom, feet, of a stair landing's body: its type's thickness
/// below its top. The landing's own fields (`m_locationZ`, `m_bboxHeight`)
/// keep its record box, which spans its stair's storey.
pub const LANDING_BODY_BOTTOM_FIELD: &str = "m_landing_body_bottom";

/// Top, feet, of a stair landing's body.
pub const LANDING_BODY_TOP_FIELD: &str = "m_landing_body_top";

/// [`crate::element_record_plan_profiles::PLAN_PROFILE_SOURCE_FIELD`] of a
/// landing outline read from the lines in its own element data.
pub const LANDING_OUTLINE_SOURCE: &str = "partition_landing_lines";

/// Field holding a tread landing's outline: each curve `[0, start x,
/// start y, end x, end y]` for a line or `[1, start, middle, end]` for an
/// arc through its middle point, model feet, in loop order.
pub const LANDING_TREAD_OUTLINE_FIELD: &str = "m_landing_tread_outline";

/// Field holding a tread landing's underside, feet.
pub const LANDING_TREAD_BOTTOM_FIELD: &str = "m_landing_tread_bottom";

/// Field holding a tread landing's top, feet.
pub const LANDING_TREAD_TOP_FIELD: &str = "m_landing_tread_top";

/// How closely a landing's lines must lie at its top and meet each other,
/// feet. Its outline and slab must lie in its record box to
/// [`SKETCH_BOX_TOLERANCE_FEET`], as a sketched outline must.
pub const LANDING_LINE_TOLERANCE_FEET: f64 = 1e-6;

/// Field carrying the `m_runType` a stair run's treads all give
/// ([`crate::native_stairs::native_run_shapes`]), which names its
/// flight's predefined type
/// ([`crate::native_stairs::flight_predefined_type`]).
pub const STAIR_RUN_SHAPE_FIELD: &str = "m_stair_run_shape";
/// Set on a stair run whose native graph holds one run cell, a sketched one
/// ([`crate::native_stairs::SKETCHED_RUN_CELL`]): its flight's type is one
/// Revit 27.3's export writes `USERDEFINED` on a Revit 2027 save.
pub const STAIR_RUN_SKETCHED_FIELD: &str = "m_stair_run_sketched";

/// Set on a stair every run of which is sketched on a path of more than one
/// segment, where the runs whose records name the stair are its run parts
/// ([`crate::native_stairs::RunReads::runs_of_stair`]): Revit's exporter
/// counts none of them as a flight, so it types the stair `NOTDEFINED`, which
/// Revit 27.3's export writes `USERDEFINED` on a Revit 2027 save.
pub const STAIR_WITHOUT_FLIGHTS_FIELD: &str = "m_stair_without_flights";

/// Field naming the `IfcStairTypeEnum` value a stair's runs and landings
/// give it ([`crate::native_stairs::stair_predefined_type`]).
pub const STAIR_TYPE_FIELD: &str = "m_stair_type";

/// Field holding a beam's Cross-Section Rotation, radians: the `m_rotation`
/// of the `FamInstCurveDriver` in its native record (W7).
pub const BEAM_ROTATION_FIELD: &str = "m_beam_cross_section_rotation";

/// Field holding a framing instance's structural usage: the `m_structUsage` of
/// its `FamilyInstance` in its native record (`InsertableInst`, a 4-byte
/// integer). Which value is which usage is read from files, not from the
/// API's enumeration: [`crate::ifc::category_map::HORIZONTAL_BRACING_USAGE`] and
/// [`crate::ifc::category_map::BRACE_USAGE`] are the values observed to move a class,
/// and [`crate::ifc::category_map::JOIST_USAGE`] and
/// [`crate::ifc::category_map::PURLIN_USAGE`] on [`USAGE_CLASS_REVIT_VERSIONS`].
pub const STRUCT_USAGE_FIELD: &str = "m_struct_usage";

/// Releases on which a horizontal bracing's type object is written with the
/// `PredefinedType` `BRACE`: Revit 2027, a reporter's structural model
/// (counts only), whose `IfcMemberType` for the bracing carries `BRACE`. On
/// these releases the member's occurrence carries no `PredefinedType`
/// (`category_map::predefined_type_left_out`), so only the type takes it.
pub const BRACE_TYPE_REVIT_VERSIONS: &[u32] = &[2027];

/// Field marking a horizontal bracing on one of [`BRACE_TYPE_REVIT_VERSIONS`].
pub const BRACE_TYPE_FIELD: &str = "m_brace_type";

/// The releases on which a framing instance's stored usage
/// ([`STRUCT_USAGE_FIELD`]) gives its class: Revit 2026's IFC4 export of
/// `rst_basic`'s own 2026 save writes each of its 198 framing instances with
/// usage 4 as `IfcBeam` `JOIST` and each of its 102 with usage 5 as
/// `IfcMember` `PURLIN`, by Tag, and on their types. Revit 2024 cannot open a
/// 2026 save, so a 2026 exporter's is the only export such a save has; Revit
/// 2024's exports of earlier saves write them `BEAM`. No export of a 2025 or
/// 2027 save's framing is measured, so neither release is taken.
pub const USAGE_CLASS_REVIT_VERSIONS: &[u32] = &[2026];

/// Field marking a framing instance on one of [`USAGE_CLASS_REVIT_VERSIONS`].
pub const USAGE_CLASS_RELEASE_FIELD: &str = "m_usage_class_release";

/// Fields holding the first end of a beam's location line, model feet
pub const BEAM_AXIS_START_FIELDS: [&str; 3] = [
    "m_beam_axis_start_x",
    "m_beam_axis_start_y",
    "m_beam_axis_start_z",
];

/// Fields holding the second end of a beam's location line, model feet.
pub const BEAM_AXIS_END_FIELDS: [&str; 3] = [
    "m_beam_axis_end_x",
    "m_beam_axis_end_y",
    "m_beam_axis_end_z",
];

/// Fields holding the first end of a beam's location line for its properties,
/// model feet: the line of the beam's element data, whenever it
/// lies inside the beam's record box, whether or not a solid along it is drawn
/// ([`BEAM_AXIS_START_FIELDS`] is the line of a beam that has one).
pub const BEAM_LINE_START_FIELDS: [&str; 3] = [
    "m_beam_line_start_x",
    "m_beam_line_start_y",
    "m_beam_line_start_z",
];

/// Fields holding the second end of a beam's location line for its properties,
/// model feet.
pub const BEAM_LINE_END_FIELDS: [&str; 3] = [
    "m_beam_line_end_x",
    "m_beam_line_end_y",
    "m_beam_line_end_z",
];

/// Fields holding the first end of a pipe's centreline, model feet.
pub const PIPE_AXIS_START_FIELDS: [&str; 3] = [
    "m_pipe_axis_start_x",
    "m_pipe_axis_start_y",
    "m_pipe_axis_start_z",
];

/// Fields holding the second end of a pipe's centreline, model feet.
pub const PIPE_AXIS_END_FIELDS: [&str; 3] = [
    "m_pipe_axis_end_x",
    "m_pipe_axis_end_y",
    "m_pipe_axis_end_z",
];

/// Field holding a pipe's outside radius, feet.
pub const PIPE_RADIUS_FIELD: &str = "m_pipe_radius";

/// Fields holding the keys of the connector entries at a pipe's first and
/// second end, each a vector of `[element, connector index]` pairs.
pub const PIPE_END_KEYS_FIELDS: [&str; 2] = ["m_pipe_start_keys", "m_pipe_end_keys"];

/// Field holding the direction Revit calculated for each of a pipe's
/// connectors, read from its own record where nothing else reads it:
/// a vector of `[connector index, direction]` pairs, the direction numbered
/// as a family's Flow Direction (1 In, 2 Out, 0 bidirectional).
pub const PIPE_FLOW_DIRECTIONS_FIELD: &str = "m_pipe_flow_directions";

/// Fields holding a duct's two ends, model feet: the centres of the faces of
/// its record box across its length.
pub const DUCT_ENDS_FIELDS: [[&str; 3]; 2] = [
    ["m_duct_start_x", "m_duct_start_y", "m_duct_start_z"],
    ["m_duct_end_x", "m_duct_end_y", "m_duct_end_z"],
];

/// Fields holding the keys of the connector entries at a duct's two ends,
/// as [`PIPE_END_KEYS_FIELDS`] for a pipe.
pub const DUCT_END_KEYS_FIELDS: [&str; 2] = ["m_duct_start_keys", "m_duct_end_keys"];

/// Fields holding a duct's or pipe's `m_dWidthOrDiameter` and `m_dHeight`,
/// feet.
pub const CURVE_SIZE_FIELDS: [&str; 2] = ["m_curve_width", "m_curve_height"];

/// Field holding a duct's length along its axis, feet: the dimension of its
/// record box its width and height leave.
pub const DUCT_LENGTH_FIELD: &str = "m_duct_length";

/// Field holding a pipe's inner diameter, feet, from its curve object.
pub const PIPE_INNER_DIAMETER_FIELD: &str = "m_pipe_inner_diameter";

/// Releases whose pipes take their type, centreline and outside radius from
/// their own `RbsPipeCurve` record where nothing else gives them:
/// those the native record path reads, Revit 2015 to 2027. Measured on
/// Autodesk's MEP samples of 2015, 2019, 2023 and 2025 to 2027 against the
/// same projects saved by 2024, whose pipes are Revit's, and
/// by counts on Revit 2018's Vitoria projects. 2016, 2017 and 2020 to 2022
/// have no file with a pipe in any corpus.
pub const NATIVE_PIPE_REVIT_VERSIONS: std::ops::RangeInclusive<u32> = 2015..=2027;

/// Fields holding the direction across a duct's section its height lies
/// along (`m_vNormal`), where its own record draws it along its line:
/// the width lies across both it and the line.
pub const DUCT_NORMAL_FIELDS: [&str; 3] = ["m_duct_normal_x", "m_duct_normal_y", "m_duct_normal_z"];

/// Fields holding a duct's Start and End Middle Elevation, feet above its
/// reference level (`m_dOffsetStart`, `m_dOffsetEnd`), where its own record
/// gives them and its justification is centred.
pub const DUCT_OFFSET_FIELDS: [&str; 2] = ["m_duct_offset_start", "m_duct_offset_end"];

/// Field holding a duct's taps, where its own record drew it along its line:
/// a vector of `[connector index, parameter]` pairs, each a
/// connector its `SegmentConnectorPosition` puts between the line's start
/// (0) and end (1), where another duct is tapped into it.
pub const DUCT_TAPS_FIELD: &str = "m_duct_taps";

/// Releases whose ducts take their type, line, section and ports from their
/// own `RbsDuctCurve` record: those the native record path reads,
/// Revit 2015 to 2027.
pub const NATIVE_DUCT_REVIT_VERSIONS: std::ops::RangeInclusive<u32> = 2015..=2027;

/// How closely a duct's width and height must match two of its box's
/// dimensions, feet.
pub const CURVE_BOX_TOLERANCE_FEET: f64 = 2e-3;

/// Field carrying the Function of an element's type: `FUNCTION_PARAM` (0
/// interior, 1 exterior), or a wall type's native `m_function`, the
/// same values followed by foundation, retaining, soffit and core shaft.
pub const TYPE_FUNCTION_FIELD: &str = "m_type_function";

/// Releases whose parameters named for `IsExternal` or for a standard
/// property are read from the elements' saved parameters
/// ([`crate::native_element_parameters`]), where the partition data's
/// entries are read on 2024 and later: Revit 2015 to 2023,
/// measured against BIMcollab's Revit 2015 export and modelo_bim's.
pub const NATIVE_NAMED_PARAMETER_REVIT_VERSIONS: &[u32] =
    &[2015, 2016, 2017, 2018, 2019, 2020, 2021, 2022, 2023];

/// Releases whose elements' class and predefined type are set by parameters of
/// the user's own, read by their names: Revit 2015 to 2022. Revit 2023 has
/// built-in ones for it
/// ([`crate::partition_ifc_export_overrides::IFC_EXPORT_ELEMENT_AS`]).
pub const NAMED_EXPORT_PARAMETER_REVIT_VERSIONS: std::ops::RangeInclusive<u32> = 2015..=2022;

/// Releases whose walls' native type Function is measured (
/// 2015 to 2023 against the same projects saved by a later release and
/// against BIMcollab's and modelo_bim's exports,; 2026 and 2027
/// against the same projects' 2025 saves, element by element).
pub const WALL_TYPE_FUNCTION_REVIT_VERSIONS: &[u32] = &[
    2015, 2016, 2017, 2018, 2019, 2020, 2021, 2022, 2023, 2024, 2025, 2026, 2027,
];

/// Prefix of a field carrying the Yes/No value of a project or shared
/// parameter on an element, named by the parameter's name.
pub const NAMED_PARAMETER_FIELD_PREFIX: &str = "m_named_parameter:";

/// Prefix of a field carrying the same value on the element's type.
pub const TYPE_NAMED_PARAMETER_FIELD_PREFIX: &str = "m_type_named_parameter:";

/// The name of the parameter Revit's exporter reads `IsExternal` from.
pub const IS_EXTERNAL_PARAMETER_NAME: &str = "IsExternal";

/// Field carrying the `IsExternal` Revit's exporter calculates for an element,
/// which a parameter named for the property set it is written in
/// takes precedence over ([`crate::ifc::export_content`]).
pub const IS_EXTERNAL_FIELD: &str = "m_is_external";

/// Classes whose `IsExternal` Revit's exporter takes from their type's
/// Function, so one whose Function is not read gets none: a value calculated
/// without it would be a guess (fail closed). A window's host does not give
/// it: on the R2025 models the host wall's value is Revit's on 6 of 18.
pub(super) const IS_EXTERNAL_FUNCTION_CLASSES: &[&str] = &[
    "Wall",
    CURTAIN_WALL_CLASS,
    CURTAIN_PANEL_WALL_CLASS,
    "Door",
    "Window",
    "Floor",
    "BuildingPad",
];

/// Classes whose `IsExternal` is not established: on the BIM4LCA office
/// Revit's export writes most curtain mullions and panels as not external
/// where their curtain wall is, and some as external.
pub(super) const IS_EXTERNAL_UNKNOWN_CLASSES: &[&str] = &["CurtainWallMullion", "CurtainWallPanel"];

/// Classes whose `IsExternal` is calculated as not external, the last step of
/// the calculation, on the releases that read elements from their
/// element records ([`crate::partition_element_records_2023`], Revit 2015 to
/// 2023), where no parameter or type Function says otherwise. Only
/// the classes measured against a Revit export of such a release: the
/// structural framing and columns of BIMcollab's Revit 2015 example and of
/// modelo_bim. Any other class gets none there.
pub(super) const IS_EXTERNAL_LAST_STEP_RECORD_CLASSES: &[&str] =
    &["StructuralColumn", "StructuralFraming"];

/// Field carrying whether an element is load bearing, where Revit's exporter
/// takes it from the element's category alone: Revit's IFC exporter's
/// `LoadBearingCalculator` (CLEANROOM.md source 5) calls load bearing every
/// element of the structural columns, structural framing, framing systems and
/// trusses categories before it reads any parameter.
pub const LOAD_BEARING_FIELD: &str = "m_load_bearing";

/// Classes of the categories `LoadBearingCalculator` calls load bearing
/// that this crate reads.
pub(super) const LOAD_BEARING_CLASSES: &[&str] = &["StructuralColumn", "StructuralFraming"];

/// Releases where the calculation's last step, not external, is measured.
/// The parameters and a type's Function are read on every release
/// from 2024, as read a door's and a floor's. 2026 and 2027
/// as Autodesk's samples saved by 2025 read them.
pub const IS_EXTERNAL_LAST_STEP_REVIT_VERSIONS: &[u32] = &[2024, 2025, 2026, 2027];

/// Give each element of `groups` the values of the project or shared
/// parameters named `<property set>.<property>` for a property of a standard
/// set ([`crate::ifc::standard_property_sets`]) that its own data object holds,
/// and, for each such property the element holds no
/// `<property set>.<property>` parameter for, of one named for the property
/// alone, as Revit's IFC exporter looks the qualified name up
/// before the bare one (CLEANROOM.md source 5; the BIM4LCA office's
/// `FireExit`, which Revit's export writes as `Pset_DoorCommon.FireExit`),
/// each as a field [`NAMED_PARAMETER_FIELD_PREFIX`]`<set>.<property>`: a
/// Yes/No's 0 or 1 as a boolean, an integer, a text of one or more
/// characters, a positive length in feet, or a length or thermal
/// transmittance as stored. The latest partition's copy decides, so a text
/// emptied there gets nothing, though an older copy holds one: on the
/// BIM4LCA office at building permit 74 columns' `FireRating`. `IsExternal`
/// is [`super::attach_is_external`]'s. Of the models measured, only the BIM4LCA
/// office defines such parameters.
/// `<set>.<property>` parameters left out where the file holds a value,
/// because Revit's export writes none (no
/// property value Revit's export omits). `Pset_DoorWindowGlazingType.IsWired`:
/// every one of the BIM4LCA office's 1,337 elements carrying it holds 0, and
/// its export writes it on none.
pub(super) const REVIT_OMITTED_PARAMETERS: &[&str] = &["Pset_DoorWindowGlazingType.IsWired"];

/// Field holding whether a wall's top is joined to a roof or floor, from its
/// native record ([`crate::native_walls::native_walls_and_top_joins`]):
/// Revit's `Pset_WallCommon.ExtendToStructure`.
pub const WALL_TOP_JOINED_FIELD: &str = "m_wall_top_joined";

/// Releases that read walls from their element records
/// ([`crate::partition_element_records_2023`]) whose native record's top join
/// is measured, where [`WALL_TOP_JOINED_FIELD`] comes from
/// [`crate::native_walls::WallReads::top_joins`] alone.
pub const WALL_TOP_JOIN_RECORD_REVIT_VERSIONS: &[u32] =
    &[2015, 2016, 2017, 2018, 2019, 2020, 2021, 2022, 2023];

/// Releases whose walls' `LoadBearing` is written from the Structural box and
/// usage of their native record: the box is set on walls of Revit
/// 2024 files alone among the models Measure holds, so the rule's true is
/// measured there, and the walls of the 2018 to 2023 and 2025 to 2027 models it
/// holds are false in Revit's exports with the box unset. The 2015 to 2023
/// records are not read for it.
pub const WALL_LOAD_BEARING_REVIT_VERSIONS: &[u32] = &[2024, 2025, 2026, 2027];

/// Field set on a wall whose native record holds no `JoinToRoofGStep`,
/// `CutPairGStep` or `WallCutoutGStep`
/// ([`crate::native_walls::native_walls_and_top_joins`]): its body
/// is as tall as Revit's, and Revit's export writes that as its `Height`.
pub const WALL_UNCUT_FIELD: &str = "m_wall_uncut";

/// Field marking a wall whose angled body must be the rectangle its record box
/// closes on, on the releases with no cross-section word.
pub const WALL_AXIS_BOX_MUST_CLOSE_FIELD: &str = "m_wall_axis_box_must_close";

/// Field holding, as a vector of ElementIds, the elements a wall's top join
/// (`JoinToRoofGStep` with `m_baseOrTop` 1) and its `CutPairGStep`s name
/// ([`crate::native_walls::WallRecords::top_cutters`]): the floors,
/// roofs and footings the export may cut its top at.
pub const WALL_TOP_CUTTERS_FIELD: &str = "m_wall_top_cutters";

/// Field holding, as a vector of ElementIds, those of
/// [`WALL_TOP_CUTTERS_FIELD`] that only a `CutPairGStep` names and the top
/// join does not ([`crate::native_walls::WallRecords::pair_only`]).
pub const WALL_TOP_PAIR_ONLY_FIELD: &str = "m_wall_top_pair_only";

/// Field set on a wall whose native record holds no step that cuts, embeds or
/// sweeps its solid ([`crate::native_walls::WallRecords::whole`]).
pub const WALL_WHOLE_FIELD: &str = "m_wall_whole";

/// Field set, as a vector of ElementIds, on a wall whose native record holds
/// no step but the harmless ones, a roof or floor join and a clean join: the
/// elements its roof and floor joins name, none where it has none
/// ([`crate::native_walls::WallRecords::bounded`]).
pub const WALL_BOUNDED_FIELD: &str = "m_wall_bounded";

/// Field carrying the name of the phase an element was created in
/// ([`crate::partition_phases`]).
pub const PHASE_CREATED_FIELD: &str = "m_phase_created";

/// The 32-bit releases whose elements take their Phase Created from their own
/// body's `m_createdPhaseId`: Revit 2015 to 2023, the 32-bit releases
/// whose phases [`crate::native_phases`] reads. On Autodesk's sample projects
/// of each, every element's phase is the one its 2024 save gives it.
pub const PHASE_CREATED_32BIT_REVIT_VERSIONS: std::ops::RangeInclusive<u32> = 2015..=2023;

/// Field carrying an element's value of the shared parameter `Serial Number`.
pub const SERIAL_NUMBER_FIELD: &str = "m_serial_number";

/// Name of the shared parameter whose value Revit's export writes as
/// `SerialNumber`.
pub const SERIAL_NUMBER_PARAMETER_NAME: &str = "Serial Number";

/// Field carrying a pipe fitting's nominal diameter, feet.
pub const FITTING_NOMINAL_DIAMETER_FIELD: &str = "m_fitting_nominal_diameter";

/// Prefix of the field naming an MEP system an element is a member of: the
/// system's ElementId follows, and the field holds its name, empty where it
/// has none.
pub const MEP_SYSTEM_FIELD_PREFIX: &str = "m_mep_system_";

/// Field carrying a duct's shape as IFC names it (`RECTANGULAR`, `ROUND`,
/// `FLATOVAL`), from its type.
pub const DUCT_SHAPE_FIELD: &str = "m_duct_shape";

/// The classes of the family instances whose connectors are read for joins:
/// the MEP categories, whose families carry connectors.
pub(super) const JOINED_CLASSES: [&str; 18] = [
    "DuctFitting",
    "PipeFitting",
    "DuctTerminal",
    "DuctAccessory",
    "PipeAccessory",
    "PlumbingFixture",
    "Sprinkler",
    "MechanicalEquipment",
    "ElectricalEquipment",
    "ElectricalFixture",
    "LightingFixture",
    "LightingDevice",
    "FireAlarmDevice",
    "DataDevice",
    "CableTrayFitting",
    "ConduitFitting",
    "SpecialtyEquipment",
    "FoodServiceEquipment",
];

/// Where a curtain grid's element data names its curtain wall, as a `u64`
/// at both offsets past the data's ElementId.
pub const CURTAIN_GRID_WALL_OFFSETS: [usize; 2] = [85, 478];

/// How far past a curtain wall's record box a part's box may reach and
/// still lie inside it: 0.05 ft places every measured part, and
/// 0.01 ft misses mullions whose profile reaches past the wall's box.
pub(super) const CURTAIN_PART_BOX_TOLERANCE_FEET: f64 = 0.05;

/// How far past an element's id its data is searched for the ids of curtain
/// walls, bytes: the data of Autodesk's `rac_advanced` names
/// the wall at four places, the last 1,130 bytes past the id on Revit 2025
/// and 1,114 on 2027 for the 74 mullions' grids, and 1,190 and 1,174 for the
/// curtain door's.
pub(super) const ELEMENT_DATA_WALL_WINDOW: usize = 1200;

/// How many times a curtain wall's id must lie in that window for the data to
/// name the wall: the grids measured name it four times, so a coincidence of
/// eight bytes would have to repeat.
pub(super) const ELEMENT_DATA_WALL_MIN_COPIES: usize = 2;

/// Field naming the curtain walls a part's reference list names when it names
/// two or more and no wall could be chosen for it, so that the part
/// takes the `IsExternal` they agree on (`attach_curtain_member_is_external`).
pub const CURTAIN_NAMED_WALLS_FIELD: &str = "m_curtain_walls_named";

/// Field carrying a room's Floor Finish.
pub const ROOM_FLOOR_FINISH_FIELD: &str = "m_room_floor_finish";

/// Releases a room's `Qto_SpaceBaseQuantities.Height` is read on;
/// 2027 as Autodesk's samples saved by 2025 read it.
pub const ROOM_HEIGHT_REVIT_VERSIONS: &[u32] = &[2024, 2025, 2026, 2027];

/// Field holding a room's height, feet.
pub const ROOM_HEIGHT_FIELD: &str = "m_room_height";

/// Set on a room whose stored solid is a prism of its outline: every
/// vertical face runs the whole height of the room's box, and no face is
/// neither vertical nor horizontal or a horizontal one between the floor and
/// the ceiling.
pub const ROOM_PRISM_FIELD: &str = "m_room_prism";

/// Releases a room is marked a prism on, and so gets its `NetVolume`:
/// the only exports it is measured against are the BIM4LCA office's (Revit
/// 2024) and the R2025 models' (Revit 2025), and on 2026 and 2027,
/// Autodesk's samples saved by 2025.
pub const ROOM_PRISM_REVIT_VERSIONS: &[u32] = &[2024, 2025, 2026, 2027];

/// Field carrying a recovered room number.
pub const ROOM_NUMBER_FIELD: &str = "m_number";

/// Field recording where the room number / name came from.
pub const ROOM_PARAMETER_SOURCE_FIELD: &str = "m_room_parameter_source";

/// Field carrying the recovered host ElementId of a door or window.
///
/// The name is the one [`crate::elements::openings::Door`] /
/// [`crate::elements::openings::Window`] already read from
/// schema-field decodes, so the recovered value flows through the
/// existing `recover_door_host` / `recover_window_host` path without
/// a second host concept.
pub const OPENING_HOST_FIELD: &str = "m_hostId";

/// Field recording where [`OPENING_HOST_FIELD`] came from.
pub const OPENING_HOST_PROVENANCE_FIELD: &str = "m_host_provenance";

/// Value of [`OPENING_HOST_PROVENANCE_FIELD`] for the carrier.
pub const OPENING_HOST_PROVENANCE: &str = "partition_element_record_reference_list";

/// Field carrying the exported walls a door's or window's reference list
/// names, nearest to its own ElementId first. The
/// host is chosen from them once curtain walls are known
/// ([`super::bind_opening_hosts`]); the field is then removed.
pub(super) const OPENING_HOST_CANDIDATES_FIELD: &str = "m_hostCandidateIds";

/// Each Revit 2023 family instance's type ElementId, type name and family
/// name, by ElementId. Its type is the one id in its reference
/// list, wherever it sits, that is a symbol record of its own category with
/// a 2023 name entry ([`crate::partition_names::name_entries_2023`]). Its
/// family is the one id the type's own record references that has a name
/// entry and no element record. An instance whose type or family is not
/// unique gets nothing.
/// Categories whose types are system-family types: walls, floors,
/// roofs and ceilings.
pub(super) const SYSTEM_TYPE_CATEGORIES_2023: [i64; 4] = [
    crate::partition_element_records::OST_WALLS,
    crate::partition_element_records::OST_FLOORS,
    -2_000_035,
    -2_000_038,
];

/// How closely an outline read from its sketch lines' own curves must span
/// its element's record box, feet.
pub const SKETCH_BOX_TOLERANCE_FEET: f64 = 1e-3;

/// Classes whose plan outline is their sketch's: roofs and ceilings.
pub const SKETCHED_PRODUCT_CLASSES: &[&str] = &["Roof", "Ceiling"];

/// Cross product (square feet) below which a line's end counts as on
/// another line when testing whether two sketch lines cross.
pub const SHAFT_CROSSING_EPS: f64 = 1e-6;

/// How far an element may reach past a shaft's height and still be cut by it,
/// feet.
pub const SHAFT_HEIGHT_TOLERANCE_FEET: f64 = 1e-3;

/// Fields holding the plan start and end of the (first) roof edge that
/// defines the roof's slope, model feet. Further edges of a gable or
/// hip use [`super::roof_slope_edge_fields`].
pub const ROOF_SLOPE_EDGE_FIELDS: [&str; 4] = [
    "m_roof_slope_edge_start_x",
    "m_roof_slope_edge_start_y",
    "m_roof_slope_edge_end_x",
    "m_roof_slope_edge_end_y",
];

/// Field holding that edge's slope angle from horizontal, radians.
pub const ROOF_SLOPE_ANGLE_FIELD: &str = "m_roof_slope_angle";

/// Field holding a roof by extrusion's top, `(u, z)` points along the plane
/// its sketch is in, `u` rising, model feet.
pub const ROOF_EXTRUSION_TOP_FIELD: &str = "m_roof_extrusion_top";

/// Field holding a roof by extrusion's underside, as
/// [`ROOF_EXTRUSION_TOP_FIELD`].
pub const ROOF_EXTRUSION_BOTTOM_FIELD: &str = "m_roof_extrusion_bottom";

/// Field holding the model axis a roof by extrusion runs along, 0 for x and
/// 1 for y; `u` is the other horizontal axis.
pub const ROOF_EXTRUSION_AXIS_FIELD: &str = "m_roof_extrusion_axis";

/// Field holding the holes the doors and windows hosted in a roof by
/// extrusion cut through it ([`super::RoofExtrusionCut`]), nine values each.
pub const ROOF_EXTRUSION_CUTS_FIELD: &str = "m_roof_extrusion_cuts";

/// How far off the roof's axis, as a share of a unit, a hosted cut's
/// direction and its loop's sides may lean and still be square to it or
/// along it.
pub const ROOF_EXTRUSION_CUT_TOLERANCE: f64 = 1e-6;

/// How far either side of its loop a hosted cut reaches through a roof by
/// extrusion, in roof thicknesses: through the roof, and not into another
/// part of its section.
pub const ROOF_EXTRUSION_CUT_DEPTH_THICKNESSES: f64 = 4.0;

/// How closely a roof by extrusion's section must reproduce its record box,
/// feet.
pub const ROOF_EXTRUSION_BOX_TOLERANCE_FEET: f64 = 1e-3;

/// Chords a sketch's B-spline is drawn with in a roof by extrusion's
/// section, shared among its knot spans by their lengths.
pub const ROOF_EXTRUSION_SPLINE_SEGMENTS: usize = 256;

/// The fewest chords any knot span of a sketch's B-spline is drawn with, so
/// a short span is never skipped.
pub const ROOF_EXTRUSION_MIN_SPAN_SEGMENTS: usize = 4;

/// The share of a sketch spline's span its second and last but one points
/// lie in from its ends.
pub const ROOF_EXTRUSION_END_SHARE: f64 = 1e-4;

/// How far a sketch spline may stray from the chords it is drawn with in a
/// roof by extrusion's section, feet.
pub const ROOF_EXTRUSION_CHORD_FEET: f64 = 1e-4;

/// The most points a sketch's B-spline is drawn with in a roof by
/// extrusion's section; a curve that needs more is left out.
pub const ROOF_EXTRUSION_MAX_SPLINE_POINTS: usize = 4096;

/// How far apart two sketch curves' ends may be and still join in a roof by
/// extrusion's profile, feet.
pub const ROOF_EXTRUSION_JOIN_FEET: f64 = 1e-4;

/// Field holding the roof's type thickness, its layers summed.
pub const ROOF_TYPE_THICKNESS_FIELD: &str = "m_roof_type_thickness";

/// Field holding how far the first defining edge's plane is raised at the
/// edge, feet, written only when not 0; further edges add
/// `_<index>` ([`super::roof_slope_plate_offset_field`]).
pub const ROOF_SLOPE_PLATE_OFFSET_FIELD: &str = "m_roof_slope_plate_offset";

/// Field set on a footprint roof none of whose sketch lines defines a slope
/// (flat, or sloped by a slope arrow), read on Revit 2018 to 2023: Revit's
/// export writes it as its one slab.
pub const ROOF_NO_SLOPE_EDGE_FIELD: &str = "m_roof_no_slope_edge";

/// Field holding a roof's rafter cut, a [`crate::partition_roof_slopes::RafterCut`]
/// name, where it is read.
pub const ROOF_RAFTER_CUT_FIELD: &str = "m_roof_rafter_cut";

/// Field holding a roof's fascia depth, feet, where it is read.
pub const ROOF_FASCIA_DEPTH_FIELD: &str = "m_roof_fascia_depth";

/// Field marking a roof whose planes are its several slope arrows', one per
/// edge field set: each plane rises from the boundary line its
/// arrow starts on, square to it, at the arrow's slope, and its top lies a
/// plane's own `T / cos θ` above its underside at that line.
pub const ROOF_ARROW_PLANES_FIELD: &str = "m_roof_arrow_planes";

/// Classes whose type's layers stack from the top down.
pub const STACKED_LAYER_CLASSES: &[&str] = &["Floor", "BuildingPad", "Roof", "Ceiling"];

/// How closely a slab's type layers must add up to its record box's height
/// for them to be its layers, feet.
pub const SLAB_LAYER_HEIGHT_TOLERANCE_FEET: f64 = 1e-4;

/// Field holding a ceiling's finish, the names of its type's finish layers'
/// materials each followed by `;`.
pub const COVERING_FINISH_FIELD: &str = "m_covering_finish";

/// Field carrying the ElementId of the family/type symbol a placed
/// instance was recovered from.
pub const TYPE_SYMBOL_FIELD: &str = "m_type_symbol_id";

/// Field carrying the type symbol's plan width, in feet.
pub const TYPE_PROFILE_WIDTH_FIELD: &str = "m_type_profile_width";

/// Field carrying the type symbol's plan depth, in feet.
pub const TYPE_PROFILE_DEPTH_FIELD: &str = "m_type_profile_depth";

/// Field recording where the section in the two fields above came from.
pub const TYPE_PROFILE_SOURCE_FIELD: &str = "m_type_profile_source";

/// Value of [`TYPE_PROFILE_SOURCE_FIELD`] for the carrier.
pub const TYPE_PROFILE_SOURCE: &str = "family_type_symbol_envelope";

/// How far the type section may sit from the instance envelope, in feet.
///
/// The join is accepted only when the symbol's plan extents match the
/// instance's — a symbol that does not is a symbol this decoder has
/// misread, or an instance that is scaled or rotated, and either way
/// the box it would emit is not the one the record states. On
/// `2024_Core_Interior.rvt` all 256 columns pass with a worst
/// disagreement of 8.0e-15 ft.
pub const TYPE_PROFILE_EPS_FEET: f64 = 1e-6;

/// Field naming the Level of an element whose record names it in an id list,
/// rather than in the association record.
pub const LEVEL_FROM_LIST_FIELD: &str = "m_level_parameter_from_list";

/// Field naming the highest of the several Levels an element's record names
/// in its id lists: a beam's or brace's Reference Level.
pub const REFERENCE_LEVEL_FROM_LIST_FIELD: &str = "m_reference_level_from_list";

/// Field naming a beam's or brace's Reference Level where its own record
/// names it (`FamInstCurveDriver.m_refLevelId`), on Revit 2015 to
/// 2023.
pub const REFERENCE_LEVEL_FIELD: &str = "m_reference_level";

/// The 32-bit releases whose elements take their Level parameters from their
/// own native record: Revit 2015 to 2023, which the native record
/// path reads. On Autodesk's sample projects of each, every Level so read is
/// the one the same project's 2024 save gives.
pub const LEVEL_32BIT_REVIT_VERSIONS: std::ops::RangeInclusive<u32> = 2015..=2023;

/// Field recording where a column's bottom came from, when not its record.
pub const COLUMN_Z_SOURCE_FIELD: &str = "m_column_z_source";

/// Value of [`COLUMN_Z_SOURCE_FIELD`] for a bottom read from the geometry node.
pub const COLUMN_Z_GEOMETRY_NODE: &str = "partition_geometry_node";

/// Bottom, feet, of a column's body after its geometry joins. The
/// column's own fields (`m_locationZ`, `m_bboxHeight`) keep its extent.
pub const COLUMN_BODY_BOTTOM_FIELD: &str = "m_column_body_bottom";

/// Top, feet, of a column's body after its geometry joins.
pub const COLUMN_BODY_TOP_FIELD: &str = "m_column_body_top";

/// Give a record-backed element `level` as its host Level, recording how.
/// Value of the level-bind source field for a beam bound by its top
/// (`resolve_framing_top_levels`).
pub const FRAMING_TOP_LEVEL_SOURCE: &str = "structural_framing_top_level";

/// Classes Revit's export places by elevation when their record names no
/// Level of their own: on Snowdon Towers every unplaced slab edge,
/// light fixture, wall sweep, generic model, hardscape element and stair is
/// on the Level [`crate::element_record_level_refs::elevation_band_level`]
/// gives, while plumbing fixtures follow the Level object they name instead.
/// A gutter is placed the same way: both of `ALD26 Before`'s, whose
/// records name no Level, are on the storey of Revit's export.
pub const ELEVATION_PLACED_CLASSES: &[&str] = &[
    "SlabEdge",
    "LightingFixture",
    "WallSweep",
    "GenericModel",
    "Hardscape",
    "Stair",
    "Gutter",
];
