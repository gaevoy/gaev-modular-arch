//! Dashboard feature implementation.
//!
//! The public surface is two functions — the Rust counterpart of .NET's
//! `AddDashboardFeature()` / `UseDashboardFeature()`:
//!
//! * [`service`] builds the service from *other features' contracts* and hands it out as the
//!   contract trait object. This is constructor injection: the host passes the dependencies in.
//! * [`router`] returns the feature's HTTP endpoints, already bound to that service.
//!
//! The concrete service type is private to this crate, so the host cannot even name it.

use std::sync::Arc;

use currency_contract::CurrencyService;
use dashboard_contract::DashboardService;
use user_contract::UserService;
use utoipa_axum::router::OpenApiRouter;

mod routes;
mod service;

/// Creates the Dashboard feature's service. Depends only on the User and Currency *contracts*.
pub fn service(
    users: Arc<dyn UserService>,
    currency: Arc<dyn CurrencyService>,
) -> Arc<dyn DashboardService> {
    Arc::new(service::SummaryDashboardService::new(users, currency))
}

/// Returns the Dashboard feature's endpoints (with OpenAPI metadata), bound to `dashboard`.
pub fn router(dashboard: Arc<dyn DashboardService>) -> OpenApiRouter {
    routes::router(dashboard)
}
