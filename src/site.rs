//! A project's site: where it lies on the earth, and where its internal
//! coordinates sit in its shared ones.
//!
//! A view of [`crate::georeference`], the reader the exports already use, in
//! the form Revit's own IFC export writes it: the latitude and longitude its
//! `IfcSite` carries as `RefLatitude` and `RefLongitude`, and the internal
//! origin's position and x axis in shared coordinates, which it writes as the
//! `IfcSite` placement when the site is placed at its shared position.
//!
//! A real project's site gives its building's address away, so `rvt-info`
//! prints it only when asked (`--site`), and `--redact` replaces it with a
//! marker.

use serde::Serialize;

use crate::RevitFile;

const FT: f64 = 0.3048;

/// The marker `rvt-info --site --redact` prints in place of the site.
pub const REDACTED: &str = "<redacted: site location>";

/// The active site of a project.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SiteLocation {
    /// The active project location's name, where the file holds one.
    pub name: Option<String>,
    /// Latitude, degrees, north positive.
    pub latitude_degrees: f64,
    /// Longitude, degrees, east positive.
    pub longitude_degrees: f64,
    /// The internal origin's position in shared coordinates, feet: east-west,
    /// north-south and elevation.
    pub internal_origin_in_shared_feet: [f64; 3],
    /// The angle of the internal x axis in shared coordinates, degrees in
    /// (-180, 180], counter-clockwise from the shared x axis: Revit's Angle to
    /// True North with its sign turned.
    pub internal_x_axis_turn_degrees: f64,
}

impl SiteLocation {
    /// From a decoded georeference; `None` when an angle is not finite or out
    /// of range (fail closed).
    pub fn from_georeference(g: &crate::georeference::Georeference) -> Option<Self> {
        let (latitude, longitude) = (g.latitude, g.longitude);
        if !latitude.is_finite()
            || !longitude.is_finite()
            || !g.true_north.is_finite()
            || latitude.abs() > 90.0
            || longitude.abs() > 180.0
        {
            return None;
        }
        let (sin, cos) = g.true_north.to_radians().sin_cos();
        // `+ 0.0` turns a negative zero (an unturned site, an origin at zero)
        // into a positive one, so it prints and serialises as `0`.
        Some(Self {
            name: Some(g.location_name.clone()).filter(|n| !n.is_empty()),
            latitude_degrees: latitude,
            longitude_degrees: longitude,
            internal_origin_in_shared_feet: g.origin_shared.map(|v| v / FT + 0.0),
            internal_x_axis_turn_degrees: (-sin).atan2(cos).to_degrees() + 0.0,
        })
    }
}

impl RevitFile {
    /// The project's active site, or `None` when the file holds none this
    /// reader reads: a family, or records that are missing or out of range.
    pub fn site_location(&mut self) -> Option<SiteLocation> {
        SiteLocation::from_georeference(&crate::georeference::read(self)?)
    }
}
