//! End-to-end tests against the fully wired app: real impls, real routing, no network.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use tower::ServiceExt;

fn app() -> Router {
    host::app(host::Services::new())
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn dashboard_sees_users_created_through_the_user_feature() {
    let app = app();

    let (_, dashboard) = send(&app, get("/dashboard")).await;
    assert_eq!(dashboard["totalUsers"], 0);

    for name in ["Alice", "Bob"] {
        let request = Request::post("/users")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"name": name, "email": "x@example.com"}).to_string(),
            ))
            .unwrap();
        let (status, _) = send(&app, request).await;
        assert_eq!(status, StatusCode::CREATED);
    }

    let (status, dashboard) = send(&app, get("/dashboard")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        dashboard,
        json!({"totalUsers": 2, "sampleConversion": "100 USD = 92.00 EUR (rate 0.92)"})
    );
}

#[tokio::test]
async fn every_feature_is_mounted() {
    let app = app();
    assert_eq!(send(&app, get("/users")).await.0, StatusCode::OK);
    assert_eq!(
        send(&app, get("/currency/convert?amount=1&from=USD&to=GBP"))
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(send(&app, get("/dashboard")).await.0, StatusCode::OK);
}

#[tokio::test]
async fn openapi_document_lists_every_feature_endpoint() {
    let (status, doc) = send(&app(), get("/swagger/v1/swagger.json")).await;
    assert_eq!(status, StatusCode::OK);

    let mut paths: Vec<&str> = doc["paths"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    paths.sort_unstable();
    assert_eq!(
        paths,
        ["/currency/convert", "/dashboard", "/users", "/users/{id}"]
    );

    let users = &doc["paths"]["/users"];
    assert!(users["get"].is_object() && users["post"].is_object());
    for schema in ["User", "CreateUserRequest", "ConversionResult", "Dashboard"] {
        assert!(
            doc["components"]["schemas"][schema].is_object(),
            "missing schema {schema}"
        );
    }
}

#[tokio::test]
async fn swagger_ui_is_served() {
    let response = app().oneshot(get("/swagger/")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response.headers()[header::CONTENT_TYPE].to_str().unwrap();
    assert!(content_type.starts_with("text/html"), "{content_type}");
}
