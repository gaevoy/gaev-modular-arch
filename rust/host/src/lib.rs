//! Composition root — the Rust counterpart of .NET's `Program.cs`.
//!
//! This is the only crate that depends on `*-impl` crates. It builds every service once,
//! hands each feature its dependencies as contract trait objects, and merges the feature routers.
//! After this point nothing refers to a concrete type — everything goes through contracts.

use std::sync::Arc;

use axum::Router;
use currency_contract::CurrencyService;
use dashboard_contract::DashboardService;
use user_contract::UserService;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

/// Every service in the application, typed by contract only.
pub struct Services {
    pub users: Arc<dyn UserService>,
    pub currency: Arc<dyn CurrencyService>,
    pub dashboard: Arc<dyn DashboardService>,
}

impl Services {
    /// Wires contracts to implementations (the equivalent of `builder.Services.AddXxxFeature()`).
    pub fn new() -> Self {
        let users = user_impl::service();
        let currency = currency_impl::service();
        let dashboard = dashboard_impl::service(users.clone(), currency.clone());
        Self {
            users,
            currency,
            dashboard,
        }
    }
}

impl Default for Services {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(OpenApi)]
#[openapi(info(title = "Gaev Modular Arch"))]
struct ApiDoc;

/// Builds the HTTP app (the equivalent of `app.UseXxxFeature()` + Swagger).
pub fn app(services: Services) -> Router {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(user_impl::router(services.users))
        .merge(currency_impl::router(services.currency))
        .merge(dashboard_impl::router(services.dashboard))
        .split_for_parts();

    router.merge(SwaggerUi::new("/swagger").url("/swagger/v1/swagger.json", api))
}
