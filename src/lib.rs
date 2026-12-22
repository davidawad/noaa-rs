//! Manifest-driven access to public NOAA data services through one client.

pub mod coastal_flood;
pub mod coops;
pub mod dates;
pub mod disasters;
pub mod ncei;
pub mod ndbc;
pub mod nwps;
pub mod nwps_flood;
pub mod swpc;
pub mod swpc_ndbc_disasters;
pub mod weather;

use base64::Engine;
use reqwest::blocking::Client as HttpClient;
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

/// Maintained upstream typed client for the full weather.gov API surface.
pub use noaa_weather_client as weather_client;

const ENDPOINTS: &str = include_str!(concat!(env!("OUT_DIR"), "/endpoints.json"));
const USER_AGENT: &str = "noaa-rs/0.1 (manifest-driven NOAA data client)";

/// A NOAA request or response error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(String);

impl Error {
    pub(crate) fn message(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self(error.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self(error.to_string())
    }
}

/// A manifest entry describing one callable API endpoint.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Endpoint {
    /// Stable identifier used by `noaa call`.
    pub id: String,
    /// Human-readable NOAA service or API family.
    pub service: String,
    /// HTTP method used by the endpoint.
    pub method: String,
    /// Path relative to the service base URL; `{name}` segments are parameters.
    pub path: String,
    /// Accepted path and query parameter names.
    pub params: Vec<String>,
    /// Authentication requirement or `none`.
    pub auth: String,
    /// Typical update frequency.
    pub cadence: String,
    /// Expected response shape.
    pub output_shape: String,
    /// Data-use and attribution terms.
    pub terms: String,
    /// Safe representative parameters used by `noaa live-matrix`.
    #[serde(default)]
    pub example_params: Value,
    /// Dated explanation for an endpoint currently rejected by its upstream.
    #[serde(default)]
    pub known_upstream: Option<String>,
}

impl Endpoint {
    /// Name of the environment variable that holds this endpoint's credential.
    ///
    /// Parsed from the manifest `auth` field (for example
    /// `header:token: NOAA_CDO_TOKEN`); `None` for keyless endpoints.
    #[must_use]
    pub fn credential_env(&self) -> Option<&str> {
        self.auth
            .rsplit(|c: char| c.is_whitespace() || c == ':')
            .next()
            .filter(|name| {
                !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            })
    }
}

/// Return every endpoint described in the embedded manifest.
///
/// # Errors
/// Returns an error if the embedded manifest is malformed.
pub fn endpoints() -> Result<Vec<Endpoint>, Error> {
    Ok(serde_json::from_str(ENDPOINTS)?)
}

/// Return the endpoint with a matching stable identifier.
///
/// # Errors
/// Returns an error if the manifest is malformed or the identifier is unknown.
pub fn endpoint(id: &str) -> Result<Endpoint, Error> {
    endpoints()?
        .into_iter()
        .find(|entry| entry.id == id)
        .ok_or_else(|| Error(format!("unknown endpoint id: {id}")))
}

/// A blocking client for the NOAA endpoints listed in `endpoints.json`.
#[derive(Clone, Debug)]
pub struct Client {
    http: HttpClient,
}

