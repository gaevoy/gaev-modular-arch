# Issues Spotted During Implementation

---

## 1. Native `async fn` in a trait is not dyn-compatible

**Symptom:** A contract trait with a native `async fn` can't be used as `Arc<dyn UserService>`:
```
error[E0038]: the trait `S` is not dyn compatible
  |
  | trait S: Send + Sync { async fn f(&self) -> u32; }
  |                                 ^ ...because method `f` is `async`
```
Checked on Rust 1.97 (edition 2024).

**Root cause:** An `async fn` in a trait returns an anonymous `impl Future` whose type differs per implementation. A vtable can't hold it.

**Fix applied:** The [`async-trait`](https://crates.io/crates/async-trait) crate. `#[async_trait]` on the trait and on every impl, including test fakes, rewrites the methods to return `Pin<Box<dyn Future + Send>>`. `CurrencyService` has no async methods, so it doesn't need the attribute.

**Alternatives considered:** Generics (`struct Dashboard<U: UserService>`) work with native `async fn`, but were rejected: they spread type parameters to handlers and the host, and the user asked not to use them. Sync in-memory services were also rejected, because they drift from the .NET `Task<T>` signatures.

---

## 2. Orphan rule forces `ToSchema` into contract crates

**Symptom:** `impl utoipa::ToSchema for User` in `user-impl` doesn't compile. Both the trait (`utoipa`) and the type (`user-contract`) are foreign to `user-impl`.

**Root cause:** Rust's orphan rule: an `impl Trait for Type` must live in the crate that owns either the trait or the type. Swashbuckle in .NET uses runtime reflection, so .NET contracts need no annotations. Rust has no reflection, so the schema must be derived on the type itself.

**Fix applied:** Contract types `#[derive(ToSchema)]`, so contract crates depend on `utoipa` (alongside `serde`). This is documented in the README.

**Alternative (not applied):** An optional `openapi` cargo feature per contract crate with `#[cfg_attr(feature = "openapi", derive(ToSchema))]`, enabled by the host. It adds config noise, and Cargo feature unification compiles the derive in anyway whenever the host is built.

---

## 3. Cargo features can't replace the contract/impl crate split

**Symptom:** Idea considered: one `user` crate with an `impl` feature. `dashboard` depends on it with `default-features = false`; `host` enables `impl`.

**Root cause:** Cargo **unifies** features across everything built together. When `host` enables `impl`, `dashboard` is compiled against the same `user` with `impl` on. The boundary silently disappears in the real build, and only shows up when building `dashboard` alone.

**Decision:** Two crates per feature. The full pros and cons are in the [README](../README.md#one-crate-vs-two-crates-per-feature).

---

## 4. `GET /users` returned users in random order

**Symptom:** With `RwLock<HashMap<Uuid, User>>`, the list order changed between runs. The .NET `Dictionary` effectively keeps insertion order.

**Root cause:** `HashMap` iteration order is unspecified and randomized per process. A `BTreeMap` alone doesn't help, because v4 UUIDs are random.

**Fix applied:** `BTreeMap<Uuid, User>` with ids from `Uuid::now_v7()`. v7 UUIDs are time-ordered and monotonic within a process, so key order equals creation order. Covered by `lists_users_in_creation_order` (500 users). This needed the `v7` feature of `uuid`.

---

## 5. `utoipa-swagger-ui` downloads Swagger UI at build time by default

**Symptom:** By default, the crate's build script downloads the Swagger UI release zip from GitHub. Builds behind a proxy, offline, or in a locked-down CI can fail.

**Fix applied:** The `vendored` feature (`utoipa-swagger-ui = { version = "9", features = ["axum", "vendored"] }`). The assets come from the `utoipa-swagger-ui-vendored` crate on crates.io, so there's no network access beyond the registry.

---

## 6. Dashboard can't return the currency error type

**Symptom:** In .NET, a failed conversion inside `GetDashboard()` throws and surfaces as a 500. In Rust, `convert` returns `Result<_, CurrencyError>`. Propagating it would mean `DashboardService::get_dashboard` returning an error type that mentions `CurrencyError`.

**Root cause:** That would make `dashboard-contract` depend on `currency-contract`, which breaks the rule that contracts have no workspace dependencies.

**Fix applied:** The dashboard degrades gracefully. `sample_conversion` becomes `"Sample conversion unavailable: <reason>"`, and `get_dashboard()` stays infallible. Covered by `degrades_gracefully_when_conversion_fails`, using a `FailingCurrency` fake.

---

## 7. `f64` formatting differs from .NET `decimal`

**Symptom:** .NET's `decimal` keeps its scale: `100m * 0.92m` → `92.00`, so the dashboard reads `100 USD = 92.00 EUR`. With `f64`, `{}` prints `92`.

**Fix applied:** The summary formats with `{:.2}`, giving `100 USD = 92.00 EUR (rate 0.92)`, the same text as .NET. The JSON `result` field is `92.0` in Rust vs `92.00` in .NET. Both are the same JSON number.

**Caveat:** `f64` was chosen for simplicity and is not suitable for real money. See the [README](../README.md#money-is-f64).

---

## 8. axum rejection status codes

**Observation:** axum's extractors choose status codes per failure kind, and the router tests pin them:

| Request | Status |
|---|---|
| `GET /users/not-a-uuid` (path doesn't parse) | `400 Bad Request` |
| `POST /users` with valid JSON missing `email` | `422 Unprocessable Entity` |
| `GET /currency/convert` missing a query param or with `amount=abc` | `400 Bad Request` |

These come from axum's `Path`, `Json` and `Query` extractors, not from feature code.

---

## 9. Root `.gitignore` pattern `**/bin` would hide Rust binaries

**Symptom:** The repo-wide `.gitignore` ignores `**/bin` (for .NET build output). Cargo's convention for extra binaries is `src/bin/*.rs`; such files would be silently ignored and never committed.

**Current state:** No `src/bin/` is used. The host binary is `host/src/main.rs`. Cargo's output folder was added as `**/target`.

**Watch out:** If a crate ever needs `src/bin/`, add a negation such as `!rust/**/src/bin/` to `.gitignore`.

---

## 10. The host is both a library and a binary

**Reason:** Integration tests in `host/tests/` can only use a crate's **library** API; a binary-only crate can't be imported. So the composition root lives in `host/src/lib.rs` (`Services`, `app()`), and `main.rs` only binds the listener. The end-to-end tests drive `app()` in-process with `tower::ServiceExt::oneshot`, without opening a port.
