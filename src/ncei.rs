//! Typed parameter models and request methods for NOAA's NCEI data services.

use crate::{Client, Error};
use serde::Serialize;
use serde_json::Value;

/// Endpoint metadata embedded for this family.
pub const ENDPOINTS_JSON: &str = include_str!("../endpoints.d/ncei.json");

/// Optional filters accepted by NCEI CDO v2 collection routes.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CdoListParams {
    /// Resource identifier filter, when supported by the route.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Dataset identifier filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datasetid: Option<String>,
    /// Data type identifier filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datatypeid: Option<String>,
    /// Location identifier filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locationid: Option<String>,
    /// Inclusive start date in `YYYY-MM-DD` form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub startdate: Option<String>,
    /// Inclusive end date in `YYYY-MM-DD` form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enddate: Option<String>,
    /// Field used to sort results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sortfield: Option<String>,
    /// Sort direction, normally `asc` or `desc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sortorder: Option<String>,
    /// Maximum number of results; the CDO service default is 25.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Number of results to skip; the service default is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// Request all supported fields using CDO's `*` parameter.
    #[serde(rename = "*", skip_serializing_if = "Option::is_none")]
    pub include_all: Option<bool>,
}

/// Filters accepted by NCEI CDO v2's observations route.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CdoDataParams {
    /// Dataset identifier, such as `GHCND`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datasetid: Option<String>,
    /// Data type identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datatypeid: Option<String>,
    /// Station identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stationid: Option<String>,
    /// Location identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locationid: Option<String>,
    /// Inclusive start date in `YYYY-MM-DD` form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub startdate: Option<String>,
    /// Inclusive end date in `YYYY-MM-DD` form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enddate: Option<String>,
    /// Measurement units, either `standard` or `metric`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<String>,
    /// Maximum number of observations; the CDO service default is 25.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Number of observations to skip; the service default is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// Include metadata in the response; the service default is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub includemetadata: Option<bool>,
}

/// Filters accepted by the NCEI Access Data Service records route.
#[derive(Clone, Debug, Default, Serialize)]
pub struct AdsDataParams {
    /// Dataset identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset: Option<String>,
    /// Comma-separated station identifiers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stations: Option<String>,
    /// Start date in the service's accepted date format.
    #[serde(rename = "startDate", skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date in the service's accepted date format.
    #[serde(rename = "endDate", skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Comma-separated data type identifiers.
    #[serde(rename = "dataTypes", skip_serializing_if = "Option::is_none")]
    pub data_types: Option<String>,
    /// Response format; defaults to the service's default format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Units selection, when supported by the dataset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<String>,
    /// Include attributes; service default is false.
    #[serde(rename = "includeAttributes", skip_serializing_if = "Option::is_none")]
    pub include_attributes: Option<bool>,
    /// Include station name; service default is false.
    #[serde(rename = "includeStationName", skip_serializing_if = "Option::is_none")]
    pub include_station_name: Option<bool>,
    /// Include station location; service default is false.
    #[serde(
        rename = "includeStationLocation",
        skip_serializing_if = "Option::is_none"
    )]
    pub include_station_location: Option<bool>,
    /// Include latitude and longitude; service default is false.
    #[serde(rename = "includeLatLon", skip_serializing_if = "Option::is_none")]
    pub include_lat_lon: Option<bool>,
    /// Bounding box filter in the service's accepted format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<String>,
}

