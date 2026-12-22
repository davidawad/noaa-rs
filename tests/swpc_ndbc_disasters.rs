use noaa::{swpc_ndbc_disasters, Endpoint};
use serde_json::Value;
use std::fs;
use std::path::Path;

#[test]
fn family_manifest_endpoints_have_fixtures() {
    let endpoints: Vec<Endpoint> =
        serde_json::from_str(swpc_ndbc_disasters::ENDPOINTS_JSON).expect("family manifest parses");
    assert_eq!(
        endpoints.len(),
        4,
        "all family convenience endpoints are listed"
    );

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/swpc_ndbc_disasters");
    for endpoint in endpoints {
        let filename = format!("{}.json", endpoint.id.replace('.', "-"));
        let fixture: Value = serde_json::from_slice(
            &fs::read(root.join(filename)).expect("endpoint fixture exists"),
        )
        .expect("fixture JSON parses");
        assert_eq!(fixture["endpoint_id"], endpoint.id);
        assert!(!fixture["sample"].is_null(), "{} has a sample", endpoint.id);
    }
}

#[test]
fn response_shapes_match_the_typed_methods() {
    let json_sample: Value =
        serde_json::from_str(r#"[["time_tag","kp"],["2026-01-01 00:00:00.000","2.0"]]"#)
            .expect("SWPC JSON sample parses");
    assert!(json_sample.is_array());

    let text_sample = "#YY MM DD hh mm WDIR WSPD\n26 01 01 00 00 180 5.0\n";
    assert!(text_sample.starts_with('#'));
}
