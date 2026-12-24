# noaa-rs

Call 169 NOAA endpoints (weather, tides, rivers, climate, space weather, buoys) from Rust or the command line.

![Endpoint families covered by the client](docs/showcase/showcase.png)

*Real output; more in [docs/showcase.md](docs/showcase.md).*

`noaa` is a GPL-3.0-or-later Rust client and command line for NOAA data API
families. It provides one endpoint manifest, a generic JSON-parameter call,
`noaa endpoints --json`, and the `noaa live-matrix` endpoint check.

```sh
cargo run -- endpoints --json
cargo run -- call weather.points.get --params '{"point":"40.0,-75.0"}'
cargo run -- live-matrix --json
cargo run -- live-matrix --family weather --json
NOAA_CDO_TOKEN=... cargo run -- call ncei.cdo.data --params '{"datasetid":"GHCND","startdate":"2024-01-01","enddate":"2024-01-02","limit":5}'
```

Every endpoint below is represented by a family entry in `endpoints.d/*.json`;
the build merges these files into the manifest used by the CLI and client.
Path parameters are substituted from `--params`; remaining values become query
parameters. For CDO v2, the `NOAA_CDO_TOKEN` environment variable is sent in the
documented `token` request header. Responses are JSON when the service returns
JSON and strings for text or CSV responses. Binary responses include their
`content_type` and base64-encoded `data`.

## Install

```toml
[dependencies]
noaa = { git = "https://github.com/davidawad/noaa-rs", tag = "v0.1.0" }
```

## Inventory and terms

| Endpoint ID | Service and coverage | Auth | Terms / limitations |
| --- | --- | --- | --- |
| `weather.*` | api.weather.gov points, grid forecast and hourly forecast, active alerts, station observations, aviation, offices, products, radar and zones | Keyless | NOAA/NWS public data; the maintained MIT `noaa_weather_client` 2.x typed client is re-exported from `noaa::weather`. |
| `ncei.cdo.*` | NCEI CDO v2 collection and item routes for datasets, data, data categories, data types, location categories, locations, and stations | `NOAA_CDO_TOKEN` | Key required by NCEI; cite NOAA and dataset. |
| `ncei.ads.data` | NCEI Access Data Service records | Keyless | Public data; response format is chosen with `format`. |
| `ncei.search.data` | NCEI Access Data Service Search | Keyless | Public station/dataset search. |
| `coops.data.*` | CO-OPS water level, predictions, currents, meteorology and other datagetter products | Keyless | Product and valid product-specific parameters are defined by CO-OPS. |
| `coops.metadata.*` | CO-OPS station, product and metadata routes | Keyless | Metadata is public. |
| `nwps.*` | Every documented NWPS GET operation: gauge list/metadata/RAAG POST, ratings, stageflow, riverflow, monitor, product stageflow, reach metadata, and reach streamflow | Keyless | Paths and parameters match the [official NWPS Swagger API](https://api.water.noaa.gov/nwps/v1/docs/swagger.json); flood categories are fields in the gauge metadata response. Anonymous live tests remain ignored for the PM live check. |
| `coast.slr`, `coast.flood`, `nowcoast.*` | NOAA OCM sea-level-rise and coastal-flood ArcGIS MapServer routes, plus nowCOAST WMS GetMap/GetFeatureInfo and WFS GetFeature with WMS/WFS capabilities | Keyless | nowCOAST layer names are published by its live GeoServer capabilities. Use NOAA attribution; honor the NOAA OCM screening-level flood exposure disclaimer for OCM products. |
| `swpc.*` | SWPC planetary K index, current 45-day forecast replacement for the retired 3-day route, GOES X-ray JSON, and a generic path for published JSON products | Keyless | Near-real-time; credit NOAA SWPC. |
| `ndbc.realtime`, `ndbc.stations` | NDBC realtime station text, station catalog, and generic path for published data files | Keyless | Realtime rows are text, not JSON; credit NDBC. |
| `ncei.billion-disasters` | Archived NOAA NCEI U.S. Billion-Dollar Disasters CSV (1980-2024) | Keyless | CSV is served directly by NOAA; NOAA announced that the archived series is no longer being updated. |
| Other NOAA APIs | Not represented | Skipped | NOAA publishes no canonical cross-agency endpoint registry, so there is no authoritative inventory from which to claim exhaustive coverage beyond the named service families. |

NOAA does not publish a canonical registry of every public data API. This inventory covers the named service families; additional NOAA APIs are skipped because no authoritative cross-agency registry exists to establish what complete coverage would include. Layer ids for the
ArcGIS services and nowCOAST OGC calls, and products for CO-OPS, are runtime
parameters because NOAA publishes many changing layers/products under the same query route. Other
NOAA-wide APIs not in the service inventory are skipped: NOAA has no single
canonical directory of every public data API from which to make a complete
cross-agency inventory. The CDO key is an existing declared credential
requirement. The crate does not expose credentials in output.

## Live endpoint matrix

Run all endpoints or one id prefix with:

```sh
cargo run -- live-matrix --json
cargo run -- live-matrix --family weather --json
```

The JSON output has one row for every selected manifest endpoint. `ok` means a
successful response without an upstream error payload. `known-upstream` includes
a dated reason from the manifest, including observed NOAA outages, missing
current data, and unavailable credentials. Other failures remain `error` rows.

Keyed endpoints (`auth` names an env var, such as `NOAA_CDO_TOKEN` for `ncei.cdo.*`) are
called whenever that variable is set and non-empty; only when it is absent do they report
`known-upstream` with a dated token-missing reason. Run them with
`NOAA_CDO_TOKEN=... noaa live-matrix --family ncei.cdo. --json`. Example params
may use relative date tokens (`today`, `today-14d`), resolved to UTC dates at run time.

## Fixtures and live checks

Each endpoint id has a JSON fixture under `tests/fixtures/<family>/`; the fixtures pin
the manifest-to-fixture mapping. `cargo test -p noaa --test manifest` checks
that every manifest endpoint has a readable fixture, valid example path params,
and dated reasons for declared upstream limitations. Live requests run only when
you invoke `noaa live-matrix`.

## Layout migration

Endpoint definitions now live in eight family files under `endpoints.d/` and
the build combines them for the generic manifest client. Fixtures moved from
the flat fixture directory to matching family directories. Integration checks
are organized by family while the manifest test retains the endpoint-wide
fixture and ignored live-request matrix. The two nowCOAST routes are grouped
with `coastal_flood`; no endpoint or fixture was dropped. NWPS nearest-gauge
selection and OCM point-inundation queries were moved from their former NOAA
hazards clients into `nwps` and `coastal_flood`, preserving their reported
stages, URLs, and point boolean behavior.

Not affiliated with or endorsed by NOAA.

## Related crates

[`noaa_weather_client`](https://crates.io/crates/noaa_weather_client) covers weather.gov and is what this crate uses for it. [`noaa-tides`](https://crates.io/crates/noaa-tides) covers part of the tides API. This crate puts every family behind one endpoint list. Checked on crates.io 2026-12-24.

## License

GPL-3.0-or-later; see [LICENSE](LICENSE).
