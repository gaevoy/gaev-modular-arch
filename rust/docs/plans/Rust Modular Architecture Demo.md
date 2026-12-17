# Plan: Rust Modular Architecture Demo

## Context

Mirror the .NET modular architecture (DIP + contract/impl split + one composition root) in Rust. The result should feel native to Rust developers: no runtime DI container, no reflection, a minimal set of widely used third-party crates.

Same 3 features as React and .NET: **User**, **Currency**, **Dashboard**.

---

## Decisions (agreed before implementation)

| Topic | Decision | Rejected alternatives |
|---|---|---|
| Dependency injection | Hand-wired composition root in `host`, `Arc<dyn Trait>` everywhere | DI crates (e.g. `shaku`): niche, not idiomatic. Generics (`Dashboard<U: UserService>`): type parameters leak into handlers and the host. |
| Async contracts | `async-trait` crate | Native `async fn` in traits: not dyn-compatible yet. Sync in-memory services: drift from the .NET `Task<T>` signatures. |
| Web framework | `axum` + `tokio` | — |
| Swagger | `utoipa` + `utoipa-axum` + `utoipa-swagger-ui` (vendored assets) | Skip Swagger |
| Money | `f64` (documented as demo-only) | `rust_decimal` (exact, but an extra crate), `u64` (can't hold rates like `0.92`) |
| Errors | `Result` + hand-written error enum | `thiserror`, `anyhow` |
| Crates per feature | Two (`-contract` + `-impl`), named like React | One crate with `pub(crate)`. See the README for the pros and cons. |
| `ToSchema` derives | In contract crates (orphan rule) | Optional `openapi` cargo feature |
| Tests | Unit tests for every service and router, fakes for cross-feature deps, end-to-end tests in `host/tests` | — |

---

## Directory Structure

```
rust/
├── Cargo.toml                        ← workspace, [workspace.dependencies], lints
├── README.md
├── host/                             ← composition root (lib) + main.rs (bin) + tests/api.rs
└── features/
    ├── user/{user-contract, user-impl, README.md}
    ├── currency/{currency-contract, currency-impl, README.md}
    └── dashboard/{dashboard-contract, dashboard-impl, README.md}
```

## Crate Graph

```
host
  ├── user-contract, currency-contract, dashboard-contract
  ├── user-impl       → user-contract
  ├── currency-impl   → currency-contract
  └── dashboard-impl  → dashboard-contract + user-contract + currency-contract
```

## Verification

```bash
cd rust
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run -p host
# GET  /users                                       → []
# POST /users {"name":"Alice","email":"a@x.com"}    → 201 + Location
# GET  /users/{id}                                  → Alice
# GET  /currency/convert?amount=100&from=USD&to=EUR → {"result":92.0,"rate":0.92,...}
# GET  /currency/convert?amount=1&from=USD&to=JPY   → 400 "No rate for USD->JPY"
# GET  /dashboard                                   → {"totalUsers":1,"sampleConversion":"100 USD = 92.00 EUR (rate 0.92)"}
# GET  /swagger/                                    → Swagger UI
```
