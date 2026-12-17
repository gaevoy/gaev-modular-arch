# Currency Feature

Performs currency conversion between supported currency codes (USD, EUR, GBP) using fixed exchange rates.

**Owner:** John Doe

## Crates

| Crate | Public API |
|---|---|
| `currency-contract` | `trait CurrencyService`, `struct ConversionResult`, `enum CurrencyError` |
| `currency-impl` | `service() -> Arc<dyn CurrencyService>`, `router(Arc<dyn CurrencyService>) -> OpenApiRouter` |

The implementation (`FixedRateCurrencyService`) is private to `currency-impl`. Currency codes are case-insensitive. Results are rounded to 2 decimals. Amounts are `f64` for simplicity; see [Money is `f64`](../../README.md#money-is-f64).

## Endpoints

| Method | Path | Description |
|---|---|---|
| GET | `/currency/convert?amount=100&from=USD&to=EUR` | Convert an amount between currencies (`400` for an unsupported pair or bad parameters) |

## Dependencies

None: this feature has no cross-feature contract dependencies.
