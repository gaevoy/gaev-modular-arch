use currency_contract::{ConversionResult, CurrencyError, CurrencyService};

/// Converts using a hard-coded rate table (no external calls).
pub(crate) struct FixedRateCurrencyService;

fn rate(from: &str, to: &str) -> Option<f64> {
    match (from, to) {
        ("USD", "EUR") => Some(0.92),
        ("EUR", "USD") => Some(1.09),
        ("USD", "GBP") => Some(0.79),
        ("GBP", "USD") => Some(1.27),
        ("EUR", "GBP") => Some(0.86),
        ("GBP", "EUR") => Some(1.16),
        _ => None,
    }
}

fn round_to_cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

impl CurrencyService for FixedRateCurrencyService {
    fn convert(
        &self,
        amount: f64,
        from: &str,
        to: &str,
    ) -> Result<ConversionResult, CurrencyError> {
        let result = |result, rate| ConversionResult {
            amount,
            from: from.to_owned(),
            to: to.to_owned(),
            result,
            rate,
        };

        if from.eq_ignore_ascii_case(to) {
            return Ok(result(amount, 1.0));
        }

        let rate = rate(&from.to_ascii_uppercase(), &to.to_ascii_uppercase()).ok_or_else(|| {
            CurrencyError::UnsupportedPair {
                from: from.to_owned(),
                to: to.to_owned(),
            }
        })?;

        Ok(result(round_to_cents(amount * rate), rate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SVC: FixedRateCurrencyService = FixedRateCurrencyService;

    #[test]
    fn converts_known_pair() {
        let r = SVC.convert(100.0, "USD", "EUR").unwrap();
        assert_eq!(
            r,
            ConversionResult {
                amount: 100.0,
                from: "USD".into(),
                to: "EUR".into(),
                result: 92.0,
                rate: 0.92,
            }
        );
    }

    #[test]
    fn every_listed_pair_is_supported() {
        for (from, to, rate) in [
            ("USD", "EUR", 0.92),
            ("EUR", "USD", 1.09),
            ("USD", "GBP", 0.79),
            ("GBP", "USD", 1.27),
            ("EUR", "GBP", 0.86),
            ("GBP", "EUR", 1.16),
        ] {
            assert_eq!(
                SVC.convert(1.0, from, to).unwrap().rate,
                rate,
                "{from}->{to}"
            );
        }
    }

    #[test]
    fn rounds_result_to_two_decimals() {
        let r = SVC.convert(12.345, "USD", "GBP").unwrap();
        assert_eq!(r.result, 9.75); // 12.345 * 0.79 = 9.75255
    }

    #[test]
    fn same_currency_is_identity_with_rate_one() {
        let r = SVC.convert(42.5, "usd", "USD").unwrap();
        assert_eq!(r.result, 42.5);
        assert_eq!(r.rate, 1.0);
    }

    #[test]
    fn currency_codes_are_case_insensitive_and_echoed_as_given() {
        let r = SVC.convert(100.0, "usd", "eur").unwrap();
        assert_eq!(r.result, 92.0);
        assert_eq!((r.from.as_str(), r.to.as_str()), ("usd", "eur"));
    }

    #[test]
    fn unknown_pair_is_an_error() {
        let err = SVC.convert(1.0, "USD", "JPY").unwrap_err();
        assert_eq!(
            err,
            CurrencyError::UnsupportedPair {
                from: "USD".into(),
                to: "JPY".into(),
            }
        );
        assert_eq!(err.to_string(), "No rate for USD->JPY");
    }
}
