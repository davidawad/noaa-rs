use noaa::{dates, endpoints, Client, Endpoint};
use serde_json::{Map, Value};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("noaa: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("endpoints") => {
            if args.next().as_deref() != Some("--json") || args.next().is_some() {
                return Err("usage: noaa endpoints --json".into());
            }
            println!("{}", serde_json::to_string_pretty(&endpoints()?)?);
        }
        Some("call") => {
            let id = args.next().ok_or("usage: noaa call <id> --params <json>")?;
            if args.next().as_deref() != Some("--params") {
                return Err("usage: noaa call <id> --params <json>".into());
            }
            let params: Value =
                serde_json::from_str(&args.next().ok_or("missing JSON after --params")?)?;
            if args.next().is_some() {
                return Err("unexpected extra arguments".into());
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&Client::new()?.call(&id, &params)?)?
            );
        }
        Some("live-matrix") => {
            let mut family = None;
            let mut json = false;
            while let Some(argument) = args.next() {
                match argument.as_str() {
                    "--family" => family = Some(args.next().ok_or("missing family")?),
                    "--json" => json = true,
                    _ => return Err("usage: noaa live-matrix [--family F] --json".into()),
                }
            }
            if !json {
                return Err("usage: noaa live-matrix [--family F] --json".into());
            }
            let client = Client::new()?;
            let selected = endpoints()?
                .into_iter()
                .filter(|endpoint| {
                    family
                        .as_ref()
                        .is_none_or(|family| endpoint.id.starts_with(family))
                })
                .collect::<Vec<_>>();
            let discovered = if selected.iter().any(|endpoint| {
                endpoint.id.starts_with("weather.")
                    || endpoint.id.starts_with("coops.")
                    || endpoint.id.starts_with("ndbc.")
            }) {
                discover_weather_examples(&client)
            } else {
                Value::Null
            };
            let mut matrix = Vec::new();
            for endpoint in selected {
                matrix.push(check_endpoint(&client, &endpoint, &discovered));
            }
            println!("{}", serde_json::to_string_pretty(&matrix)?);
        }
        _ => return Err("usage: noaa endpoints --json | noaa call <id> --params <json> | noaa live-matrix [--family F] --json".into()),
    }
    Ok(())
}

/// Dated reason reported for a keyed endpoint whose credential is not in the environment.
const CREDENTIAL_MISSING_DATE: &str = "2026-12-17";

fn check_endpoint(client: &Client, endpoint: &Endpoint, discovered: &Value) -> Value {
    let params = live_params(endpoint, discovered, dates::today());
    let (status, reason) = match &params {
        Ok(params) => classify(endpoint, credential_in_env, || {
            client.call(&endpoint.id, params)
        }),
        Err(error) => ("error", Some(error.to_string())),
    };
    serde_json::json!({
        "id": endpoint.id,
        "status": status,
        "example_params": params.unwrap_or_else(|_| endpoint.example_params.clone()),
        "reason": reason,
    })
}

fn credential_in_env(name: &str) -> bool {
    env::var(name).is_ok_and(|value| !value.is_empty())
}

/// Decide a matrix row: a manifest-declared upstream limit or a missing credential
/// short-circuits to `known-upstream`; otherwise the endpoint is actually called.
fn classify(
    endpoint: &Endpoint,
    credential_present: impl Fn(&str) -> bool,
    call: impl FnOnce() -> Result<Value, noaa::Error>,
) -> (&'static str, Option<String>) {
    if let Some(reason) = endpoint.known_upstream.as_ref() {
        return ("known-upstream", Some(reason.clone()));
    }
    if let Some(name) = endpoint
        .credential_env()
        .filter(|name| !credential_present(name))
    {
        return (
            "known-upstream",
            Some(format!(
                "{CREDENTIAL_MISSING_DATE}: {name} is not set in the environment, so the keyed endpoint was not called."
            )),
        );
    }
    match call() {
        Ok(value) if value.get("error").is_none() => ("ok", None),
        Ok(value) => ("error", Some(format!("upstream error payload: {value}"))),
        Err(error) => ("error", Some(error.to_string())),
    }
}

