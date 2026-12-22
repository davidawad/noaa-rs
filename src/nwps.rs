//! Endpoint definitions and client behavior for the nwps family.

/// Endpoint metadata embedded for this family.
pub const ENDPOINTS_JSON: &str = include_str!("../endpoints.d/nwps.json");

use serde_json::Value;

/// A nearby NWPS gauge with its current observed and published flood stages.
#[derive(Clone, Debug, PartialEq)]
pub struct Gauge {
    /// NOAA location identifier.
    pub lid: String,
    /// Gauge display name.
    pub name: String,
    /// Gauge latitude in WGS84.
    pub latitude: f64,
    /// Gauge longitude in WGS84.
    pub longitude: f64,
    /// Great-circle distance from the requested point, in kilometers.
    pub distance_km: f64,
    /// Latest observed primary stage.
    pub current_stage: f64,
    /// Published minor/moderate/major flood stage, falling back to action stage.
    pub flood_stage: f64,
    /// Unit reported for the observed stage.
    pub stage_unit: String,
    /// Latest observation timestamp.
    pub observed_at: String,
    /// Flood category reported for the observation.
    pub flood_category: String,
    /// Bounded gauge listing URL used for discovery.
    pub source_url: String,
}

/// Finds the nearest gauge with a usable current observation and flood stage.
///
/// # Errors
/// Returns an error for invalid coordinates, request failures, missing gauges,
/// or missing stage metadata.
pub fn nearest_gauge(latitude: f64, longitude: f64) -> Result<Gauge, crate::Error> {
    if !latitude.is_finite()
        || !longitude.is_finite()
        || !(-90.0..=90.0).contains(&latitude)
        || !(-180.0..=180.0).contains(&longitude)
    {
        return Err(crate::Error::message("NOAA gauge coordinates are invalid"));
    }
    let http = reqwest::blocking::Client::builder()
        .user_agent("noaa-rs/0.1 (NWPS client)")
        .timeout(std::time::Duration::from_secs(30))
        .build()?;
    let mut url = reqwest::Url::parse("https://api.water.noaa.gov/nwps/v1/gauges")
        .map_err(|error| crate::Error(error.to_string()))?;
    url.query_pairs_mut()
        .append_pair("bbox.xmin", &(longitude - 1.0).to_string())
        .append_pair("bbox.ymin", &(latitude - 1.0).to_string())
        .append_pair("bbox.xmax", &(longitude + 1.0).to_string())
        .append_pair("bbox.ymax", &(latitude + 1.0).to_string())
        .append_pair("srid", "EPSG_4326");
    let source_url = url.to_string();
    let response: Value = http.get(&source_url).send()?.error_for_status()?.json()?;
    let gauges = response["gauges"]
        .as_array()
        .ok_or_else(|| crate::Error::message("NOAA NWPS response omitted gauges"))?;
    let nearest = gauges
        .iter()
        .filter_map(|gauge| {
            let stage = gauge.pointer("/status/observed/primary")?.as_f64()?;
            let lat = gauge["latitude"].as_f64()?;
            let lon = gauge["longitude"].as_f64()?;
            (stage.is_finite() && stage > -999.0)
                .then(|| (distance_km(latitude, longitude, lat, lon), gauge, stage))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .ok_or_else(|| {
            crate::Error::message(
                "NOAA NWPS returned no gauge with a current observed stage within 1 degree",
            )
        })?;
    let (distance_km, gauge, current_stage) = nearest;
    let lid = gauge["lid"]
        .as_str()
        .ok_or_else(|| crate::Error::message("NOAA NWPS response omitted lid"))?;
    let metadata: Value = http
        .get(format!("https://api.water.noaa.gov/nwps/v1/gauges/{lid}"))
        .send()?
        .error_for_status()?
        .json()?;
    let flood_stage = ["minor", "moderate", "major", "action"]
        .iter()
        .filter_map(|category| {
            metadata
                .pointer(&format!("/flood/categories/{category}/stage"))?
                .as_f64()
        })
        .find(|stage| stage.is_finite() && *stage > -999.0)
        .ok_or_else(|| crate::Error::message("NOAA NWPS response omitted flood stage"))?;
    Ok(Gauge {
        lid: lid.to_owned(),
        name: gauge["name"].as_str().unwrap_or("unnamed gauge").to_owned(),
        latitude: gauge["latitude"].as_f64().unwrap_or(latitude),
        longitude: gauge["longitude"].as_f64().unwrap_or(longitude),
        distance_km,
        current_stage,
        flood_stage,
        stage_unit: gauge
            .pointer("/status/observed/primaryUnit")
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
            .unwrap_or("unknown")
            .to_owned(),
        observed_at: gauge
            .pointer("/status/observed/validTime")
            .and_then(Value::as_str)
            .unwrap_or("unknown time")
            .to_owned(),
        flood_category: gauge
            .pointer("/status/observed/floodCategory")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned(),
        source_url,
    })
}

fn distance_km(lat: f64, lon: f64, other_lat: f64, other_lon: f64) -> f64 {
    let (lat1, lat2) = (lat.to_radians(), other_lat.to_radians());
    let (dlat, dlon) = (
        (other_lat - lat).to_radians(),
        (other_lon - lon).to_radians(),
    );
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    6_371.0 * 2.0 * h.sqrt().atan2((1.0 - h).sqrt())
}
