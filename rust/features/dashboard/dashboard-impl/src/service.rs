use std::sync::Arc;

use async_trait::async_trait;
use currency_contract::CurrencyService;
use dashboard_contract::{Dashboard, DashboardService};
use user_contract::UserService;

/// Combines the User and Currency features — through their contracts only.
pub(crate) struct SummaryDashboardService {
    users: Arc<dyn UserService>,
    currency: Arc<dyn CurrencyService>,
}

impl SummaryDashboardService {
    pub(crate) fn new(users: Arc<dyn UserService>, currency: Arc<dyn CurrencyService>) -> Self {
        Self { users, currency }
    }
}

#[async_trait]
impl DashboardService for SummaryDashboardService {
    async fn get_dashboard(&self) -> Dashboard {
        let users = self.users.list_users().await;
        let sample_conversion = match self.currency.convert(100.0, "USD", "EUR") {
            Ok(c) => format!("100 USD = {:.2} EUR (rate {})", c.result, c.rate),
            // A dashboard degrades gracefully instead of failing the whole page.
            Err(e) => format!("Sample conversion unavailable: {e}"),
        };
        Dashboard {
            total_users: users.len(),
            sample_conversion,
        }
    }
}

#[cfg(test)]
pub(crate) mod fakes {
    //! Test doubles. Because the service depends on traits, not on `user-impl` / `currency-impl`,
    //! tests can swap in fakes — the payoff of the Dependency Inversion Principle.

    use async_trait::async_trait;
    use currency_contract::{ConversionResult, CurrencyError, CurrencyService};
    use user_contract::{CreateUserRequest, User, UserService};
    use uuid::Uuid;

    pub(crate) struct FakeUsers(pub(crate) usize);

    #[async_trait]
    impl UserService for FakeUsers {
        async fn get_user(&self, _id: Uuid) -> Option<User> {
            unimplemented!("not used by the dashboard")
        }

        async fn list_users(&self) -> Vec<User> {
            (0..self.0)
                .map(|i| User {
                    id: Uuid::new_v4(),
                    name: format!("User {i}"),
                    email: format!("user{i}@example.com"),
                })
                .collect()
        }

        async fn create_user(&self, _request: CreateUserRequest) -> User {
            unimplemented!("not used by the dashboard")
        }
    }

    /// Converts at a fixed rate — enough to check the dashboard's formatting.
    pub(crate) struct FakeCurrency(pub(crate) f64);

    impl CurrencyService for FakeCurrency {
        fn convert(
            &self,
            amount: f64,
            from: &str,
            to: &str,
        ) -> Result<ConversionResult, CurrencyError> {
            Ok(ConversionResult {
                amount,
                from: from.into(),
                to: to.into(),
                result: amount * self.0,
                rate: self.0,
            })
        }
    }

    pub(crate) struct FailingCurrency;

    impl CurrencyService for FailingCurrency {
        fn convert(
            &self,
            _amount: f64,
            from: &str,
            to: &str,
        ) -> Result<ConversionResult, CurrencyError> {
            Err(CurrencyError::UnsupportedPair {
                from: from.into(),
                to: to.into(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fakes::*;
    use super::*;

    fn dashboard(users: usize, currency: Arc<dyn CurrencyService>) -> SummaryDashboardService {
        SummaryDashboardService::new(Arc::new(FakeUsers(users)), currency)
    }

    #[tokio::test]
    async fn counts_users() {
        assert_eq!(
            dashboard(0, Arc::new(FakeCurrency(2.0)))
                .get_dashboard()
                .await
                .total_users,
            0
        );
        assert_eq!(
            dashboard(3, Arc::new(FakeCurrency(2.0)))
                .get_dashboard()
                .await
                .total_users,
            3
        );
    }

    #[tokio::test]
    async fn formats_sample_conversion_of_100_usd_to_eur() {
        let d = dashboard(1, Arc::new(FakeCurrency(0.5)))
            .get_dashboard()
            .await;
        assert_eq!(d.sample_conversion, "100 USD = 50.00 EUR (rate 0.5)");
    }

    #[tokio::test]
    async fn degrades_gracefully_when_conversion_fails() {
        let d = dashboard(2, Arc::new(FailingCurrency))
            .get_dashboard()
            .await;
        assert_eq!(d.total_users, 2);
        assert_eq!(
            d.sample_conversion,
            "Sample conversion unavailable: No rate for USD->EUR"
        );
    }
}