fn discover_weather_examples(client: &Client) -> Value {
    let points = call(
        client,
        "weather.points.get",
        &serde_json::json!({"point":"40.0,-75.0"}),
    );
    let stations = call(
        client,
        "weather.stations.list",
        &serde_json::json!({"id":"KPHL","limit":1}),
    );
    let zones = call(
        client,
        "weather.zones.list_of_type",
        &serde_json::json!({"type":"forecast","area":"PA","limit":1}),
    );
    let radar = discover_radar(client);
    let products = discover_products(client);
    let recent = discover_recent_weather(client);
    let coastal_stations = call(
        client,
        "coops.metadata.stations",
        &serde_json::json!({"expand":"sensors"}),
    );
    let current_stations = call(
        client,
        "coops.metadata.stations",
        &serde_json::json!({"type":"currents"}),
    );
    let buoy_list = call(client, "ndbc.stations", &serde_json::json!({}));
    let coops_station = coastal_station_id(&coastal_stations).unwrap_or("8518750");
    let coops_current_station = coastal_station_id(&current_stations).unwrap_or("bh0101");
    let coops_great_lakes_station = great_lakes_station_id(&coastal_stations).unwrap_or("8311030");
    let coops_sensor_stations = sensor_station_ids(&coastal_stations);
    let ndbc_station = buoy_station_id(&buoy_list).unwrap_or("44025");
    let station = stations["features"][0]["properties"]["stationIdentifier"]
        .as_str()
        .unwrap_or("KPHL");
    let observations = call(
        client,
        "weather.stations.observations.latest",
        &serde_json::json!({"station_id":station}),
    );
    let tafs = call(
        client,
        "weather.stations.tafs",
        &serde_json::json!({"station_id":station}),
    );
    let taf_path = first_item(&tafs)
        .and_then(|item| item["id"].as_str())
        .unwrap_or("");
    let taf_parts = taf_path.rsplit('/').take(2).collect::<Vec<_>>();
    let taf_time = taf_parts.first().copied().unwrap_or("0800");
    let taf_date = taf_parts.get(1).copied().unwrap_or("2024-01-01");
    let zone = zones["features"][0]["properties"]["id"]
        .as_str()
        .unwrap_or("PAZ001");
    serde_json::json!({
        "office": points["properties"]["gridId"].as_str().unwrap_or("PHI"),
        "grid_x": points["properties"]["gridX"].as_u64().unwrap_or(75),
        "grid_y": points["properties"]["gridY"].as_u64().unwrap_or(110),
        "station": station,
        "station_id": station,
        "coops_station": coops_station,
        "coops_current_station": coops_current_station,
        "coops_great_lakes_station": coops_great_lakes_station,
        "coops_sensor_stations": coops_sensor_stations,
        "ndbc_station": ndbc_station,
        "observation_time": observations["properties"]["timestamp"].as_str().unwrap_or("2026-12-09T00:00:00+00:00"),
        "taf_time": taf_time,
        "taf_date": taf_date,
        "zone_id": zone,
        "zone": zone,
        "radar_station": radar["station"],
        "radar_server": radar["server"],
        "radar_host": radar["reporting_host"],
        "product_type": products["type"],
        "product_id": products["id"],
        "alert_id": recent["alert"],
        "headline_id": recent["headline"],
        "image_id": recent["story"],
        "atsu": recent["atsu"],
        "sigmet_date": recent["sigmet_date"],
        "sigmet_time": recent["sigmet_time"],
        "cwa_date": recent["cwa_date"],
        "cwa_sequence": recent["cwa_sequence"],
        "forecastOffice": points["properties"]["forecastOffice"].as_str().unwrap_or("https://api.weather.gov/offices/PHI"),
    })
}

fn call(client: &Client, endpoint: &str, params: &Value) -> Value {
    client.call(endpoint, params).unwrap_or(Value::Null)
}

fn discover_radar(client: &Client) -> Value {
    let stations = call(
        client,
        "weather.radar.stations",
        &serde_json::json!({"stationType":"WSR-88D"}),
    );
    let servers = call(client, "weather.radar.servers", &serde_json::json!({}));
    serde_json::json!({
        "station": stations["features"][0]["properties"]["stationIdentifier"].as_str().unwrap_or("KLCH"),
        "server": servers["@graph"][0]["id"].as_str().unwrap_or("ldm4"),
        "reporting_host": servers["@graph"][0]["reportingHost"].as_str().unwrap_or("rdss"),
    })
}

fn discover_products(client: &Client) -> Value {
    let types = call(client, "weather.products.types", &serde_json::json!({}));
    let products = call(
        client,
        "weather.products.search",
        &serde_json::json!({"limit":1}),
    );
    serde_json::json!({
        "type": types["@graph"][0]["productCode"].as_str().unwrap_or("AFD"),
        "id": products["@graph"][0]["id"].as_str().unwrap_or("8ee8398a-31ca-485f-bd53-56e9e25b98b6"),
    })
}

