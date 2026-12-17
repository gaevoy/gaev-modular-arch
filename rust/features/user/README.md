# User Feature

Manages users: creating new users and looking them up by id or listing all.

**Owner:** John Doe

## Crates

| Crate | Public API |
|---|---|
| `user-contract` | `trait UserService`, `struct User`, `struct CreateUserRequest` |
| `user-impl` | `service() -> Arc<dyn UserService>`, `router(Arc<dyn UserService>) -> OpenApiRouter` |

The implementation (`InMemoryUserService`) is private to `user-impl`. It keeps users in memory, keyed by time-ordered UUID v7, so listing returns them in creation order.

## Endpoints

| Method | Path | Description |
|---|---|---|
| GET | `/users` | List all users |
| GET | `/users/{id}` | Get a user by UUID (`404` if unknown, `400` if not a UUID) |
| POST | `/users` | Create a user `{"name":"…","email":"…"}` → `201` + `Location` header |

## Dependencies

None: this feature has no cross-feature contract dependencies.
