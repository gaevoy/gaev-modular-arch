//! User feature contract.
//!
//! Defines *what* the User feature is — the [`UserService`] trait and its data types.
//! Contains no logic and depends on no other workspace crate.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
}

/// Manages users. Consumers hold it as `Arc<dyn UserService>`.
#[async_trait]
pub trait UserService: Send + Sync {
    async fn get_user(&self, id: Uuid) -> Option<User>;
    async fn list_users(&self) -> Vec<User>;
    async fn create_user(&self, request: CreateUserRequest) -> User;
}