fn discover_recent_weather(client: &Client) -> Value {
    let alerts = call(client, "weather.alerts.active", &serde_json::json!({}));
    let headlines = call(
        client,
        "weather.offices.headlines",
        &serde_json::json!({"office":"PHI"}),
    );
    let stories = call(
        client,
        "weather.offices.weatherstories",
        &serde_json::json!({"office":"PHI"}),
    );
    let sigmets = call(client, "weather.aviation.sigmets", &serde_json::json!({}));
    let cwas = call(
        client,
        "weather.aviation.cwas",
        &serde_json::json!({"cwsu_id":"ZNY"}),
    );
    let cwa = first_item(&cwas);
    let sigmet = first_item(&sigmets);
    let sigmet_path = sigmet
        .and_then(|item| item["properties"]["id"].as_str())
        .unwrap_or("");
    let sigmet_parts = sigmet_path.rsplit('/').take(3).collect::<Vec<_>>();
    let story_id = stories["stories"][0]["download"]
        .as_str()
        .and_then(|url| url.rsplit('/').next())
        .unwrap_or("test");
    let alert_id = first_id(&alerts)
        .and_then(|id| id.rsplit('/').next())
        .unwrap_or("urn:oid:2.49.0.1.840.0.abc");
    serde_json::json!({
        "alert": alert_id,
        "headline": first_id(&headlines).unwrap_or("test"),
        "story": story_id,
        "atsu": sigmet.and_then(|item| item["properties"]["atsu"].as_str()).unwrap_or("KKCI"),
        "sigmet_date": sigmet_parts.get(1).copied().unwrap_or("2024-01-01"),
        "sigmet_time": sigmet_parts.first().copied().unwrap_or("0800"),
        "cwa_date": cwa.and_then(|item| item["date"].as_str()).unwrap_or("2024-01-01"),
        "cwa_sequence": cwa.and_then(|item| item["sequence"].as_u64()).unwrap_or(1),
    })
}

fn coastal_station_id(value: &Value) -> Option<&str> {
    let stations = value["stations"].as_array()?;
    stations
        .iter()
        .find(|station| station["name"].as_str() == Some("The Battery"))
        .or_else(|| stations.first())
        .and_then(|station| station["id"].as_str())
}

fn great_lakes_station_id(value: &Value) -> Option<&str> {
    value["stations"]
        .as_array()?
        .iter()
        .find(|station| station["greatlakes"].as_bool() == Some(true))
        .and_then(|station| station["id"].as_str())
}

fn sensor_station_ids(value: &Value) -> Value {
    let products = [
        ("air_temperature", "Air Temperature"),
        ("water_temperature", "Water Temperature"),
        ("air_pressure", "Barometric Pressure"),
        ("wind", "Wind"),
        ("conductivity", "Conductivity"),
        ("visibility", "Visibility"),
        ("humidity", "Relative Humidity"),
    ];
    let mut stations = serde_json::Map::new();
    for (product, sensor_name) in products {
        let station_id = value["stations"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|station| {
                station["sensors"]["sensors"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|sensor| {
                        sensor["status"].as_i64() == Some(1)
                            && sensor["name"].as_str() == Some(sensor_name)
                    })
            })
            .and_then(|station| station["id"].as_str());
        if let Some(station_id) = station_id {
            stations.insert(product.to_owned(), Value::String(station_id.to_owned()));
        }
    }
    Value::Object(stations)
}

fn buoy_station_id(value: &Value) -> Option<&str> {
    let rows = value.as_str()?.lines();
    rows.filter_map(|row| row.split_whitespace().next())
        .find(|station| *station == "44025")
}

/// Example params with relative date tokens resolved against `today` (days since the
/// epoch) and discovered live identifiers substituted.
fn live_params(endpoint: &Endpoint, discovered: &Value, today: i64) -> Result<Value, noaa::Error> {
    let mut params = endpoint.example_params.clone();
    dates::resolve_relative_dates(&mut params, today)?;
    let Some(values) = params.as_object_mut() else {
        return Ok(params);
    };
    update_common_params(endpoint, values, discovered);
    update_recent_weather_params(endpoint, values, discovered);
    update_dynamic_dates(endpoint, values, today);
    Ok(params)
}

