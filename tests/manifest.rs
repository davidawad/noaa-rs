use noaa::endpoints;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

#[test]
fn each_endpoint_has_a_fixture() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for endpoint in endpoints().expect("embedded manifest") {
        let filename = format!("{}.json", endpoint.id.replace('.', "-"));
        let family = match endpoint.id.as_str() {
            id if id.starts_with("weather.") => "weather",
            "ncei.billion-disasters" => "disasters",
            "swpc.json-product"
            | "ndbc.realtime2-file"
            | "ndbc.station-table"
            | "disasters.billion-dollar-archive" => "swpc_ndbc_disasters",
            id if id.starts_with("ncei.") => "ncei",
            id if id.starts_with("coops.") => "coops",
            id if id.starts_with("nwps.") => "nwps",
            id if id.starts_with("nwps-flood.") => "nwps_flood",
            id if id.starts_with("coast.") || id.starts_with("nowcoast.") => "coastal_flood",
            id if id.starts_with("swpc.") => "swpc",
            id if id.starts_with("ndbc.") => "ndbc",
            _ => panic!("endpoint has no family: {}", endpoint.id),
        };
        let fixture: Value = serde_json::from_slice(
            &fs::read(root.join(family).join(filename)).expect("endpoint fixture exists"),
        )
        .expect("endpoint fixture is JSON");
        assert_eq!(
            fixture["endpoint_id"], endpoint.id,
            "fixture matches endpoint"
        );
        assert!(
            !fixture["sample"].is_null(),
            "{} fixture contains a representative response",
            endpoint.id
        );
        assert!(
            endpoint.example_params.is_object(),
            "{} has runnable example params",
            endpoint.id
        );
        if let Some(reason) = endpoint.known_upstream.as_deref() {
            assert!(
                reason.starts_with("2026-"),
                "{} known-upstream reason is dated",
                endpoint.id
            );
        }
        let mut path = endpoint.path.as_str();
        while let Some(open) = path.find('{') {
            path = &path[open + 1..];
            if let Some(close) = path.find('}') {
                let name = &path[..close];
                assert!(
                    endpoint.params.iter().any(|param| param == name),
                    "{} path parameter {name:?} is declared",
                    endpoint.id
                );
                assert!(
                    endpoint.example_params.get(name).is_some(),
                    "{} example params provide path parameter {name:?}",
                    endpoint.id
                );
                path = &path[close + 1..];
            }
        }
        assert!(
            matches!(endpoint.method.as_str(), "GET" | "POST"),
            "{} uses a supported HTTP method",
            endpoint.id
        );
    }
}

#[test]
fn nowcoast_manifest_uses_current_geoserver_ogc_operations() {
    let entries = endpoints().expect("embedded manifest");
    for id in [
        "nowcoast.image.export",
        "nowcoast.map.query",
        "nwps-flood.nowcoast-query",
        "nwps-flood.nowcoast-export",
        "nowcoast.wms.capabilities",
        "nowcoast.wfs.capabilities",
    ] {
        let endpoint = entries
            .iter()
            .find(|endpoint| endpoint.id == id)
            .unwrap_or_else(|| panic!("missing nowCOAST endpoint {id}"));
        assert_eq!(endpoint.service, "nowCOAST GeoServer OGC", "{id}");
        assert_eq!(endpoint.path, "/geoserver/ows", "{id}");
        assert!(endpoint.known_upstream.is_none(), "{id} is live");
    }
    assert_eq!(
        entries
            .iter()
            .find(|endpoint| endpoint.id == "nwps-flood.nowcoast-query")
            .expect("WFS feature endpoint")
            .example_params["typeNames"],
        "stofs2d:stofs2d_cwl_stations"
    );
}

#[test]
fn taf_latest_uses_three_letter_location() {
    let latest = endpoints()
        .expect("embedded manifest")
        .into_iter()
        .find(|endpoint| endpoint.id == "weather.products.latest")
        .expect("latest TAF endpoint");
    assert_eq!(latest.example_params["type_id"], "TAF");
    assert_eq!(latest.example_params["location_id"], "JFK");
    assert!(latest.known_upstream.is_none());
}

#[test]
fn live_matrix_cli_emits_json_for_an_empty_family() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_noaa"))
        .args(["live-matrix", "--family", "no-such-family", "--json"])
        .output()
        .expect("run noaa live-matrix");
    assert!(output.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).expect("matrix is JSON"),
        json!([])
    );
}

#[test]
fn live_matrix_labels_keyed_endpoints_token_missing_only_without_the_env_var() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_noaa"))
        .args(["live-matrix", "--family", "ncei.cdo.", "--json"])
        .env_remove("NOAA_CDO_TOKEN")
        .output()
        .expect("run keyed live matrix without a token");
    assert!(output.status.success());
    let matrix: Vec<Value> = serde_json::from_slice(&output.stdout).expect("matrix is JSON");
    assert_eq!(matrix.len(), 13, "all CDO endpoints are listed");
    for row in &matrix {
        assert_eq!(row["status"], "known-upstream", "{}", row["id"]);
        let reason = row["reason"].as_str().expect("token-missing reason");
        assert!(
            reason.starts_with("2026-") && reason.contains("NOAA_CDO_TOKEN"),
            "{}: {reason}",
            row["id"]
        );
    }
}

#[test]
fn live_matrix_calls_keyed_endpoints_when_the_env_var_is_present() {
    // An unroutable proxy makes every real call fail fast with a transport error, which proves
    // the endpoint was attempted (status error) rather than short-circuited as token-missing.
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_noaa"))
        .args(["live-matrix", "--family", "ncei.cdo.", "--json"])
        .env("NOAA_CDO_TOKEN", "test-token-not-real")
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env("https_proxy", "http://127.0.0.1:9")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .output()
        .expect("run keyed live matrix with a token");
    assert!(output.status.success());
    let matrix: Vec<Value> = serde_json::from_slice(&output.stdout).expect("matrix is JSON");
    assert_eq!(matrix.len(), 13, "all CDO endpoints are listed");
    for row in &matrix {
        assert_eq!(row["status"], "error", "{} was attempted", row["id"]);
    }
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains("test-token-not-real"),
        "matrix output never contains the token"
    );
}

#[test]
fn example_params_have_resolvable_relative_date_tokens() {
    let today = noaa::dates::today();
    for endpoint in endpoints().expect("manifest") {
        let mut params = endpoint.example_params.clone();
        let resolved = noaa::dates::resolve_relative_dates(&mut params, today);
        assert!(resolved.is_ok(), "{}: {resolved:?}", endpoint.id);
    }
}

#[test]
#[ignore = "performs live calls for the full NOAA endpoint manifest"]
fn live_matrix_all_endpoints_are_ok_or_known_upstream() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_noaa"))
        .args(["live-matrix", "--json"])
        .output()
        .expect("run full NOAA live matrix");
    assert!(output.status.success());
    let matrix: Vec<Value> = serde_json::from_slice(&output.stdout).expect("matrix is JSON");
    assert_eq!(matrix.len(), endpoints().expect("manifest").len());
    for row in matrix {
        let id = row["id"].as_str().expect("endpoint id");
        let status = row["status"].as_str().expect("endpoint status");
        assert!(
            matches!(status, "ok" | "known-upstream"),
            "{id} has an unexpected live failure: {}",
            row["reason"]
        );
        if status == "known-upstream" {
            assert!(
                row["reason"]
                    .as_str()
                    .is_some_and(|reason| reason.starts_with("2026-")),
                "{id} has a dated upstream reason"
            );
        }
    }
}
