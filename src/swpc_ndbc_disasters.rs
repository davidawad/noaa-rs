//! Typed convenience methods for SWPC, NDBC, and archived disaster data.

use crate::{Client, Error};
use serde_json::Value;

/// Manifest entries added by the combined SWPC, NDBC, and disasters family.
pub const ENDPOINTS_JSON: &str = include_str!("../endpoints.d/swpc_ndbc_disasters.json");

/// A documented NDBC realtime2 product file type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Realtime2FileType {
    /// Standard meteorological observations.
    Meteorological,
    /// Meteorological observations from drifting buoys.
    Drift,
    /// Continuous winds observations.
    ContinuousWind,
    /// Spectral wave summary.
    SpectralWaveSummary,
    /// Raw spectral wave observations.
    RawSpectralWave,
    /// Spectral wave direction using alpha1.
    SpectralWaveAlpha1,
    /// Spectral wave direction using alpha2.
    SpectralWaveAlpha2,
    /// Spectral wave data using r1.
    SpectralWaveR1,
    /// Spectral wave data using r2.
    SpectralWaveR2,
    /// Acoustic Doppler current profiler observations.
    AcousticDopplerProfiler,
}

impl Realtime2FileType {
    fn extension(self) -> &'static str {
        match self {
            Self::Meteorological => "txt",
            Self::Drift => "drift",
            Self::ContinuousWind => "cwind",
            Self::SpectralWaveSummary => "spec",
            Self::RawSpectralWave => "data_spec",
            Self::SpectralWaveAlpha1 => "swdir",
            Self::SpectralWaveAlpha2 => "swdir2",
            Self::SpectralWaveR1 => "swr1",
            Self::SpectralWaveR2 => "swr2",
            Self::AcousticDopplerProfiler => "adcp",
        }
    }
}

/// Fetch one JSON product from the public SWPC JSON tree.
///
/// `path` is relative to `https://services.swpc.noaa.gov/` and should name a
/// JSON product, such as `products/noaa-planetary-k-index.json`.
///
/// # Errors
/// Returns an error if the request fails or the selected product is not JSON.
pub fn swpc_json_product(client: &Client, path: &str) -> Result<Value, Error> {
    client.call("swpc.json-product", &serde_json::json!({ "path": path }))
}

/// Fetch an NDBC realtime2 station file in its original fixed-column layout.
///
/// The returned text includes the provider's comment header and observations.
///
/// # Errors
/// Returns an error if the station file cannot be retrieved.
pub fn ndbc_realtime2(client: &Client, station: &str) -> Result<String, Error> {
    ndbc_realtime2_file(client, station, Realtime2FileType::Meteorological)
}

/// Fetch an NDBC realtime2 station file in its provider-specific text layout.
///
/// The returned file includes any provider header and observations. Product
/// file extensions are selected through [`Realtime2FileType`].
///
/// # Errors
/// Returns an error if the station file cannot be retrieved.
pub fn ndbc_realtime2_file(
    client: &Client,
    station: &str,
    file_type: Realtime2FileType,
) -> Result<String, Error> {
    let file = format!("{station}.{}", file_type.extension());
    text_response(client.call("ndbc.realtime2-file", &serde_json::json!({ "file": file }))?)
}

/// Fetch NDBC's station metadata table in its original delimited text format.
///
/// # Errors
/// Returns an error if the station table cannot be retrieved.
pub fn ndbc_station_table(client: &Client) -> Result<String, Error> {
    text_response(client.call("ndbc.station-table", &serde_json::json!({}))?)
}

/// Fetch NOAA's archived 1980–2024 Billion-Dollar Disasters CSV.
///
/// The dataset is archived and NOAA has announced that it will receive no
/// updates beyond calendar year 2024.
///
/// # Errors
/// Returns an error if the archive cannot be retrieved.
pub fn billion_dollar_disasters(client: &Client) -> Result<String, Error> {
    text_response(client.call("disasters.billion-dollar-archive", &serde_json::json!({}))?)
}

fn text_response(value: Value) -> Result<String, Error> {
    match value {
        Value::String(text) => Ok(text),
        _ => Err(Error::message("expected a text response from NOAA")),
    }
}

#[cfg(test)]
mod tests {
    use super::Realtime2FileType;

    #[test]
    fn ndbc_realtime2_file_types_map_to_documented_extensions() {
        let extensions = [
            (Realtime2FileType::Meteorological, "txt"),
            (Realtime2FileType::Drift, "drift"),
            (Realtime2FileType::ContinuousWind, "cwind"),
            (Realtime2FileType::SpectralWaveSummary, "spec"),
            (Realtime2FileType::RawSpectralWave, "data_spec"),
            (Realtime2FileType::SpectralWaveAlpha1, "swdir"),
            (Realtime2FileType::SpectralWaveAlpha2, "swdir2"),
            (Realtime2FileType::SpectralWaveR1, "swr1"),
            (Realtime2FileType::SpectralWaveR2, "swr2"),
            (Realtime2FileType::AcousticDopplerProfiler, "adcp"),
        ];
        for (file_type, extension) in extensions {
            assert_eq!(file_type.extension(), extension);
        }
    }
}