fn update_common_params(endpoint: &Endpoint, values: &mut Map<String, Value>, discovered: &Value) {
    for key in ["office", "zone_id", "zone", "grid_x", "grid_y", "x", "y"] {
        replace_if_present(values, discovered, key, key);
    }
    let station_key = if endpoint.id.starts_with("weather.") {
        Some("station")
    } else if endpoint.id == "coops.metadata.deployments"
        || endpoint.id.starts_with("coops.data.currents")
    {
        Some("coops_current_station")
    } else if endpoint.id == "coops.data.daily_mean" || endpoint.id == "coops.data.daily_max_min" {
        Some("coops_great_lakes_station")
    } else if endpoint.id.starts_with("coops.") {
        Some("coops_station")
    } else if endpoint.id.starts_with("ndbc.") {
        Some("ndbc_station")
    } else {
        None
    };
    if let Some(station_key) = station_key {
        for key in ["station", "station_id"] {
            replace_if_present(values, discovered, key, station_key);
        }
    }
    if endpoint.id.starts_with("coops.data.") {
        if let Some(product) = values.get("product").and_then(Value::as_str) {
            if let Some(value) = discovered["coops_sensor_stations"].get(product) {
                values.insert("station".to_owned(), value.clone());
            }
        }
    }
    if matches!(
        endpoint.id.as_str(),
        "weather.radar.station" | "weather.radar.station.alarms" | "weather.radar.profiler"
    ) {
        replace_if_present(values, discovered, "station_id", "radar_station");
    }
    if endpoint.id == "weather.radar.server" {
        replace_if_present(values, discovered, "id", "radar_server");
    }
    if endpoint.id == "weather.radar.queue" {
        values.insert("host".to_owned(), Value::String("rds".to_owned()));
    }
    if endpoint.id == "weather.products.get" {
        replace_if_present(values, discovered, "product_id", "product_id");
    }
    if endpoint.id.starts_with("weather.products.") && endpoint.id != "weather.products.latest" {
        replace_if_present(values, discovered, "type_id", "product_type");
        replace_if_present(values, discovered, "location_id", "office");
    }
}

fn update_recent_weather_params(
    endpoint: &Endpoint,
    values: &mut Map<String, Value>,
    discovered: &Value,
) {
    for (key, source) in [
        ("alert_id", "alert_id"),
        ("headline_id", "headline_id"),
        ("image_id", "image_id"),
        ("atsu", "atsu"),
    ] {
        replace_if_present(values, discovered, key, source);
    }
    replace_if_present(values, discovered, "sequence", "cwa_sequence");
    if endpoint.id == "weather.aviation.cwa" {
        replace_if_present(values, discovered, "date", "cwa_date");
    } else if endpoint.id == "weather.aviation.sigmet" {
        replace_if_present(values, discovered, "date", "sigmet_date");
        replace_if_present(values, discovered, "time", "sigmet_time");
    } else if endpoint.id == "weather.stations.observations.at" {
        replace_if_present(values, discovered, "time", "observation_time");
    } else if endpoint.id == "weather.stations.taf" {
        replace_if_present(values, discovered, "date", "taf_date");
        replace_if_present(values, discovered, "time", "taf_time");
    }
}

fn update_dynamic_dates(endpoint: &Endpoint, values: &mut Map<String, Value>, today: i64) {
    if endpoint.id.starts_with("weather.") {
        let today = dates::format_days(today);
        for key in ["date", "begin_date", "startDate"] {
            if values.contains_key(key) {
                values.insert(key.to_owned(), Value::String(today.clone()));
            }
        }
    }
}

fn replace_if_present(
    values: &mut Map<String, Value>,
    discovered: &Value,
    key: &str,
    source: &str,
) {
    if values.contains_key(key) {
        if let Some(value) = discovered.get(source) {
            values.insert(key.to_owned(), value.clone());
        }
    }
}

fn first_item(value: &Value) -> Option<&Value> {
    value["features"]
        .as_array()
        .and_then(|items| items.first())
        .or_else(|| value["@graph"].as_array().and_then(|items| items.first()))
}

fn first_id(value: &Value) -> Option<&str> {
    let item = first_item(value)?;
    first_string(value, &["id"]).or_else(|| {
        item["properties"]["id"]
            .as_str()
            .or_else(|| item["id"].as_str())
            .or_else(|| item["@id"].as_str())
    })
}

