//! Currency feature implementation.
//!
//! The public surface is two functions — the Rust counterpart of .NET's
//! `AddCurrencyFeature()` / `UseCurrencyFeature()`:
//!
//! * [`service`] builds the service and hands it out as the contract trait object.
//! * [`router`] returns the feature's HTTP endpoints, already bound to that service.
//!
//! The concrete service type is private to this crate, so the host cannot even name it.

use std::sync::Arc;

use currency_contract::CurrencyService;
use utoipa_axum::router::OpenApiRouter;

mod routes;
mod service;

/// Creates the Currency feature's service.
pub fn service() -> Arc<dyn CurrencyService> {
    Arc::new(service::FixedRateCurrencyService)
}

/// Returns the Currency feature's endpoints (with OpenAPI metadata), bound to `currency`.
pub fn router(currency: Arc<dyn CurrencyService>) -> OpenApiRouter {
    routes::router(currency)
}
