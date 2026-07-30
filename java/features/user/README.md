# User Feature

Manages users — creating new users and looking them up by ID or listing all.

**Owner:** John Doe

## Key Interfaces

| Interface | Exported from |
|---|---|
| `UserService` | `user-contract` |

## Endpoints

| Method | Path | Description |
|---|---|---|
| GET | `/users` | List all users |
| GET | `/users/{id}` | Get a user by UUID |
| POST | `/users` | Create a user `{"name":"…","email":"…"}` |

## Dependencies

None — this feature has no cross-feature contract dependencies.