fn first_string<'a>(value: &'a Value, fields: &[&str]) -> Option<&'a str> {
    let item = first_item(value)?;
    fields.iter().find_map(|field| {
        item[field]
            .as_str()
            .or_else(|| item["properties"][field].as_str())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use noaa::endpoint;
    use std::cell::Cell;

    const DEC_17_2026: i64 = 20_804;

    fn manifest_endpoint(id: &str) -> Endpoint {
        endpoint(id).expect("manifest endpoint")
    }

    fn cdo_ids() -> Vec<String> {
        endpoints()
            .expect("manifest parses")
            .into_iter()
            .filter(|endpoint| endpoint.id.starts_with("ncei.cdo."))
            .map(|endpoint| endpoint.id)
            .collect()
    }

    #[test]
    fn all_thirteen_cdo_endpoints_are_keyed_and_not_statically_gated() {
        let ids = cdo_ids();
        assert_eq!(ids.len(), 13, "ids: {ids:?}");
        for id in ids {
            let endpoint = manifest_endpoint(&id);
            assert_eq!(endpoint.credential_env(), Some("NOAA_CDO_TOKEN"), "{id}");
            assert!(
                endpoint.known_upstream.is_none(),
                "{id} has no static token-missing label"
            );
        }
    }

    #[test]
    fn keyed_endpoint_is_called_when_its_env_var_is_present() {
        for id in cdo_ids() {
            let endpoint = manifest_endpoint(&id);
            let called = Cell::new(false);
            let row = classify(
                &endpoint,
                |name| name == "NOAA_CDO_TOKEN",
                || {
                    called.set(true);
                    Ok(serde_json::json!({"results": []}))
                },
            );
            assert!(called.get(), "{id} was called");
            assert_eq!(row, ("ok", None), "{id}");
        }
    }

    #[test]
    fn keyed_endpoint_reports_error_when_the_call_fails_with_a_token() {
        let endpoint = manifest_endpoint("ncei.cdo.data");
        let failure = serde_json::from_str::<Value>("not json").map_err(noaa::Error::from);
        let (status, reason) = classify(&endpoint, |_| true, || failure);
        assert_eq!(status, "error");
        assert!(reason.is_some(), "error rows carry a reason");
    }

    #[test]
    fn keyed_endpoint_uses_the_token_missing_label_only_when_env_var_is_absent() {
        for id in cdo_ids() {
            let endpoint = manifest_endpoint(&id);
            let called = Cell::new(false);
            let (status, reason) = classify(
                &endpoint,
                |_| false,
                || {
                    called.set(true);
                    Ok(Value::Null)
                },
            );
            assert!(!called.get(), "{id} is not called without a token");
            assert_eq!(status, "known-upstream", "{id}");
            let reason = reason.expect("token-missing reason");
            assert!(
                reason.starts_with("2026-"),
                "{id} reason is dated: {reason}"
            );
            assert!(reason.contains("NOAA_CDO_TOKEN"), "{id}: {reason}");
        }
    }

    #[test]
    fn keyless_endpoint_is_called_regardless_of_env() {
        let endpoint = manifest_endpoint("ncei.ads.data");
        let called = Cell::new(false);
        let row = classify(
            &endpoint,
            |_| false,
            || {
                called.set(true);
                Ok(Value::Null)
            },
        );
        assert!(called.get(), "keyless endpoint is called");
        assert_eq!(row.0, "ok");
    }

    #[test]
    fn cdo_example_params_are_real_and_resolve_dates() {
        let expected_ids = [
            ("ncei.cdo.datacategories.by-id", "TEMP"),
            ("ncei.cdo.datasets.by-id", "GHCND"),
            ("ncei.cdo.datatypes.by-id", "TMAX"),
            ("ncei.cdo.locationcategories.by-id", "ST"),
            ("ncei.cdo.locations.by-id", "FIPS:34"),
            ("ncei.cdo.stations.by-id", "GHCND:USW00094789"),
        ];
        for (id, want) in expected_ids {
            let params = live_params(&manifest_endpoint(id), &Value::Null, DEC_17_2026)
                .expect("params resolve");
            assert_eq!(params["id"], want, "{id}");
        }
        let params = live_params(
            &manifest_endpoint("ncei.cdo.data"),
            &Value::Null,
            DEC_17_2026,
        )
        .expect("params resolve");
        assert_eq!(params["datasetid"], "GHCND");
        assert_eq!(params["stationid"], "GHCND:USW00094789");
        assert_eq!(params["startdate"], "2026-12-01");
        assert_eq!(params["enddate"], "2026-12-03");
        assert_eq!(params["limit"], 2);
    }
}