impl Client {
    /// Construct a client with a descriptive user agent and bounded timeout.
    ///
    /// # Errors
    /// Returns an error if the HTTP client cannot be constructed.
    pub fn new() -> Result<Self, Error> {
        let http = HttpClient::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(60))
            .build()?;
        Ok(Self { http })
    }

    /// Execute an endpoint using JSON path and query parameters.
    ///
    /// Path parameters are percent-encoded by the HTTP URL builder. All other
    /// supplied values become query parameters. For CDO, set `NOAA_CDO_TOKEN`.
    ///
    /// # Errors
    /// Returns an error for an unknown endpoint, invalid parameters, request
    /// failures, non-success HTTP responses, or invalid JSON responses.
    pub fn call(&self, id: &str, params: &Value) -> Result<Value, Error> {
        let endpoint = endpoint(id)?;
        let mut path = endpoint.path.clone();
        let mut query = BTreeMap::new();
        let is_post = endpoint.method == "POST";
        let values = params
            .as_object()
            .ok_or_else(|| Error("params must be a JSON object".to_owned()))?;
        for (name, value) in values {
            if !endpoint
                .params
                .iter()
                .any(|allowed| allowed == name || allowed == "*")
            {
                return Err(Error(format!("unsupported parameter {name:?} for {id}")));
            }
            let rendered = if is_post { None } else { Some(scalar(value)?) };
            let placeholder = format!("{{{name}}}");
            if path.contains(&placeholder) {
                let rendered = rendered
                    .as_deref()
                    .ok_or_else(|| Error(format!("POST path parameter {name:?} must be scalar")))?;
                let rendered = normalize_path_parameter(&endpoint.id, values, name, rendered);
                let path_value = if name == "path" {
                    rendered
                        .split('/')
                        .map(encode_path_segment)
                        .collect::<Vec<_>>()
                        .join("/")
                } else {
                    encode_path_segment(&rendered)
                };
                path = path.replace(&placeholder, &path_value);
            } else if let Some(rendered) = rendered {
                query.insert(name.clone(), rendered);
            }
        }
        if path.contains('{') {
            return Err(Error(format!("missing path parameter for endpoint {id}")));
        }
        let (base, auth) = service_base(&endpoint.service)?;
        let url = format!("{base}{path}");
        let method = Method::from_bytes(endpoint.method.as_bytes())
            .map_err(|error| Error(format!("invalid method for endpoint {id}: {error}")))?;
        let mut request = self.http.request(method, url);
        if is_post {
            request = request.json(params);
        } else {
            request = request.query(&query);
        }
        if auth {
            let token = std::env::var("NOAA_CDO_TOKEN")
                .map_err(|_| Error("NOAA_CDO_TOKEN is required for NCEI CDO v2".to_owned()))?;
            request = request.header("token", token);
        }
        let response = request.send()?.error_for_status()?;
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned();
        response_value(&content_type, &response.bytes()?)
    }

    /// Execute an endpoint and deserialize its response into the caller's type.
    ///
    /// This is useful when a downstream application owns a stable response
    /// model for a particular NOAA product.
    ///
    /// # Errors
    /// Returns an error if the request fails or the response cannot be decoded.
    pub fn call_typed<T: DeserializeOwned>(&self, id: &str, params: &Value) -> Result<T, Error> {
        Ok(serde_json::from_value(self.call(id, params)?)?)
    }
}

fn normalize_path_parameter(
    endpoint_id: &str,
    params: &serde_json::Map<String, Value>,
    name: &str,
    rendered: &str,
) -> String {
    if endpoint_id == "weather.products.latest"
        && name == "location_id"
        && params.get("type_id").and_then(Value::as_str) == Some("TAF")
    {
        rendered.strip_prefix('K').unwrap_or(rendered).to_owned()
    } else {
        rendered.to_owned()
    }
}

fn scalar(value: &Value) -> Result<String, Error> {
    match value {
        Value::String(value) => Ok(value.clone()),
        Value::Number(_) | Value::Bool(_) => Ok(value.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => Err(Error(
            "parameter values must be strings, numbers, or booleans".to_owned(),
        )),
    }
}

fn response_value(content_type: &str, body: &[u8]) -> Result<Value, Error> {
    let text = std::str::from_utf8(body).ok();
    if content_type.contains("json")
        || text
            .map(str::trim_start)
            .and_then(|text| text.chars().next())
            .is_some_and(|first| matches!(first, '{' | '['))
    {
        return Ok(serde_json::from_slice(body)?);
    }
    if content_type.starts_with("text/")
        || content_type.contains("xml")
        || content_type.contains("svg")
    {
        let text =
            text.ok_or_else(|| Error(format!("response is not valid UTF-8: {content_type}")))?;
        return Ok(Value::String(text.to_owned()));
    }
    Ok(serde_json::json!({
        "content_type": content_type,
        "encoding": "base64",
        "data": base64::engine::general_purpose::STANDARD.encode(body),
    }))
}

fn encode_path_segment(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b',') {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 0x0F)]));
        }
    }
    encoded
}

