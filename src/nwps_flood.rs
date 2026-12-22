//! Typed calls and endpoint metadata for NWPS flood, NOAA OCM, and nowCOAST APIs.

/// Endpoint metadata embedded for this family.
pub const ENDPOINTS_JSON: &str = include_str!("../endpoints.d/nwps_flood.json");

use serde_json::{json, Value};

/// A client for NWPS flood, NOAA OCM coastal flood, and nowCOAST endpoints.
#[derive(Clone, Debug)]
pub struct Client {
    inner: crate::Client,
}

impl Client {
    /// Constructs a client using the shared NOAA HTTP transport.
    ///
    /// # Errors
    /// Returns an error if the HTTP client cannot be constructed.
    pub fn new() -> Result<Self, crate::Error> {
        Ok(Self {
            inner: crate::Client::new()?,
        })
    }

    /// Lists gauges using the NWPS query parameters supplied as JSON scalars.
    ///
    /// # Errors
    /// Returns an error for unsupported parameters or a failed NWPS request.
    pub fn gauges(&self, params: &Value) -> Result<Value, crate::Error> {
        self.inner.call("nwps-flood.gauges", params)
    }

    /// Returns metadata and current flood-category fields for a gauge.
    ///
    /// # Errors
    /// Returns an error for a failed NWPS request.
    pub fn gauge(&self, identifier: &str) -> Result<Value, crate::Error> {
        self.inner
            .call("nwps-flood.gauge", &json!({"identifier": identifier}))
    }

    /// Finds upstream and downstream gauges for the supplied RAAG request.
    ///
    /// # Errors
    /// Returns an error if the body is not accepted or the request fails.
    pub fn gauges_raag(&self, body: &Value) -> Result<Value, crate::Error> {
        self.inner.call("nwps-flood.gauges-raag", body)
    }

    /// Returns NWPS service health and data status.
    ///
    /// # Errors
    /// Returns an error for a failed NWPS request.
    pub fn monitor(&self) -> Result<Value, crate::Error> {
        self.inner.call("nwps-flood.monitor", &json!({}))
    }

    /// Returns a gauge's rating curve.
    ///
    /// # Errors
    /// Returns an error for unsupported parameters or a failed NWPS request.
    pub fn ratings(&self, identifier: &str, params: &Value) -> Result<Value, crate::Error> {
        self.inner
            .call("nwps-flood.ratings", &with_identifier(identifier, params)?)
    }

    /// Returns upstream and downstream riverflow gauges for a gauge.
    ///
    /// # Errors
    /// Returns an error for a failed NWPS request.
    pub fn riverflow(&self, identifier: &str) -> Result<Value, crate::Error> {
        self.inner
            .call("nwps-flood.riverflow", &json!({"identifier": identifier}))
    }

    /// Returns stage and flow series for a gauge.
    ///
    /// # Errors
    /// Returns an error for a failed NWPS request.
    pub fn stageflow(&self, identifier: &str) -> Result<Value, crate::Error> {
        self.inner
            .call("nwps-flood.stageflow", &json!({"identifier": identifier}))
    }

    /// Returns one observed or forecast stage/flow product for a gauge.
    ///
    /// # Errors
    /// Returns an error for a failed NWPS request.
    pub fn stageflow_product(
        &self,
        identifier: &str,
        product: &str,
    ) -> Result<Value, crate::Error> {
        self.inner.call(
            "nwps-flood.stageflow-product",
            &json!({"identifier": identifier, "product": product}),
        )
    }

    /// Returns a stageflow product identified by its product code.
    ///
    /// # Errors
    /// Returns an error for a failed NWPS request.
    pub fn product_stageflow(&self, identifier: &str, pedts: &str) -> Result<Value, crate::Error> {
        self.inner.call(
            "nwps-flood.product-stageflow",
            &json!({"identifier": identifier, "pedts": pedts}),
        )
    }

    /// Returns reach metadata.
    ///
    /// # Errors
    /// Returns an error for a failed NWPS request.
    pub fn reach(&self, reach_id: &str) -> Result<Value, crate::Error> {
        self.inner
            .call("nwps-flood.reach", &json!({"reachId": reach_id}))
    }

    /// Returns streamflow forecasts for a reach.
    ///
    /// # Errors
    /// Returns an error for a failed NWPS request.
    pub fn reach_streamflow(
        &self,
        reach_id: &str,
        series: Option<&str>,
    ) -> Result<Value, crate::Error> {
        let mut params = json!({"reachId": reach_id});
        if let Some(series) = series {
            params["series"] = Value::String(series.to_owned());
        }
        self.inner.call("nwps-flood.reach-streamflow", &params)
    }

    /// Queries NOAA OCM sea-level-rise inundation for one rise height.
    ///
    /// # Errors
    /// Returns an error for unsupported rise heights, invalid query parameters,
    /// or a failed `ArcGIS` request.
    pub fn slr_query(&self, feet: u8, params: &Value) -> Result<Value, crate::Error> {
        let mut request = params
            .as_object()
            .cloned()
            .ok_or_else(|| crate::Error::message("ArcGIS parameters must be a JSON object"))?;
        if !(1..=6).contains(&feet) {
            return Err(crate::Error::message(
                "sea-level rise height must be 1 through 6 feet",
            ));
        }
        request.insert("feet".to_owned(), Value::from(feet));
        self.inner
            .call("nwps-flood.ocm-slr", &Value::Object(request))
    }

    /// Queries the NOAA OCM coastal flood hazard service.
    ///
    /// # Errors
    /// Returns an error for unsupported parameters or a failed `ArcGIS` request.
    pub fn coastal_flood(&self, layer: u32, params: &Value) -> Result<Value, crate::Error> {
        self.inner
            .call("nwps-flood.ocm-coastal-flood", &with_layer(layer, params)?)
    }

    /// Queries a nowCOAST `MapServer` layer.
    ///
    /// # Errors
    /// Returns an error for unsupported parameters or a failed `ArcGIS` request.
    pub fn nowcoast_query(
        &self,
        service: &str,
        layer: u32,
        params: &Value,
    ) -> Result<Value, crate::Error> {
        let mut request = with_layer(layer, params)?;
        request["service"] = Value::String(service.to_owned());
        self.inner.call("nwps-flood.nowcoast-query", &request)
    }

    /// Exports a nowCOAST map image or export metadata.
    ///
    /// # Errors
    /// Returns an error for unsupported parameters or a failed `ArcGIS` request.
    pub fn nowcoast_export(&self, service: &str, params: &Value) -> Result<Value, crate::Error> {
        let mut request = params
            .as_object()
            .cloned()
            .ok_or_else(|| crate::Error::message("ArcGIS parameters must be a JSON object"))?;
        request.insert("service".to_owned(), Value::String(service.to_owned()));
        self.inner
            .call("nwps-flood.nowcoast-export", &Value::Object(request))
    }
}

fn with_identifier(identifier: &str, params: &Value) -> Result<Value, crate::Error> {
    let mut request = params
        .as_object()
        .cloned()
        .ok_or_else(|| crate::Error::message("NWPS parameters must be a JSON object"))?;
    request.insert(
        "identifier".to_owned(),
        Value::String(identifier.to_owned()),
    );
    Ok(Value::Object(request))
}

fn with_layer(layer: u32, params: &Value) -> Result<Value, crate::Error> {
    let mut request = params
        .as_object()
        .cloned()
        .ok_or_else(|| crate::Error::message("ArcGIS parameters must be a JSON object"))?;
    request.insert("layer".to_owned(), Value::from(layer));
    Ok(Value::Object(request))
}
