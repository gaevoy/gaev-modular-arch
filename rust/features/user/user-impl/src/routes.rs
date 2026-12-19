use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use user_contract::{CreateUserRequest, User, UserService};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type Users = State<Arc<dyn UserService>>;

pub(crate) fn router(users: Arc<dyn UserService>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(list_users, create_user))
        .routes(routes!(get_user))
        .with_state(users)
}

/// List all users.
#[utoipa::path(get, path = "/users", tag = "users",
    responses((status = 200, body = Vec<User>)))]
async fn list_users(State(users): Users) -> Json<Vec<User>> {
    Json(users.list_users().await)
}

/// Get a user by id.
#[utoipa::path(get, path = "/users/{id}", tag = "users",
    params(("id" = Uuid, Path, description = "User id")),
    responses((status = 200, body = User), (status = 404, description = "User not found")))]
async fn get_user(State(users): Users, Path(id): Path<Uuid>) -> Result<Json<User>, StatusCode> {
    users
        .get_user(id)
        .await
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// Create a user.
#[utoipa::path(post, path = "/users", tag = "users",
    request_body = CreateUserRequest,
    responses((status = 201, body = User)))]
async fn create_user(
    State(users): Users,
    Json(request): Json<CreateUserRequest>,
) -> impl IntoResponse {
    let user = users.create_user(request).await;
    let location = format!("/users/{}", user.id);
    (
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(user),
    )
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;

    fn app() -> Router {
        router(crate::service()).into()
    }

    async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Option<String>, Value) {
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let location = response
            .headers()
            .get(header::LOCATION)
            .map(|v| v.to_str().unwrap().to_owned());
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, location, body)
    }

    fn get(uri: &str) -> Request<Body> {
        Request::get(uri).body(Body::empty()).unwrap()
    }

    fn post_json(uri: &str, body: Value) -> Request<Body> {
        Request::post(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    #[tokio::test]
    async fn list_is_empty_initially() {
        let (status, _, body) = send(&app(), get("/users")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!([]));
    }

    #[tokio::test]
    async fn create_returns_201_with_location_and_user() {
        let request = post_json(
            "/users",
            json!({"name": "Alice", "email": "alice@example.com"}),
        );
        let (status, location, body) = send(&app(), request).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body["name"], "Alice");
        assert_eq!(body["email"], "alice@example.com");
        let id = body["id"].as_str().unwrap();
        assert_eq!(location.as_deref(), Some(format!("/users/{id}").as_str()));
    }

    #[tokio::test]
    async fn created_user_is_reachable_by_id_and_in_list() {
        let app = app();
        let request = post_json(
            "/users",
            json!({"name": "Alice", "email": "alice@example.com"}),
        );
        let (_, location, created) = send(&app, request).await;

        let (status, _, fetched) = send(&app, get(&location.unwrap())).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(fetched, created);

        let (_, _, list) = send(&app, get("/users")).await;
        assert_eq!(list, json!([created]));
    }

    #[tokio::test]
    async fn unknown_id_returns_404() {
        let (status, _, _) = send(&app(), get(&format!("/users/{}", Uuid::new_v4()))).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn malformed_id_returns_400() {
        let (status, _, _) = send(&app(), get("/users/not-a-uuid")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn invalid_body_is_rejected() {
        let (status, _, _) = send(&app(), post_json("/users", json!({"name": "NoEmail"}))).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}
