# Rust Modular Architecture Demo

A demonstration of the **[Dependency Inversion Principle](https://en.wikipedia.org/wiki/Dependency_inversion_principle) applied at the crate level**. It uses the same architectural idea as the [React](../react/README.md) and [.NET](../dotnet/README.md) versions, expressed through a Cargo workspace, trait objects and [axum](https://github.com/tokio-rs/axum).

[Architecture plan](docs/plans/Rust%20Modular%20Architecture%20Demo.md) · [Implementation issues](docs/ISSUES.md)

> **This is a demo project.** The goal is to illustrate architectural principles with minimal noise. Third-party crates are kept to a small set of widely used ones (see [Dependencies](#dependencies)). There is no DI framework, no ORM, no `thiserror`/`anyhow`, no `tracing`, no `mockall`. Plain Rust (traits, `Arc`, crate privacy) plus Cargo is enough to demonstrate the pattern.

## Overview and Motivation

In a single crate (or a tangle of crates) it is tempting to let features reach into each other's concrete types. Over time everything depends on everything. The pattern shown here enforces a hard boundary:

- **Contract crates** export only traits and data types. They have no dependencies on other workspace crates.
- **Impl crates** contain the concrete logic. They may depend on *their own* contract and on the contracts of other features. They never depend on another feature's impl.
- **Host** is the only place where contracts are wired to implementations. It knows about everything so that nothing else has to.

The result: you can swap, stub, or extract any feature without touching other features' source code.

## Crate Types

| Type | Allowed dependencies | Contains |
|---|---|---|
| `*-contract` | none (no workspace crates) | `trait XxxService`, data structs, error enums |
| `*-impl` | own contract + other contracts | private service struct, `service()` + `router()` |
| `host` | all contracts + all impls | composition root (`lib.rs`), `main.rs` |

Rules enforced by Cargo and the compiler (not by convention or code review):

- An impl crate *cannot* use another impl crate. Its `Cargo.toml` has no such dependency, so the code does not compile:
  ```
  error[E0433]: cannot find module or crate `user_impl` in this scope
  ```
- The host *cannot* name a concrete service type, because it is private to its crate:
  ```
  error[E0603]: module `service` is private
  ```
- Contract crates have no `path = ...` dependencies at all.

## Dependency Graph

```mermaid
flowchart BT
    HOST["host"]

    subgraph user["User Feature"]
        UC["user-contract"]
        UI["user-impl"]
    end

    subgraph dashboard["Dashboard Feature"]
        DC["dashboard-contract"]
        DI["dashboard-impl"]
    end

    subgraph currency["Currency Feature"]
        CC["currency-contract"]
        CI["currency-impl"]
    end

    UI --> UC
    CI --> CC
    DI --> DC
    DI --> UC
    DI --> CC

    HOST --> UI
    HOST --> CI
    HOST --> DI

    classDef contracts fill:#1a3a5c,stroke:#5b9bd5,color:#cce5ff
    classDef impl fill:#2a3a1a,stroke:#7daf3d,color:#d5f0b0
    classDef host fill:#3a1a1a,stroke:#d54b4b,color:#ffd5d5

    class UC,CC,DC contracts
    class UI,CI,DI impl
    class HOST host

    style user fill:none,stroke:#888,stroke-dasharray:5 5
    style currency fill:none,stroke:#888,stroke-dasharray:5 5
    style dashboard fill:none,stroke:#888,stroke-dasharray:5 5
```

**Legend:** blue: contract (traits & data types) &nbsp;·&nbsp; green: impl (services & endpoints) &nbsp;·&nbsp; red: host (wiring only)

## Mapping from .NET

| .NET | Rust |
|---|---|
| `Gaev.ModularArch.slnx` | `Cargo.toml` workspace; third-party versions pinned once in `[workspace.dependencies]` |
| `Gaev.User.Contracts` project | `user-contract` crate |
| `Gaev.User.Impl` project | `user-impl` crate |
| `<ProjectReference>` | `user-contract = { path = "../user-contract" }` |
| `interface IUserService` | `trait UserService: Send + Sync` |
| `record UserDto` | `struct User` with `#[derive(Serialize, Deserialize, ToSchema)]` |
| `internal sealed class UserService` | `pub(crate) struct InMemoryUserService` |
| `AddUserFeature()` | `user_impl::service() -> Arc<dyn UserService>` |
| `UseUserFeature()` | `user_impl::router(Arc<dyn UserService>) -> OpenApiRouter` |
| `IServiceCollection` / DI container | `host::Services`, a plain struct of `Arc<dyn Trait>` fields |
| Constructor injection | `dashboard_impl::service(users.clone(), currency.clone())` |
| `throw InvalidOperationException` | `Err(CurrencyError::UnsupportedPair { .. })` |
| Swashbuckle | `utoipa` + `utoipa-axum` + `utoipa-swagger-ui` |

## The `service()` + `router()` Convention

Each impl crate exposes exactly two public functions from its `lib.rs`. Everything else is private:

```rust
// user-impl/src/lib.rs
pub fn service() -> Arc<dyn UserService> {
    Arc::new(service::InMemoryUserService::default())
}

pub fn router(users: Arc<dyn UserService>) -> OpenApiRouter {
    routes::router(users)
}
```

`router()` binds the feature's own state (`.with_state(users)`) before returning. So the host merges ready-made routers and never needs a global `AppState` type that knows every feature.

The host wires everything in one place:

```rust
// host/src/lib.rs
impl Services {
    pub fn new() -> Self {
        let users = user_impl::service();
        let currency = currency_impl::service();
        let dashboard = dashboard_impl::service(users.clone(), currency.clone());
        Self { users, currency, dashboard }
    }
}

pub fn app(services: Services) -> Router {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(user_impl::router(services.users))
        .merge(currency_impl::router(services.currency))
        .merge(dashboard_impl::router(services.dashboard))
        .split_for_parts();

    router.merge(SwaggerUi::new("/swagger").url("/swagger/v1/swagger.json", api))
}
```

## Cross-Feature Injection (Dashboard Example)

`SummaryDashboardService` lives in `dashboard-impl`. It holds the other features only as contract trait objects:

```rust
pub(crate) struct SummaryDashboardService {
    users: Arc<dyn UserService>,          // from user-contract
    currency: Arc<dyn CurrencyService>,   // from currency-contract
}
```

The host passes in the real `InMemoryUserService` and `FixedRateCurrencyService` (as trait objects). `dashboard-impl` has no dependency on `user-impl` or `currency-impl`. Its tests pass in hand-written fakes instead.

## Design Decisions

### Trait objects (`Arc<dyn Trait>`), not generics

Rust offers two ways to inject a dependency: a trait object (`Arc<dyn UserService>`) or a type parameter (`struct Dashboard<U: UserService>`). This demo uses trait objects only. That is also what axum's own [dependency-injection example](https://github.com/tokio-rs/axum/blob/main/examples/dependency-injection/src/main.rs) recommends: *"Using trait objects is recommended unless you really need generics."*

- Generics would leak type parameters into every handler, state type and the host (`DashboardServiceImpl<InMemoryUserService, FixedRateCurrencyService>`), which works against hiding the impl.
- The cost of dynamic dispatch is negligible next to I/O.

There is no DI framework. Wiring by hand in `main` (a "composition root") is the normal Rust approach. The compiler checks the whole graph, so there are no runtime resolution errors.

### `async-trait` for async contracts

`UserService` and `DashboardService` are async, mirroring the .NET `Task<T>` signatures. Native `async fn` in traits is stable, but such traits are not yet *dyn-compatible*: `Arc<dyn UserService>` does not compile with a native `async fn`. The [`async-trait`](https://crates.io/crates/async-trait) crate is the standard workaround: one `#[async_trait]` attribute on the trait and on each impl. `CurrencyService::convert` is synchronous, like `ICurrencyService.Convert` in .NET.

### One crate vs two crates per feature

Rust developers often model a feature as **one crate** with modules and `pub(crate)` for privacy. This demo deliberately uses **two crates** (`-contract` + `-impl`), matching the .NET and React versions.

| | One crate per feature (`user` with `pub mod contract` + private impl) | Two crates (`user-contract` + `user-impl`) |
|---|---|---|
| Boilerplate | ✅ One `Cargo.toml` per feature | ❌ Two `Cargo.toml`s per feature |
| Familiar to Rust devs | ✅ Most common layout | ⚠️ Common in large workspaces, usually named `*-api` / `*-types` / `*-core` |
| Consumers see only the contract | ❌ `dashboard` depends on all of `user`, so it can call the public `user::service()` and build a second, separate user store behind the host's back | ✅ `dashboard-impl` cannot reach `user-impl` at all; the compiler rejects it |
| Consumer's transitive dependencies | ❌ Depending on `user` pulls in everything the impl uses (axum, a DB driver, …) | ✅ `user-contract` is just `serde` + `utoipa` + `uuid` |
| Rebuilds | ❌ Editing user internals recompiles `dashboard` | ✅ Editing `user-impl` recompiles only `user-impl` and `host`. Contracts rarely change. |
| Swapping the impl | ⚠️ Inside the same crate | ✅ Add `user-http-client-impl` (for example, after extracting a microservice), change one line in `host` |
| Orphan rule friction | ✅ Contract types are local everywhere in the crate | ⚠️ The impl crate can't add a foreign trait (for example, `ToSchema`) to a contract type. It must be derived in the contract (see below). |

Cargo features can't stand in for the split (for example, `user = { …, default-features = false }` in dashboard, with an `impl` feature on in host). Cargo *unifies* features across the build: when the host enables `impl`, dashboard is compiled against the same `user` with `impl` on, and the boundary silently disappears.

**Verdict:** for a codebase whose point is hard, compiler-enforced feature boundaries, two crates per feature is worth the extra `Cargo.toml`. For a small app, one crate with `pub(crate)` is fine. The `-contract` name is kept for consistency with the React and .NET versions; in the wider Rust ecosystem you'd more often see `-api` or `-types`.

### `serde` and `utoipa` derives live in the contract crates

Contract types derive `Serialize`, `Deserialize` and `ToSchema`. Shared `serde` derives are normal in Rust. `ToSchema` (from utoipa, for Swagger) needs more explanation:

- .NET's Swashbuckle uses runtime reflection, so contracts need nothing. Rust has no reflection, so the schema must be generated at compile time by a derive on the type itself.
- Rust's **orphan rule** forbids `impl ToSchema for User` in `user-impl` (both the trait and the type are foreign there), so the derive must sit in `user-contract`.

Contracts therefore depend on `utoipa`. A stricter alternative is an optional `openapi` cargo feature on each contract crate, with `#[cfg_attr(feature = "openapi", derive(ToSchema))]`, enabled by the host. It wasn't adopted here: it adds config noise for little gain in a demo, and Cargo feature unification means the derive is compiled in anyway whenever the host is built.

### Money is `f64`

`ConversionResult` uses `f64` for simplicity and to keep the dependency list short. Binary floating point can't represent most decimal fractions exactly, so **don't use `f64` for real money**. Use integer minor units (`i64` cents) or a decimal type such as [`rust_decimal`](https://crates.io/crates/rust_decimal), the counterpart of .NET's `decimal`. Results here are rounded to 2 decimals, which is fine for a demo.

### Errors are values

`CurrencyService::convert` returns `Result<ConversionResult, CurrencyError>` instead of throwing. `CurrencyError` is an enum with a hand-written `Display` + `std::error::Error` (no `thiserror`). The endpoint maps it to `400 Bad Request` with the message as the body. The .NET version throws, which surfaces as a 500. The dashboard handles a failed conversion by showing *"Sample conversion unavailable: …"* instead of failing.

### User ids are UUID v7

The in-memory store is a `RwLock<BTreeMap<Uuid, User>>`. Ids are created with `Uuid::now_v7()`, which is time-ordered, so `GET /users` lists users in creation order. (A `HashMap` would return them in random order.) The `RwLock` is required: the compiler won't let a service shared across request threads mutate a plain map. The .NET `Dictionary` has no such guard.

## Testing

Tests sit next to the code they cover, as is usual in Rust:

| Where | What |
|---|---|
| `*-impl/src/service.rs` → `mod tests` | Service logic (unit tests) |
| `*-impl/src/routes.rs` → `mod tests` | HTTP behaviour of the feature's router: status codes, JSON shape, error cases. Driven in-process with `tower::ServiceExt::oneshot`, no network. |
| `dashboard-impl/src/service.rs` → `mod fakes` | Hand-written fakes of `UserService` / `CurrencyService`. This is where the DIP pays off: the dashboard is tested without the user or currency impls. |
| `host/tests/api.rs` | End-to-end against the fully wired app: cross-feature flow, every route mounted, OpenAPI document, Swagger UI |

Contract crates have no logic, so they have no tests.

```bash
cargo test                                   # all tests
cargo clippy --all-targets -- -D warnings    # lints
cargo fmt --check                            # formatting
```

## Dependencies

| Crate | Why |
|---|---|
| [`axum`](https://crates.io/crates/axum) + [`tokio`](https://crates.io/crates/tokio) | HTTP server and async runtime (the de-facto standard pair) |
| [`serde`](https://crates.io/crates/serde) + [`serde_json`](https://crates.io/crates/serde_json) | JSON |
| [`uuid`](https://crates.io/crates/uuid) | `Guid` equivalent |
| [`async-trait`](https://crates.io/crates/async-trait) | Async methods on `dyn`-compatible traits |
| [`utoipa`](https://crates.io/crates/utoipa) + [`utoipa-axum`](https://crates.io/crates/utoipa-axum) + [`utoipa-swagger-ui`](https://crates.io/crates/utoipa-swagger-ui) | OpenAPI document generated from code, plus Swagger UI (assets vendored: no download at build time) |
| [`tower`](https://crates.io/crates/tower) (dev only) | `oneshot` for in-process HTTP tests; already a dependency of axum |

## Features

Each feature lives in its own subfolder under `features/`. That folder is the feature boundary.

| Feature | Description |
|---|---|
| [User](features/user/README.md) | User management: create and look up users |
| [Currency](features/currency/README.md) | Currency conversion |
| [Dashboard](features/dashboard/README.md) | Cross-feature summary (user count + sample conversion) |

## How to Add a New Feature

1. Create the contract crate: `cargo new --lib features/myfeature/myfeature-contract`
2. Add the trait (`pub trait MyFeatureService: Send + Sync`) and data types. Depend only on third-party crates (`serde.workspace = true`, …), never on a workspace crate.
3. Create the impl crate: `cargo new --lib features/myfeature/myfeature-impl`
4. Depend on your own contract: `myfeature-contract = { path = "../myfeature-contract" }`
5. Add `path` dependencies on any other *contracts* you need (never another impl).
6. Implement the trait on a `pub(crate)` struct in a private module.
7. In `lib.rs`, expose only `pub fn service(...) -> Arc<dyn MyFeatureService>` and `pub fn router(...) -> OpenApiRouter`.
8. Add `[lints] workspace = true` and `version/edition/publish.workspace = true` to both `Cargo.toml`s (`features/*/*` is already a workspace member glob).
9. In `host`: add both crates as dependencies, add a field to `Services`, and `.merge(myfeature_impl::router(...))` in `app()`.
10. Add tests next to the service and the routes.

## Getting Started

```bash
cd rust
cargo run -p host
```

The app starts on `http://127.0.0.1:5000` (override with `ADDR=0.0.0.0:8080`). Open `http://127.0.0.1:5000/swagger/` for the Swagger UI; the OpenAPI document is at `/swagger/v1/swagger.json`.

### Available Endpoints

| Method | Path | Description |
|---|---|---|
| GET | `/users` | List all users (in creation order) |
| GET | `/users/{id}` | Get a user by UUID |
| POST | `/users` | Create a user `{"name":"…","email":"…"}` |
| GET | `/currency/convert?amount=100&from=USD&to=EUR` | Convert currency |
| GET | `/dashboard` | Cross-feature summary (user count + sample conversion) |
