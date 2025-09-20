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
#[serde(transparent)]
pub struct Amount(rust_decimal::Decimal);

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
    }
}
