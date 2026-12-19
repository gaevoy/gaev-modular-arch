//! Currency feature contract.
//!
//! Defines *what* the Currency feature is — the [`CurrencyService`] trait, its result type and its error type.
//! Contains no logic and depends on no other workspace crate.

use std::error::Error;
use std::fmt;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConversionResult {
    pub amount: f64,
    pub from: String,
    pub to: String,
    pub result: f64,
    pub rate: f64,
}

/// Why a conversion failed. Returned as a value instead of thrown as an exception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurrencyError {
    /// There is no exchange rate for the requested currency pair.
    UnsupportedPair { from: String, to: String },
}

impl fmt::Display for CurrencyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPair { from, to } => write!(f, "No rate for {from}->{to}"),
        }
    }
}

impl Error for CurrencyError {}

/// Converts amounts between currencies. Consumers hold it as `Arc<dyn CurrencyService>`.
///
/// Synchronous on purpose: it mirrors the .NET `ICurrencyService.Convert`, which is not async either.
pub trait CurrencyService: Send + Sync {
    fn convert(&self, amount: f64, from: &str, to: &str)
    -> Result<ConversionResult, CurrencyError>;
}
