//! NOAA Weather API endpoint metadata and the upstream typed client.
//!
//! `noaa_weather_client` 2.x supplies typed methods for every listed route;
//! this module re-exports its client, endpoint handles, query types, and models.

/// Endpoint metadata embedded for this family.
pub const ENDPOINTS_JSON: &str = include_str!("../endpoints.d/weather.json");

/// Re-export of the maintained typed `api.weather.gov` client.
pub use noaa_weather_client::*;
