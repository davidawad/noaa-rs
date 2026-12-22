//! Typed endpoint access for the CO-OPS Tides and Currents APIs.

use crate::{Client, Error};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::json;

/// The CO-OPS endpoint manifest fragment embedded in this crate.
pub const ENDPOINTS_JSON: &str = include_str!("../endpoints.d/coops.json");

/// Query options shared by CO-OPS datagetter products.
#[derive(Clone, Debug, Default, Serialize)]
pub struct DataParams {
    /// NOAA station identifier.
    pub station: String,
    /// Start date in a format accepted by CO-OPS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_date: Option<String>,
    /// End date in a format accepted by CO-OPS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Relative date selector: today, latest, or recent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Number of hours (or years for daily maxima/minima) to retrieve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<u32>,
    /// Time zone; defaults to GMT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Unit system; defaults to English.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<String>,
    /// Reference datum required for most water level products.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datum: Option<String>,
    /// Product interval selector.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    /// Current meter bin number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bin: Option<u32>,
    /// Include current echo intensity/correlation fields when set to detailed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expand: Option<String>,
    /// Current prediction velocity format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vel_type: Option<String>,
    /// Client application name for NOAA request logs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<String>,
    /// Output encoding; defaults to JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

/// Filters accepted when listing CO-OPS stations.
#[derive(Clone, Debug, Default, Serialize)]
pub struct StationsParams {
    /// Station category such as waterlevels, currents, or met.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Measurement units for applicable metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<String>,
    /// Comma-separated resources to include in station records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expand: Option<String>,
    /// Two-letter state or region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Station program or organization affiliation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliation: Option<String>,
    /// Filter for PORTS stations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ons: Option<bool>,
    /// Filter for tide-prediction stations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tidepredictions: Option<bool>,
    /// Output encoding; defaults to JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

/// Query options for CO-OPS metadata resources.
#[derive(Clone, Debug, Default, Serialize)]
pub struct MetadataParams {
    /// Unit system for applicable measurements.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<String>,
    /// Comma-separated metadata expansion resources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expand: Option<String>,
    /// Nearby station search radius in miles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// Current-meter bin number for harmonic constituents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bin: Option<u32>,
    /// Output encoding; defaults to JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

fn data<T: DeserializeOwned>(client: &Client, id: &str, params: &DataParams) -> Result<T, Error> {
    let mut values = serde_json::to_value(params)?;
    let object = values
        .as_object_mut()
        .ok_or_else(|| Error::message("CO-OPS parameters must serialize as an object"))?;
    let product = id
        .strip_prefix("coops.data.")
        .ok_or_else(|| Error::message("invalid CO-OPS data endpoint id"))?;
    object.insert("product".to_owned(), json!(product));
    object.insert(
        "format".to_owned(),
        json!(params.format.as_deref().unwrap_or("json")),
    );
    object.insert(
        "units".to_owned(),
        json!(params.units.as_deref().unwrap_or("english")),
    );
    object.insert(
        "time_zone".to_owned(),
        json!(params.time_zone.as_deref().unwrap_or("gmt")),
    );
    client.call_typed(id, &values)
}

macro_rules! data_methods { ($($name:ident => $product:literal),+ $(,)?) => {$(
    /// Retrieve the named CO-OPS datagetter product with typed query options.
    ///
    /// # Errors
    /// Returns an error when the request fails or NOAA returns an invalid response.
    pub fn $name<T: DeserializeOwned>(client: &Client, params: &DataParams) -> Result<T, Error> {
        data(client, concat!("coops.data.", $product), params)
    }
 )+}; }

data_methods! {
    water_level => "water_level",
    hourly_height => "hourly_height",
    high_low => "high_low",
    daily_mean => "daily_mean",
    daily_max_min => "daily_max_min",
    monthly_mean => "monthly_mean",
    one_minute_water_level => "one_minute_water_level",
    predictions => "predictions",
    air_gap => "air_gap",
    air_temperature => "air_temperature",
    water_temperature => "water_temperature",
    wind => "wind",
    air_pressure => "air_pressure",
    conductivity => "conductivity",
    visibility => "visibility",
    humidity => "humidity",
    salinity => "salinity",
    currents => "currents",
    currents_predictions => "currents_predictions",
    currents_survey => "currents_survey",
    currents_header => "currents_header",
    ofs_water_level => "ofs_water_level",
    partner_water_level => "partner_water_level",
}

/// Retrieve a station collection with optional filters.
///
/// # Errors
/// Returns an error when the request fails or NOAA returns an invalid response.
pub fn stations<T: DeserializeOwned>(client: &Client, params: &StationsParams) -> Result<T, Error> {
    let mut values = serde_json::to_value(params)?;
    values["format"] = json!(params.format.as_deref().unwrap_or("json"));
    client.call_typed("coops.metadata.stations", &values)
}

/// Retrieve one station record and optional expanded resources.
///
/// # Errors
/// Returns an error when the request fails or NOAA returns an invalid response.
pub fn station<T: DeserializeOwned>(
    client: &Client,
    station: &str,
    params: &MetadataParams,
) -> Result<T, Error> {
    metadata(client, "coops.metadata.station", params, Some(station))
}

fn metadata<T: DeserializeOwned>(
    client: &Client,
    id: &str,
    params: &MetadataParams,
    station: Option<&str>,
) -> Result<T, Error> {
    let mut values = serde_json::to_value(params)?;
    let object = values
        .as_object_mut()
        .ok_or_else(|| Error::message("CO-OPS metadata parameters must serialize as an object"))?;
    object.insert(
        "format".to_owned(),
        json!(params.format.as_deref().unwrap_or("json")),
    );
    object.insert(
        "units".to_owned(),
        json!(params.units.as_deref().unwrap_or("english")),
    );
    if let Some(station) = station {
        object.insert("station".to_owned(), json!(station));
    }
    client.call_typed(id, &values)
}

macro_rules! metadata_resources { ($($name:ident => $resource:literal),+ $(,)?) => {$(
    /// Retrieve the named station metadata resource.
    ///
    /// # Errors
    /// Returns an error when the request fails or NOAA returns an invalid response.
    pub fn $name<T: DeserializeOwned>(client: &Client, station: &str, params: &MetadataParams) -> Result<T, Error> {
        metadata(client, concat!("coops.metadata.", $resource), params, Some(station))
    }
 )+}; }

metadata_resources! {
    datums => "datums",
    supersededdatums => "supersededdatums",
    harcon => "harcon",
    sensors => "sensors",
    details => "details",
    notices => "notices",
    disclaimers => "disclaimers",
    benchmarks => "benchmarks",
    tidepredoffsets => "tidepredoffsets",
    floodlevels => "floodlevels",
    bins => "bins",
    deployments => "deployments",
    currentpredictionoffsets => "currentpredictionoffsets",
    products => "products",
    nearby => "nearby",
}

/// Filters accepted by the PORTS station metadata collection.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PortsStationsParams {
    /// PORTS identifier such as `cs` for Charleston Harbor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ports: Option<String>,
    /// Output encoding; defaults to JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

/// Retrieve the PORTS system metadata collection.
///
/// # Errors
/// Returns an error when the request fails or NOAA returns an invalid response.
pub fn ports<T: DeserializeOwned>(client: &Client) -> Result<T, Error> {
    client.call_typed("coops.metadata.ports", &json!({"format": "json"}))
}

/// Retrieve PORTS stations, optionally filtered by PORTS identifier.
///
/// # Errors
/// Returns an error when the request fails or NOAA returns an invalid response.
pub fn ports_stations<T: DeserializeOwned>(
    client: &Client,
    params: &PortsStationsParams,
) -> Result<T, Error> {
    let mut values = serde_json::to_value(params)?;
    values["format"] = json!(params.format.as_deref().unwrap_or("json"));
    client.call_typed("coops.metadata.portsstations", &values)
}

/// Retrieve the PORTS plot metadata collection.
///
/// # Errors
/// Returns an error when the request fails or NOAA returns an invalid response.
pub fn ports_plots<T: DeserializeOwned>(client: &Client) -> Result<T, Error> {
    client.call_typed("coops.metadata.portsplots", &json!({"format": "json"}))
}

/// Retrieve PORTS plot metadata for one station.
///
/// # Errors
/// Returns an error when the request fails or NOAA returns an invalid response.
pub fn ports_plot<T: DeserializeOwned>(client: &Client, station: &str) -> Result<T, Error> {
    client.call_typed(
        "coops.metadata.portsplot",
        &json!({"station": station, "format": "json"}),
    )
}

/// Retrieve the CO-OPS service operating mode.
///
/// # Errors
/// Returns an error when the request fails or NOAA returns an invalid response.
pub fn mode<T: DeserializeOwned>(client: &Client) -> Result<T, Error> {
    client.call_typed("coops.metadata.mode", &json!({"format": "json"}))
}
