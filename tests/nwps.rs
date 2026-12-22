use noaa::nwps;

#[test]
fn nwps_endpoints_are_family_scoped() {
    let entries: Vec<noaa::Endpoint> =
        serde_json::from_str(nwps::ENDPOINTS_JSON).expect("family endpoints parse");
    assert!(!entries.is_empty(), "family has endpoints");
    assert!(
        entries.iter().all(|entry| {
            let id = entry.id.as_str();
            id.starts_with("nwps.")
        }),
        "all endpoints belong to nwps"
    );
}
