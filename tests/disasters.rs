use noaa::disasters;

#[test]
fn disasters_endpoints_are_family_scoped() {
    let entries: Vec<noaa::Endpoint> =
        serde_json::from_str(disasters::ENDPOINTS_JSON).expect("family endpoints parse");
    assert!(!entries.is_empty(), "family has endpoints");
    assert!(
        entries.iter().all(|entry| {
            let id = entry.id.as_str();
            id == "ncei.billion-disasters"
        }),
        "all endpoints belong to disasters"
    );
}
