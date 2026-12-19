# Plan: Rust Modular Architecture Demo

## Context

Mirror the .NET modular architecture (DIP + contract/impl split + one composition root) in Rust, next to the [React](../../../react/README.md) and [.NET](../../../dotnet/README.md) versions. Same 3 features: **User**, **Currency**, **Dashboard**.

Requirements from the request:

- The approach must feel **native to Rust developers**, not like C# written in Rust.
- Use **as few third-party crates as possible**. Those that are used must be **well-known and popular**.
- Ask for approval where unsure.

---

## 1. Initial Proposal

### Starting point: the .NET implementation

- Each feature has a `*.Contracts` project (interfaces + records only) and a `*.Impl` project (`internal sealed` service + `RegistrationExtensions` with `AddXxxFeature()` / `UseXxxFeature()`).
- Project references enforce the rules: an Impl never references another Impl. Dashboard's Impl uses only the User and Currency contracts.
- `Program.cs` is the only place where contracts are connected to implementations, via `Microsoft.Extensions.DependencyInjection`. Endpoints are Minimal APIs, plus Swashbuckle for Swagger.

### Proposed Rust mapping

Rust has no runtime-reflection DI container culture. The idiomatic approach is a **composition root**: build everything by hand in `main` and pass trait objects into constructors.

| .NET | Rust |
|---|---|
| `Gaev.ModularArch.slnx` | `rust/Cargo.toml` workspace, with crate versions pinned once in `[workspace.dependencies]` |
| `Gaev.User.Contracts` | `features/user/user-contract`: `trait UserService`, `struct User`, error types |
| `Gaev.User.Impl` | `features/user/user-impl`: a private `struct` that implements the trait |
| `internal sealed class` | crate-private type: the host can't even name it |
| `AddUserFeature()` | `pub fn service() -> Arc<dyn UserService>` |
| `UseUserFeature()` | `pub fn router(svc) -> axum::Router`, with the feature's own state already attached |
| DI constructor injection | `dashboard_impl::service(users.clone(), currency.clone())` |
| `.csproj` `ProjectReference` | `Cargo.toml` `path` dependencies; using another feature's Impl is a compile error |
| `Program.cs` | `host/src/main.rs`: build services, merge feature routers, serve |

Also proposed:

- **Naming:** no `I` prefix on traits. Data types drop the `Dto` suffix.
- **Errors:** errors are values (`Result`), with a hand-written error enum (no `thiserror`).
- **Shared state:** `std::sync::RwLock<HashMap<..>>` for the user store.
- **JSON:** `#[serde(rename_all = "camelCase")]` to keep JSON identical to .NET.
- **Third-party crates:** `axum` + `tokio`, `serde` + `serde_json`, `uuid`, probably `async-trait`.

### Open questions asked, with the initial recommendation

| # | Question | Options offered | Recommended |
|---|---|---|---|
| 1 | Swagger? | Skip / `utoipa` + `utoipa-swagger-ui` | Skip (fewer crates) |
| 2 | Money type? | `rust_decimal` (exact, like `decimal`) / `f64` | `rust_decimal` |
| 3 | Async service traits? | `async-trait` / make in-memory services sync / generics instead of trait objects | `async-trait` |
| 4 | Tests? | None (like .NET) / one Dashboard test with fakes | One Dashboard test |

---

## 2. Decisions

Answers received, and the follow-ups they triggered:

| Topic | Decision | Notes |
|---|---|---|
| Swagger | **Add it**: `utoipa` + `utoipa-axum` + `utoipa-swagger-ui` | Each feature returns an `OpenApiRouter`, and the host merges them into one document |
| Money | **`f64`** for simplicity | `u64` rejected: can't hold rates like `0.92`. Documented as not suitable for real money. |
| Async | **Async traits** via `async-trait` | Explained: sync services were only a crate-avoidance option. Generics were explained, then explicitly rejected ("don't use generics"). |
| Tests | **Cover everything applicable** | Unit tests for services and routers, fakes for cross-feature dependencies, end-to-end tests in `host` |
| Idiom check | Asked to double-check the approach is idiomatic | Confirmed against axum's official dependency-injection example, which recommends trait objects over generics |
| Crates per feature | **Keep two crates, keep the `-contract` name** | Pros/cons of one vs two crates written up in the README |
| `utoipa` in contracts | **Leave as is, document it** | Forced by the orphan rule; the optional `openapi` cargo feature alternative is documented |
| User list order | Agreed | `HashMap` gave random order; changed to `BTreeMap` + UUID v7 |

### Rejected alternatives

| Alternative | Why rejected |
|---|---|
| DI crates (e.g. `shaku`) | Niche, not idiomatic. Hand-wiring is the norm and is checked at compile time. |
| Generics (`Dashboard<U: UserService>`) | Type parameters leak into handlers, state and the host. Rejected by the user. |
| Native `async fn` in traits | Not dyn-compatible (verified on Rust 1.97) |
| `rust_decimal` | Exact, but an extra crate; `f64` chosen for simplicity |
| One crate per feature | Weaker boundary: consumers could call the impl's factory and inherit its dependencies |
| `thiserror` / `anyhow` | One error enum doesn't justify a crate |
| `mockall` | Hand-written fakes are short and clearer |

---

## 3. Implementation

### Directory structure

