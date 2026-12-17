use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use dashboard_contract::{Dashboard, DashboardService};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

pub(crate) fn router(dashboard: Arc<dyn DashboardService>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(get_dashboard))
        .with_state(dashboard)
}

/// Cross-feature summary (user count + sample conversion).
#[utoipa::path(get, path = "/dashboard", tag = "dashboard",
    responses((status = 200, body = Dashboard)))]
async fn get_dashboard(State(dashboard): State<Arc<dyn DashboardService>>) -> Json<Dashboard> {
    Json(dashboard.get_dashboard().await)
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;
    use crate::service::fakes::{FakeCurrency, FakeUsers};

    #[tokio::test]
    async fn returns_summary_as_camel_case_json() {
        let svc = crate::service(Arc::new(FakeUsers(2)), Arc::new(FakeCurrency(0.5)));
        let app: Router = router(svc).into();

        let response = app
            .oneshot(Request::get("/dashboard").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            body,
            json!({"totalUsers": 2, "sampleConversion": "100 USD = 50.00 EUR (rate 0.5)"})
        );
    }
}
