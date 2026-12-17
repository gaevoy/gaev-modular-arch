use std::sync::Arc;

use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use currency_contract::{ConversionResult, CurrencyService};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

pub(crate) fn router(currency: Arc<dyn CurrencyService>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(convert))
        .with_state(currency)
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct ConvertQuery {
    /// Amount to convert, e.g. 100
    amount: f64,
    /// Source currency code, e.g. USD
    from: String,
    /// Target currency code, e.g. EUR
    to: String,
}

/// Convert an amount between currencies.
#[utoipa::path(get, path = "/currency/convert", tag = "currency",
    params(ConvertQuery),
    responses(
        (status = 200, body = ConversionResult),
        (status = 400, description = "Missing/invalid parameters or unsupported currency pair", body = String),
    ))]
async fn convert(
    State(currency): State<Arc<dyn CurrencyService>>,
    Query(q): Query<ConvertQuery>,
) -> Result<Json<ConversionResult>, (StatusCode, String)> {
    currency
        .convert(q.amount, &q.from, &q.to)
        .map(Json)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;

    async fn get(uri: &str) -> (StatusCode, Vec<u8>) {
        let app: Router = router(crate::service()).into();
        let response = app
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        (
            status,
            to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
    }

    #[tokio::test]
    async fn converts_and_returns_camel_case_json() {
        let (status, body) = get("/currency/convert?amount=100&from=USD&to=EUR").await;
        assert_eq!(status, StatusCode::OK);
        let body: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            body,
            json!({"amount": 100.0, "from": "USD", "to": "EUR", "result": 92.0, "rate": 0.92})
        );
    }

    #[tokio::test]
    async fn unsupported_pair_returns_400_with_reason() {
        let (status, body) = get("/currency/convert?amount=1&from=USD&to=JPY").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(String::from_utf8(body).unwrap(), "No rate for USD->JPY");
    }

    #[tokio::test]
    async fn missing_parameter_returns_400() {
        let (status, _) = get("/currency/convert?amount=1&from=USD").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn non_numeric_amount_returns_400() {
        let (status, _) = get("/currency/convert?amount=abc&from=USD&to=EUR").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}
