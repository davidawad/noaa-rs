use noaa::coastal_flood;

#[test]
fn coastal_flood_endpoints_are_family_scoped() {
    let entries: Vec<noaa::Endpoint> =
        serde_json::from_str(coastal_flood::ENDPOINTS_JSON).expect("family endpoints parse");
    assert!(!entries.is_empty(), "family has endpoints");
    assert!(
        entries.iter().all(|entry| {
            let id = entry.id.as_str();
            id.starts_with("coast.") | id.starts_with("nowcoast.")
        }),
        "all endpoints belong to coastal_flood"
    );
}