```
rust/
├── Cargo.toml                        ← workspace, [workspace.dependencies], [workspace.lints]
├── Cargo.lock                        ← committed (the workspace builds a binary)
├── README.md
├── docs/
│   ├── ISSUES.md                     ← issues found during implementation
│   └── plans/Rust Modular Architecture Demo.md
├── host/
│   ├── src/lib.rs                    ← composition root: Services + app()
│   ├── src/main.rs                   ← binds the listener, serves app()
│   └── tests/api.rs                  ← end-to-end tests
└── features/
    ├── user/{README.md, user-contract/, user-impl/}
    ├── currency/{README.md, currency-contract/, currency-impl/}
    └── dashboard/{README.md, dashboard-contract/, dashboard-impl/}
```

Impl crate layout (same in all three):

```
xxx-impl/src/
├── lib.rs       ← the only public items: service() and router()
├── service.rs   ← pub(crate) struct implementing the contract trait + unit tests
└── routes.rs    ← axum handlers with #[utoipa::path] + router tests
```

### Crate graph

```
host
  ├── user-contract, currency-contract, dashboard-contract
  ├── user-impl       → user-contract
  ├── currency-impl   → currency-contract
  └── dashboard-impl  → dashboard-contract + user-contract + currency-contract
```

### Public API per crate

| Crate | Public items |
|---|---|
| `user-contract` | `trait UserService` (async: `get_user`, `list_users`, `create_user`), `struct User`, `struct CreateUserRequest` |
| `currency-contract` | `trait CurrencyService` (sync: `convert`), `struct ConversionResult`, `enum CurrencyError` |
| `dashboard-contract` | `trait DashboardService` (async: `get_dashboard`), `struct Dashboard` |
| `user-impl` | `service() -> Arc<dyn UserService>`, `router(Arc<dyn UserService>) -> OpenApiRouter` |
| `currency-impl` | `service() -> Arc<dyn CurrencyService>`, `router(Arc<dyn CurrencyService>) -> OpenApiRouter` |
| `dashboard-impl` | `service(Arc<dyn UserService>, Arc<dyn CurrencyService>) -> Arc<dyn DashboardService>`, `router(Arc<dyn DashboardService>) -> OpenApiRouter` |
| `host` (lib) | `struct Services` (all services as `Arc<dyn Trait>`), `app(Services) -> axum::Router` |

Private implementations: `InMemoryUserService`, `FixedRateCurrencyService`, `SummaryDashboardService`.

### Behaviour differences from .NET (intentional)

| Case | .NET | Rust |
|---|---|---|
| Unsupported currency pair | Exception → 500 | `Err(CurrencyError)` → 400 with `No rate for X->Y` |
| Dashboard when conversion fails | Exception → 500 | Renders, with `Sample conversion unavailable: …` |
| `GET /users` order | Dictionary order | Creation order (UUID v7 keys in a `BTreeMap`) |
| User store thread-safety | Plain `Dictionary` | `RwLock` (the compiler requires it) |
| JSON number for `result` | `92.00` (decimal keeps scale) | `92.0` |

### Third-party crates (final)

`axum`, `tokio`, `serde`, `serde_json`, `uuid` (`v4`, `v7`, `serde`), `async-trait`, `utoipa`, `utoipa-axum`, `utoipa-swagger-ui` (`axum`, `vendored`). Test only: `tower` (`util`).

### Tests (30)

| Crate | Tests |
|---|---|
| `user-impl` | 6 service (empty, create, fetch/list, unique ids, creation order, unknown id) + 6 router (empty list, 201 + `Location`, round trip, 404, 400 bad UUID, 422 bad body) |
| `currency-impl` | 6 service (known pair, all pairs, rounding, identity, case-insensitivity, unknown pair) + 4 router (JSON shape, 400 unsupported, 400 missing param, 400 bad number) |
| `dashboard-impl` | 3 service with fakes (user count, summary formatting, graceful degradation) + 1 router (camelCase JSON) |
| `host/tests/api.rs` | 4 end-to-end (dashboard sees created users, every feature mounted, OpenAPI paths + schemas, Swagger UI served) |

### Repo-level changes

- Root `README.md`: Rust column in the comparison table, `rust/` in the layout, link to `rust/README.md`
- `.devcontainer/devcontainer.json`: `ghcr.io/devcontainers/features/rust:1`
- `.gitignore`: `**/target`

---

## 4. Open Questions

- **Test placement.** Tests currently follow the Rust Book convention: a `#[cfg(test)] mod tests` block in the same file, with private access, and `tests/` only for the host's end-to-end tests. Alternatives discussed:
  - Move each block to a `src/<module>/tests.rs` file (still private access).
  - Move the feature tests to each impl crate's `tests/` folder, testing only through `service()`/`router()` and the contract (black-box, like a separate .NET test project).

  Not decided yet.

---

## Verification

```bash
cd rust
cargo test                                  # 30 passed
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run -p host
# GET  /users                                       → []
# POST /users {"name":"Alice","email":"a@x.com"}    → 201 + Location
# GET  /users/{id}                                  → Alice
# GET  /currency/convert?amount=100&from=USD&to=EUR → {"amount":100.0,"from":"USD","to":"EUR","result":92.0,"rate":0.92}
# GET  /currency/convert?amount=1&from=USD&to=JPY   → 400 "No rate for USD->JPY"
# GET  /dashboard                                   → {"totalUsers":1,"sampleConversion":"100 USD = 92.00 EUR (rate 0.92)"}
# GET  /swagger/                                    → Swagger UI
```

Boundary checks (each must fail to compile):

```rust
// in dashboard-impl: error[E0433]: cannot find module or crate `user_impl` in this scope
let _ = user_impl::service();
// in host:           error[E0603]: module `service` is private
let _ = user_impl::service::InMemoryUserService::default();
```