fn service_base(service: &str) -> Result<(&'static str, bool), Error> {
    match service {
        "api.weather.gov" => Ok(("https://api.weather.gov", false)),
        "NCEI CDO v2" => Ok(("https://www.ncei.noaa.gov/cdo-web/api/v2", true)),
        "NCEI Access Data Service"
        | "NCEI Access Data Service Search"
        | "NOAA Billion-Dollar Disasters" => Ok(("https://www.ncei.noaa.gov", false)),
        "CO-OPS Tides and Currents" | "CO-OPS Metadata API" => {
            Ok(("https://api.tidesandcurrents.noaa.gov", false))
        }
        "NWPS water API" => Ok(("https://api.water.noaa.gov", false)),
        "NOAA OCM sea level rise" | "NOAA OCM coastal flood services" => {
            Ok(("https://coast.noaa.gov", false))
        }
        "SWPC space weather JSON" => Ok(("https://services.swpc.noaa.gov", false)),
        "NDBC buoy realtime" | "NDBC station metadata" => Ok(("https://www.ndbc.noaa.gov", false)),
        "nowCOAST GeoServer OGC" => Ok(("https://nowcoast.noaa.gov", false)),
        _ => Err(Error(format!("unknown NOAA service: {service}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_has_unique_ids_and_resolvable_services() {
        let entries = endpoints().expect("embedded endpoint manifest parses");
        let mut ids = entries
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), entries.len(), "endpoint identifiers are unique");
        for entry in entries {
            assert!(service_base(&entry.service).is_ok(), "{}", entry.id);
        }
    }

    #[test]
    fn credential_env_is_parsed_from_the_auth_field() {
        let entries = endpoints().expect("embedded endpoint manifest parses");
        for entry in &entries {
            let expected = entry
                .id
                .starts_with("ncei.cdo.")
                .then_some("NOAA_CDO_TOKEN");
            assert_eq!(entry.credential_env(), expected, "{}", entry.id);
        }
    }

    #[test]
    fn scalar_params_reject_nested_json() {
        assert_eq!(scalar(&Value::from(12)).expect("integer param"), "12");
        assert!(scalar(&serde_json::json!([1, 2])).is_err());
    }

    #[test]
    fn path_parameters_are_encoded_as_single_segments() {
        assert_eq!(encode_path_segment("A/B c"), "A%2FB%20c");
        assert_eq!(encode_path_segment("40.0,-75.0"), "40.0,-75.0");
    }

    #[test]
    fn taf_latest_location_uses_three_letter_identifier() {
        let params = serde_json::json!({"type_id":"TAF"});
        let values = params.as_object().expect("object params");
        assert_eq!(
            normalize_path_parameter("weather.products.latest", values, "location_id", "KJFK"),
            "JFK"
        );
        assert_eq!(
            normalize_path_parameter("weather.products.latest", values, "location_id", "JFK"),
            "JFK"
        );
        assert_eq!(
            normalize_path_parameter("weather.products.latest", values, "location_id", "KPHI"),
            "PHI"
        );
    }

    #[test]
    fn binary_responses_are_base64_encoded_with_content_type() {
        let response = response_value("image/png", b"\x89PNG\r\n\x1a\n")
            .expect("binary response is represented as JSON");
        assert_eq!(response["content_type"], "image/png");
        assert_eq!(response["encoding"], "base64");
        assert_eq!(response["data"], "iVBORw0KGgo=");
    }

    #[test]
    fn text_responses_remain_strings() {
        assert_eq!(
            response_value("image/svg+xml", b"<svg/>").expect("SVG response is text"),
            Value::String("<svg/>".to_owned())
        );
    }
}
