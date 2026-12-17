# Dashboard Feature

Provides a cross-feature summary combining user count and a sample currency conversion. It shows how an impl crate can depend on other features' contracts without depending on their implementations.

**Owner:** John Doe

## Crates

| Crate | Public API |
|---|---|
| `dashboard-contract` | `trait DashboardService`, `struct Dashboard` |
| `dashboard-impl` | `service(Arc<dyn UserService>, Arc<dyn CurrencyService>) -> Arc<dyn DashboardService>`, `router(Arc<dyn DashboardService>) -> OpenApiRouter` |

The implementation (`SummaryDashboardService`) is private to `dashboard-impl`. If the sample conversion fails, the dashboard still renders, with *"Sample conversion unavailable: …"*. Its tests use hand-written fakes of the User and Currency contracts.

## Endpoints

| Method | Path | Description |
|---|---|---|
| GET | `/dashboard` | Cross-feature summary (user count + sample conversion) |

## Dependencies

| Feature | Contract used |
|---|---|
| [User](../user/README.md) | `UserService` |
| [Currency](../currency/README.md) | `CurrencyService` |
