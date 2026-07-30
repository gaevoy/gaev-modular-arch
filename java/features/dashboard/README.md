# Dashboard Feature

Provides a cross-feature summary combining user count and a sample currency conversion. Demonstrates how an impl module can depend on other features' contracts without importing their implementations.

**Owner:** John Doe

## Key Interfaces

| Interface | Exported from |
|---|---|
| `DashboardService` | `dashboard-contract` |

## Endpoints

| Method | Path | Description |
|---|---|---|
| GET | `/dashboard` | Cross-feature summary (user count + sample conversion) |

## Dependencies

| Feature | Contract used |
|---|---|
| [User](../user/README.md) | `UserService` |
| [Currency](../currency/README.md) | `CurrencyService` |
