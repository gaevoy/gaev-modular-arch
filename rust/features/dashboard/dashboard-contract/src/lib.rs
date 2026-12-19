//! Dashboard feature contract.
//!
//! Defines *what* the Dashboard feature is — the [`DashboardService`] trait and its data type.
//! Contains no logic and depends on no other workspace crate.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub total_users: usize,
    pub sample_conversion: String,
}

/// Builds the cross-feature summary. Consumers hold it as `Arc<dyn DashboardService>`.
#[async_trait]
pub trait DashboardService: Send + Sync {
    async fn get_dashboard(&self) -> Dashboard;
}
