use crate::types::{Amount, ClientId};

/// Represents a transaction ID.
/// hint: transaction IDs are valid u32 values
///
/// ```rust
/// use challenge_transaction_engine::types::TxId;
///
/// let tx_id = TxId::from(5);
/// ```
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Display, From, Serialize, Deserialize)]
#[display("TxId({_0})")]
#[serde(transparent)]
pub struct TxId(u32);

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum TransactionType {
    #[display("Deposit for {amount}")]
    Deposit { amount: Amount },
    #[display("Withdrawal for {amount}")]
    Withdrawal { amount: Amount },
}

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
#[display("Transaction(client: {client}, tx: {tx}, type: {transaction})")]
pub struct Transaction {
    pub tx: TxId,
    pub client: ClientId,
    #[serde(flatten)]
    pub transaction: TransactionType,
}

/// Represents a dispute-related transaction.
#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum DisputeType {
    #[display("DisputeInit")]
    Dispute,
    #[display("DisputeResolve")]
    Resolve,
    #[display("DisputeChargeback")]
    Chargeback,
}

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
#[display("Dispute(type: {dispute}, client: {client}, tx: {tx})")]
pub struct Dispute {
    pub tx: TxId,
    pub client: ClientId,
    #[serde(flatten)]
    pub dispute: DisputeType,
}

/// Represents a transaction: deposit, withdraw, or dispute-related.
#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TransactionUpdate {
    Transaction(Transaction),
    Dispute(Dispute),
}

impl TransactionUpdate {
    /// Create a `TransactionUpdate` from a csv deserialized record.
    ///
    /// Used as a workaround for the issue of `csv` + `serde` not supporting enums properly
    /// See [issue](https://github.com/BurntSushi/rust-csv/issues/211)
    pub fn from_csv_record(
        record: serde_json::Map<String, serde_json::Value>,
    ) -> Result<Self, serde_json::Error> {
        let json_value = serde_json::Value::Object(record.into());
        Ok(serde_json::from_value(json_value)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn test_tx_id_deserialization() {
        let tx_id = TxId::from(13);

        let s = serde_json::to_string(&tx_id).unwrap();
        assert_eq!(s, "13");

        let tx_id: TxId = serde_json::from_str(&s).unwrap();
        assert_eq!(tx_id, TxId::from(13));
    }

    #[test]
    fn test_transaction_deserialization() {
        let txs: Vec<TransactionUpdate> = serde_json::from_str(
            r#"[
                {"type": "deposit", "client": 1, "tx": 2, "amount": 100.23},
                {"type": "withdrawal", "client": 3, "tx": 5, "amount": 100.23},
                {"type": "dispute", "client": 7, "tx": 11},
                {"type": "resolve", "client": 13, "tx": 17},
                {"type": "chargeback", "client": 19, "tx": 23}
            ]"#,
        )
        .unwrap();

        assert_eq!(
            txs,
            vec![
                TransactionUpdate::Transaction(Transaction {
                    tx: TxId::from(2),
                    client: ClientId::from(1),
                    transaction: TransactionType::Deposit {
                        amount: Amount::from(dec!(100.23))
                    }
                }),
                TransactionUpdate::Transaction(Transaction {
                    tx: TxId::from(5),
                    client: ClientId::from(3),
                    transaction: TransactionType::Withdrawal {
                        amount: Amount::from(dec!(100.23))
                    }
                }),
                TransactionUpdate::Dispute(Dispute {
                    tx: TxId::from(11),
                    client: ClientId::from(7),
                    dispute: DisputeType::Dispute
                }),
                TransactionUpdate::Dispute(Dispute {
                    tx: TxId::from(17),
                    client: ClientId::from(13),
                    dispute: DisputeType::Resolve
                }),
                TransactionUpdate::Dispute(Dispute {
                    tx: TxId::from(23),
                    client: ClientId::from(19),
                    dispute: DisputeType::Chargeback
                }),
            ]
        );
    }

    #[test]
    fn test_transaction_deserialization_csv() {
        let mut rdr = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .flexible(true)
            .from_reader(
                r#"type, client, tx, amount
deposit, 1, 2, 100.23
withdrawal, 3, 5, 15.5
dispute, 7, 11,
resolve, 13, 17,
chargeback, 19, 23,
"#
                .as_bytes(),
            );

        let records = rdr.deserialize();

        let txs: Vec<TransactionUpdate> = records
            .map(|r| TransactionUpdate::from_csv_record(r.unwrap()).unwrap())
            .collect();

        assert_eq!(
            txs,
            vec![
                TransactionUpdate::Transaction(Transaction {
                    tx: TxId::from(2),
                    client: ClientId::from(1),
                    transaction: TransactionType::Deposit {
                        amount: Amount::from(dec!(100.23))
                    }
                }),
                TransactionUpdate::Transaction(Transaction {
                    tx: TxId::from(5),
                    client: ClientId::from(3),
                    transaction: TransactionType::Withdrawal {
                        amount: Amount::from(dec!(15.5))
                    }
                }),
                TransactionUpdate::Dispute(Dispute {
                    tx: TxId::from(11),
                    client: ClientId::from(7),
                    dispute: DisputeType::Dispute
                }),
                TransactionUpdate::Dispute(Dispute {
                    tx: TxId::from(17),
                    client: ClientId::from(13),
                    dispute: DisputeType::Resolve
                }),
                TransactionUpdate::Dispute(Dispute {
                    tx: TxId::from(23),
                    client: ClientId::from(19),
                    dispute: DisputeType::Chargeback
                }),
            ]
        );
    }
}