/// Search filters shared by NCEI Access Data Service search routes.
#[derive(Clone, Debug, Default, Serialize)]
pub struct SearchParams {
    /// Dataset identifier filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset: Option<String>,
    /// Start date filter.
    #[serde(rename = "startDate", skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date filter.
    #[serde(rename = "endDate", skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Bounding box filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<String>,
    /// Spatial extent filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extent: Option<String>,
    /// Station identifier filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stations: Option<String>,
    /// Result limit; service default is endpoint-defined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Result offset; service default is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// Response format; defaults to JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

/// Additional filters accepted by NCEI dataset search.
#[derive(Clone, Debug, Default, Serialize)]
pub struct SearchDatasetsParams {
    /// Dataset identifier filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset: Option<String>,
    /// Start date filter.
    #[serde(rename = "startDate", skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date filter.
    #[serde(rename = "endDate", skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Bounding box filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<String>,
    /// Spatial extent filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extent: Option<String>,
    /// Free text query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Keyword filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// Availability filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// Result limit; service default is endpoint-defined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Result offset; service default is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// Response format; defaults to JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

fn request<P: Serialize>(client: &Client, endpoint: &str, params: &P) -> Result<Value, Error> {
    let params = serde_json::to_value(params)?;
    client.call(endpoint, &params)
}

/// Fetch observations from NCEI CDO v2 using typed filters.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_data(client: &Client, params: &CdoDataParams) -> Result<Value, Error> {
    request(client, "ncei.cdo.data", params)
}

/// Fetch data category records from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_datacategories(client: &Client, params: &CdoListParams) -> Result<Value, Error> {
    request(client, "ncei.cdo.datacategories", params)
}

/// Fetch one data category record from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_datacategory(client: &Client, id: &str) -> Result<Value, Error> {
    request(client, "ncei.cdo.datacategories.by-id", &IdParam { id })
}

/// Fetch dataset records from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_datasets(client: &Client, params: &CdoListParams) -> Result<Value, Error> {
    request(client, "ncei.cdo.datasets", params)
}

/// Fetch one dataset record from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_dataset(client: &Client, id: &str) -> Result<Value, Error> {
    request(client, "ncei.cdo.datasets.by-id", &IdParam { id })
}

/// Fetch data type records from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_datatypes(client: &Client, params: &CdoListParams) -> Result<Value, Error> {
    request(client, "ncei.cdo.datatypes", params)
}

/// Fetch one data type record from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_datatype(client: &Client, id: &str) -> Result<Value, Error> {
    request(client, "ncei.cdo.datatypes.by-id", &IdParam { id })
}

/// Fetch location category records from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_locationcategories(client: &Client, params: &CdoListParams) -> Result<Value, Error> {
    request(client, "ncei.cdo.locationcategories", params)
}

/// Fetch one location category record from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_locationcategory(client: &Client, id: &str) -> Result<Value, Error> {
    request(client, "ncei.cdo.locationcategories.by-id", &IdParam { id })
}

/// Fetch location records from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_locations(client: &Client, params: &CdoListParams) -> Result<Value, Error> {
    request(client, "ncei.cdo.locations", params)
}

/// Fetch one location record from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_location(client: &Client, id: &str) -> Result<Value, Error> {
    request(client, "ncei.cdo.locations.by-id", &IdParam { id })
}

/// Fetch station records from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_stations(client: &Client, params: &CdoListParams) -> Result<Value, Error> {
    request(client, "ncei.cdo.stations", params)
}

/// Fetch one station record from NCEI CDO v2.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn cdo_station(client: &Client, id: &str) -> Result<Value, Error> {
    request(client, "ncei.cdo.stations.by-id", &IdParam { id })
}

/// Fetch records from the NCEI Access Data Service.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn ads_data(client: &Client, params: &AdsDataParams) -> Result<Value, Error> {
    request(client, "ncei.ads.data", params)
}

/// Search NCEI station and dataset records.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn search_data(client: &Client, params: &SearchParams) -> Result<Value, Error> {
    request(client, "ncei.search.data", params)
}

/// Search NCEI dataset metadata.///
/// # Errors
/// Returns an error if serialization, authentication, the request, or response decoding fails.
pub fn search_datasets(client: &Client, params: &SearchDatasetsParams) -> Result<Value, Error> {
    request(client, "ncei.search.datasets", params)
}

#[derive(Serialize)]
struct IdParam<'a> {
    id: &'a str,
}
