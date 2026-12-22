use noaa::ncei::{self, AdsDataParams, SearchDatasetsParams, SearchParams};
use noaa::{endpoints, Client};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

#[test]
fn ncei_endpoints_have_typed_parameter_schemas_and_fixtures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ncei");
    let entries: Vec<noaa::Endpoint> =
        serde_json::from_str(ncei::ENDPOINTS_JSON).expect("family endpoints parse");
    assert!(!entries.is_empty(), "family has endpoints");

    for entry in &entries {
        assert!(
            entry.id.starts_with("ncei."),
            "{} belongs to NCEI",
            entry.id
        );
        let filename = format!("{}.json", entry.id.replace('.', "-"));
        let fixture: Value = serde_json::from_slice(
            &fs::read(root.join(filename)).expect("NCEI endpoint fixture exists"),
        )
        .expect("fixture is JSON");
        assert_eq!(fixture["endpoint_id"], entry.id, "fixture endpoint matches");
        assert!(!fixture["sample"].is_null(), "{} has sample data", entry.id);
    }

    let fragment: Value = serde_json::from_str(ncei::ENDPOINTS_JSON).expect("manifest JSON");
    for entry in fragment.as_array().expect("manifest array") {
        let names = entry["params"].as_array().expect("params array");
        let schema = entry["param_schema"].as_object().expect("parameter schema");
        assert_eq!(
            schema.len(),
            names.len(),
            "{} schema covers parameters",
            entry["id"]
        );
        for name in names {
            let name = name.as_str().expect("parameter name");
            let parameter = &schema[name];
            assert!(
                matches!(
                    parameter["type"].as_str(),
                    Some("string" | "integer" | "boolean")
                ),
                "{} parameter {name} has a scalar type",
                entry["id"]
            );
            assert!(
                parameter["required"].is_boolean(),
                "required flag is explicit"
            );
            assert!(parameter.get("default").is_some(), "default is explicit");
        }
    }
}

#[test]
fn typed_parameters_serialize_api_names_and_omit_absent_values() {
    let ads = AdsDataParams {
        dataset: Some("daily-summaries".to_owned()),
        start_date: Some("2024-01-01".to_owned()),
        end_date: Some("2024-01-02".to_owned()),
        ..AdsDataParams::default()
    };
    assert_eq!(
        serde_json::to_value(ads).expect("ADS params serialize"),
        json!({"dataset":"daily-summaries","startDate":"2024-01-01","endDate":"2024-01-02"})
    );

    let search = SearchParams {
        limit: Some(5),
        ..SearchParams::default()
    };
    assert_eq!(
        serde_json::to_value(search).expect("search params serialize"),
        json!({"limit":5})
    );

    let datasets = SearchDatasetsParams {
        available: Some(true),
        ..SearchDatasetsParams::default()
    };
    assert_eq!(
        serde_json::to_value(datasets).expect("dataset search params serialize"),
        json!({"available":true})
    );
}

#[test]
fn all_manifest_ncei_routes_are_callable_by_typed_methods() {
    type ResultValue = Result<Value, noaa::Error>;
    let _: fn(&Client, &ncei::CdoDataParams) -> ResultValue = ncei::cdo_data;
    let _: fn(&Client, &ncei::CdoListParams) -> ResultValue = ncei::cdo_datacategories;
    let _: fn(&Client, &ncei::CdoListParams) -> ResultValue = ncei::cdo_datasets;
    let _: fn(&Client, &ncei::CdoListParams) -> ResultValue = ncei::cdo_datatypes;
    let _: fn(&Client, &ncei::CdoListParams) -> ResultValue = ncei::cdo_locationcategories;
    let _: fn(&Client, &ncei::CdoListParams) -> ResultValue = ncei::cdo_locations;
    let _: fn(&Client, &ncei::CdoListParams) -> ResultValue = ncei::cdo_stations;
    let _: fn(&Client, &str) -> ResultValue = ncei::cdo_datacategory;
    let _: fn(&Client, &str) -> ResultValue = ncei::cdo_dataset;
    let _: fn(&Client, &str) -> ResultValue = ncei::cdo_datatype;
    let _: fn(&Client, &str) -> ResultValue = ncei::cdo_locationcategory;
    let _: fn(&Client, &str) -> ResultValue = ncei::cdo_location;
    let _: fn(&Client, &str) -> ResultValue = ncei::cdo_station;
    let _: fn(&Client, &ncei::AdsDataParams) -> ResultValue = ncei::ads_data;
    let _: fn(&Client, &ncei::SearchParams) -> ResultValue = ncei::search_data;
    let _: fn(&Client, &ncei::SearchDatasetsParams) -> ResultValue = ncei::search_datasets;

    let manifest = endpoints().expect("merged endpoint manifest");
    assert_eq!(
        manifest
            .iter()
            .filter(|entry| entry.id.starts_with("ncei.") && entry.id != "ncei.billion-disasters")
            .count(),
        16
    );
}
