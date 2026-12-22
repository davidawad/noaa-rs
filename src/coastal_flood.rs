//! Endpoint definitions and client behavior for the coastal flood family.

/// Endpoint metadata embedded for this family.
pub const ENDPOINTS_JSON: &str = include_str!("../endpoints.d/coastal_flood.json");

use serde_json::json;

/// Queries NOAA OCM sea-level-rise polygons for point inundation at a rise height.
///
/// # Errors
/// Returns an error for invalid parameters, request failures, or malformed responses.
pub fn slr_contains_point(
    feet: u8,
    latitude: f64,
    longitude: f64,
) -> Result<(bool, String), crate::Error> {
    if !matches!(feet, 1..=6)
        || !latitude.is_finite()
        || !longitude.is_finite()
        || !(-90.0..=90.0).contains(&latitude)
        || !(-180.0..=180.0).contains(&longitude)
    {
        return Err(crate::Error::message(
            "invalid NOAA OCM SLR query parameters",
        ));
    }
    let endpoint = format!(
        "https://www.coast.noaa.gov/arcgis/rest/services/dc_slr/slr_{feet}ft/MapServer/0/query"
    );
    let geometry = json!({"x":longitude,"y":latitude,"spatialReference":{"wkid":4326}}).to_string();
    let mut url =
        reqwest::Url::parse(&endpoint).map_err(|error| crate::Error::message(error.to_string()))?;
    url.query_pairs_mut()
        .append_pair("geometry", &geometry)
        .append_pair("geometryType", "esriGeometryPoint")
        .append_pair("inSR", "4326")
        .append_pair("spatialRel", "esriSpatialRelIntersects")
        .append_pair("outFields", "OBJECTID")
        .append_pair("returnGeometry", "false")
        .append_pair("f", "json");
    let source_url = url.to_string();
    let response: serde_json::Value = reqwest::blocking::Client::new()
        .get(&source_url)
        .send()?
        .error_for_status()?
        .json()?;
    let features = response["features"]
        .as_array()
        .ok_or_else(|| crate::Error::message("NOAA OCM response omitted features"))?;
    Ok((!features.is_empty(), source_url))
}
