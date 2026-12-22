use noaa::coops;
use serde_json::Value;

#[test]
fn coops_family_manifest_and_fixtures_cover_every_endpoint() {
    let entries: Vec<Value> =
        serde_json::from_str(coops::ENDPOINTS_JSON).expect("CO-OPS manifest parses");
    assert!(!entries.is_empty(), "CO-OPS manifest is populated");
    for entry in &entries {
        let id = entry["id"].as_str().expect("endpoint id is a string");
        assert!(id.starts_with("coops."), "{id} is in the CO-OPS family");
        assert!(
            entry["parameters"].is_array(),
            "{id} declares parameter schemas"
        );
        let fixture = format!("tests/fixtures/coops/{}.json", id.replace('.', "-"));
        let value: Value = serde_json::from_str(
            &std::fs::read_to_string(&fixture).expect("endpoint fixture exists and reads"),
        )
        .expect("fixture is JSON");
        assert_eq!(value["endpoint_id"], id, "fixture endpoint id matches");
        assert!(
            entry["params"]
                .as_array()
                .is_some_and(|params| params.iter().any(|name| name == "format")),
            "{id} accepts a response format"
        );
    }
}
