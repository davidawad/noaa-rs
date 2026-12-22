use noaa::{endpoints, nwps_flood};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

#[test]
fn nwps_flood_manifest_and_fixtures_are_family_scoped() {
    let family: Vec<noaa::Endpoint> =
        serde_json::from_str(nwps_flood::ENDPOINTS_JSON).expect("family manifest parses");
    assert_eq!(family.len(), 15, "all family routes are present");
    assert!(family
        .iter()
        .all(|entry| entry.id.starts_with("nwps-flood.")));

    let fixture_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/nwps_flood");
    for entry in &family {
        let filename = format!("{}.json", entry.id.replace('.', "-"));
        let fixture: Value = serde_json::from_slice(
            &fs::read(fixture_root.join(filename)).expect("family fixture exists"),
        )
        .expect("family fixture is JSON");
        assert_eq!(fixture["endpoint_id"], entry.id);
        assert!(!fixture["sample"].is_null());
    }

    let all = endpoints().expect("merged manifest parses");
    for entry in family {
        assert!(all.iter().any(|merged| merged.id == entry.id));
    }
}
