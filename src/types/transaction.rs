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

/// Represents a dispute-related transaction.
#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Dispute {
    #[display("DisputeInit(client: {client}, tx: {tx})")]
    Dispute { client: ClientId, tx: TxId },
    #[display("DisputeResolve(client: {client}, tx: {tx})")]
    Resolve { client: ClientId, tx: TxId },
    #[display("DisputeChargeback(client: {client}, tx: {tx})")]
    Chargeback { client: ClientId, tx: TxId },
}

/// Represents a transaction: deposit, withdraw, or dispute-related.
#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Transaction {
    #[display("Deposit(client: {client}, tx: {tx}, amount: {amount})")]
    Deposit {
        client: ClientId,
        tx: TxId,
        amount: Amount,
    },
    #[display("Withdraw(client: {client}, tx: {tx}, amount: {amount})")]
    Withdrawal {
        client: ClientId,
        tx: TxId,
        amount: Amount,
    },
    #[serde(untagged)]
    Dispute(Dispute),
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
        let txs: Vec<Transaction> = serde_json::from_str(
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
                Transaction::Deposit {
                    client: ClientId::from(1),
                    tx: TxId::from(2),
                    amount: Amount::from(dec!(100.23))
                },
                Transaction::Withdrawal {
                    client: ClientId::from(3),
                    tx: TxId::from(5),
                    amount: Amount::from(dec!(100.23))
                },
                Transaction::Dispute(Dispute::Dispute {
                    client: ClientId::from(7),
                    tx: TxId::from(11)
                }),
                Transaction::Dispute(Dispute::Resolve {
                    client: ClientId::from(13),
                    tx: TxId::from(17)
                }),
                Transaction::Dispute(Dispute::Chargeback {
                    client: ClientId::from(19),
                    tx: TxId::from(23)
                })
            ]
        );
    }
}
