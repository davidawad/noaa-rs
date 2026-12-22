use serde_json::{json, Value};
use std::fs;
use std::path::Path;

#[test]
fn weather_manifest_enumerates_upstream_operations_and_fixtures() {
    let records: Vec<Value> =
        serde_json::from_str(noaa::weather::ENDPOINTS_JSON).expect("manifest");
    assert!(
        records.len() == 64,
        "all upstream route operations are listed"
    );
    for record in records {
        assert!(
            record["typed_method"].as_str().is_some(),
            "typed method is documented"
        );
        assert!(record["param_types"].is_object());
        assert!(record["defaults"].is_object());
        let id = record["id"].as_str().unwrap();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/weather")
            .join(format!("{}.json", id.replace('.', "-")));
        let fixture: Value = serde_json::from_slice(&fs::read(fixture).expect("endpoint fixture"))
            .expect("fixture JSON");
        assert_eq!(fixture["endpoint_id"], id);
        assert!(!fixture["sample"].is_null());
    }
}
