use std::collections::HashMap;
use std::sync::RwLock;

use async_trait::async_trait;
use user_contract::{CreateUserRequest, User, UserService};
use uuid::Uuid;

/// In-memory store. `RwLock` because the service is shared across request-handling threads.
#[derive(Default)]
pub(crate) struct InMemoryUserService {
    store: RwLock<HashMap<Uuid, User>>,
}

#[async_trait]
impl UserService for InMemoryUserService {
    async fn get_user(&self, id: Uuid) -> Option<User> {
        self.store
            .read()
            .expect("user store lock poisoned")
            .get(&id)
            .cloned()
    }

    async fn list_users(&self) -> Vec<User> {
        self.store
            .read()
            .expect("user store lock poisoned")
            .values()
            .cloned()
            .collect()
    }

    async fn create_user(&self, request: CreateUserRequest) -> User {
        let user = User {
            id: Uuid::new_v4(),
            name: request.name,
            email: request.email,
        };
        self.store
            .write()
            .expect("user store lock poisoned")
            .insert(user.id, user.clone());
        user
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alice() -> CreateUserRequest {
        CreateUserRequest {
            name: "Alice".into(),
            email: "alice@example.com".into(),
        }
    }

    #[tokio::test]
    async fn starts_empty() {
        let svc = InMemoryUserService::default();
        assert!(svc.list_users().await.is_empty());
    }

    #[tokio::test]
    async fn create_user_assigns_id_and_keeps_fields() {
        let svc = InMemoryUserService::default();
        let user = svc.create_user(alice()).await;
        assert!(!user.id.is_nil());
        assert_eq!(user.name, "Alice");
        assert_eq!(user.email, "alice@example.com");
    }

    #[tokio::test]
    async fn created_user_can_be_fetched_and_listed() {
        let svc = InMemoryUserService::default();
        let user = svc.create_user(alice()).await;
        assert_eq!(svc.get_user(user.id).await, Some(user.clone()));
        assert_eq!(svc.list_users().await, vec![user]);
    }

    #[tokio::test]
    async fn each_user_gets_a_unique_id() {
        let svc = InMemoryUserService::default();
        let a = svc.create_user(alice()).await;
        let b = svc.create_user(alice()).await;
        assert_ne!(a.id, b.id);
        assert_eq!(svc.list_users().await.len(), 2);
    }

    #[tokio::test]
    async fn get_unknown_user_returns_none() {
        let svc = InMemoryUserService::default();
        assert_eq!(svc.get_user(Uuid::new_v4()).await, None);
    }
}
