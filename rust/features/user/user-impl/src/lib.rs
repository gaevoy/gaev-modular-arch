//! User feature implementation.
//!
//! The public surface is two functions — the Rust counterpart of .NET's
//! `AddUserFeature()` / `UseUserFeature()`:
//!
//! * [`service`] builds the service and hands it out as the contract trait object.
//! * [`router`] returns the feature's HTTP endpoints, already bound to that service.
//!
//! The concrete service type is private to this crate, so the host cannot even name it.

use std::sync::Arc;

use user_contract::UserService;
use utoipa_axum::router::OpenApiRouter;

mod routes;
mod service;

/// Creates the User feature's service.
pub fn service() -> Arc<dyn UserService> {
    Arc::new(service::InMemoryUserService::default())
}

/// Returns the User feature's endpoints (with OpenAPI metadata), bound to `users`.
pub fn router(users: Arc<dyn UserService>) -> OpenApiRouter {
    routes::router(users)
}
