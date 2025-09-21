use rust_decimal::Decimal;

/// Represents an amount of money.
/// ```rust
/// use challenge_transaction_engine::types::Amount;
/// use rust_decimal::dec;
///
/// let amount = Amount::from(dec!(100.23));
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialOrd,
    Ord,
    PartialEq,
    Eq,
    Display,
    From,
    Serialize,
    Deserialize,
    Default,
    Add,
    AddAssign,
    Sub,
    SubAssign,
)]
#[serde(try_from = "AmountInput")]
pub struct Amount(Decimal);

/// An intermediate type for deserialization of the Amount type that ensures only non-negative values.
#[derive(Deserialize)]
struct AmountInput(Decimal);

impl TryFrom<AmountInput> for Amount {
    type Error = rust_decimal::Error;

    fn try_from(value: AmountInput) -> Result<Self, Self::Error> {
        if value.0 < Decimal::ZERO {
            return Err(rust_decimal::Error::LessThanMinimumPossibleValue);
        }

        Ok(Self(value.0))
    }
}

#[cfg(test)]
mod tests {

    use rust_decimal::dec;

    use super::*;

    #[test]
    fn test_amount_deserialization() {
        let amount = dec!(100.23);

        let s = serde_json::to_string(&amount).unwrap();
        assert_eq!(s, "100.23");

        let amount: Amount = serde_json::from_str(&s).unwrap();
        assert_eq!(amount, Amount(dec!(100.23)));

        let amount = dec!(0);

        let s = serde_json::to_string(&amount).unwrap();
        assert_eq!(s, "0.0");

        let amount: Amount = serde_json::from_str(&s).unwrap();
        assert_eq!(amount, Amount(dec!(0)));
    }

    #[test]
    fn test_amount_deserialization_invalid() {
        let amount: Result<Amount, _> = serde_json::from_str("-10");
        assert_eq!(
            amount.unwrap_err().to_string(),
            "Number less than minimum value that can be represented."
        );
    }
}
