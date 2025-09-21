use bon::Builder;

use super::store::traits::TransactionEngineStore;
use crate::engine::dispute::{Dispute, DisputeState};
use crate::engine::error::EngineError;
use crate::engine::store::in_memory::InMemoryTransactionEngine;
use crate::types::{Client, DisputeType, TransactionType, TransactionUpdate};

/// Transaction engine to process transactions.
#[derive(Builder)]
pub struct TransactionEngine<S> {
    /// Whether to fail on error encountered during processing.
    /// If false, errors are logged and processing continues.
    #[builder(default)]
    fail_on_error: bool,
    /// Transaction store instance.
    store: S,
}

impl TransactionEngine<InMemoryTransactionEngine> {
    /// Create a new transaction engine with in-memory store.
    pub fn new() -> Self {
        let store = InMemoryTransactionEngine::new();

        TransactionEngine::builder()
            .fail_on_error(false)
            .store(store)
            .build()
    }
}

impl<S> TransactionEngine<S>
where
    S: TransactionEngineStore,
{
    /// Process a series of transactions.
    pub fn run(
        &mut self,
        transactions: impl IntoIterator<Item = TransactionUpdate>,
    ) -> Result<(), EngineError<S::Error>> {
        let store = &mut self.store;

        macro_rules! fail_or_continue {
            ($err: expr) => {
                let error = $err;

                if self.fail_on_error {
                    return Err(error);
                } else {
                    tracing::error!(?error, "{}", error);
                    continue;
                }
            };
        }

        for transaction in transactions {
            match transaction {
                TransactionUpdate::Transaction(transaction) => {
                    let client = store.get_or_create_client(transaction.client)?;

                    if client.locked {
                        fail_or_continue!(EngineError::ClientAccountLocked { client: client.id });
                    }

                    match transaction.transaction {
                        TransactionType::Deposit { amount } => {
                            client.available += amount;
                        }
                        TransactionType::Withdrawal { amount } => {
                            if client.available < amount {
                                // Ignore the transaction and do nto update the client's state
                                fail_or_continue!(EngineError::InsufficientFundsWithdrawal {
                                    client: client.id
                                });
                            }

                            client.available -= amount;
                        }
                    }

                    store.add_transaction(transaction)?;
                }
                TransactionUpdate::Dispute(dispute) => {
                    let tx = dispute.tx;

                    if store.get_or_create_client(dispute.client)?.locked {
                        fail_or_continue!(EngineError::ClientAccountLocked {
                            client: dispute.client
                        });
                    }

                    let transaction = store.get_transaction(tx)?;

                    let Some(transaction) = transaction else {
                        fail_or_continue!(EngineError::DisputeTransactionNotFound { tx });
                    };

                    if transaction.client != dispute.client {
                        fail_or_continue!(EngineError::DisputeTransactionClientMismatch {
                            tx,
                            requested_client: dispute.client,
                            actual_client: transaction.client,
                        });
                    }

                    let existing_dispute = store.get_dispute(tx)?;

                    let existing_dispute = match dispute.dispute {
                        // create new dispute if it's a new dispute
                        DisputeType::Dispute => {
                            if let Some(dispute) = existing_dispute {
                                fail_or_continue!(EngineError::DisputeAlreadyExists {
                                    tx,
                                    state: dispute.state
                                });
                            }

                            Dispute::default()
                        }
                        // check the dispute exists if it's update for a dispute
                        DisputeType::Resolve | DisputeType::Chargeback => {
                            let Some(dispute) = existing_dispute else {
                                fail_or_continue!(EngineError::DisputeNotFound { tx });
                            };

                            dispute.clone()
                        }
                    };

                    if matches!(
                        dispute.dispute,
                        DisputeType::Resolve | DisputeType::Chargeback
                    ) {
                        if existing_dispute.state != DisputeState::Active {
                            fail_or_continue!(EngineError::DisputeAlreadyFinalized {
                                tx,
                                state: existing_dispute.state
                            });
                        }
                    }

                    let transaction_type = transaction.transaction.clone();

                    let client = store.get_or_create_client(dispute.client)?;

                    match dispute.dispute {
                        DisputeType::Dispute => {
                            match transaction_type {
                                TransactionType::Deposit { amount } => {
                                    if client.available < amount {
                                        fail_or_continue!(EngineError::InsufficientFundsDispute {
                                            client: client.id,
                                            tx
                                        });
                                    }

                                    client.available -= amount;
                                    client.held += amount;
                                }
                                // NOTE: original challenge doesn't specify disputes for withdrawals,
                                // but we still handle it the best we can
                                TransactionType::Withdrawal { amount } => {
                                    client.held += amount;
                                }
                            }

                            store.update_or_create_dispute(tx, existing_dispute)?;
                        }
                        DisputeType::Resolve => {
                            match transaction_type {
                                TransactionType::Deposit { amount } => {
                                    client.available += amount;
                                    assert!(
                                        client.held >= amount,
                                        "Client held amount should be greater than or equal to the disputed amount"
                                    );
                                    client.held -= amount;
                                }
                                TransactionType::Withdrawal { amount } => {
                                    client.held -= amount;
                                }
                            }

                            store.update_or_create_dispute(tx, existing_dispute.resolve())?;
                        }
                        DisputeType::Chargeback => {
                            match transaction_type {
                                TransactionType::Deposit { amount } => {
                                    assert!(
                                        client.held >= amount,
                                        "Client held amount should be greater than or equal to the disputed amount"
                                    );
                                    client.held -= amount;
                                    client.locked = true;
                                }
                                TransactionType::Withdrawal { amount } => {
                                    assert!(
                                        client.held >= amount,
                                        "Client held amount should be greater than or equal to the disputed amount"
                                    );
                                    client.held -= amount;
                                    client.available += amount;
                                    client.locked = true;
                                }
                            }

                            store.update_or_create_dispute(tx, existing_dispute.chargeback())?;
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Get current state for all clients from the store.
    pub fn get_all_clients(&self) -> Result<impl Iterator<Item = &Client>, EngineError<S::Error>> {
        Ok(self.store.get_all_clients()?)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use rust_decimal::dec;

    use super::*;
    use crate::types::{Amount, ClientId, Dispute, Transaction, TxId};

    fn test_fail_engine_process<S: TransactionEngineStore + Default>(
        transactions: Vec<TransactionUpdate>,
    ) -> (
        Result<Vec<Client>, EngineError<S::Error>>,
        Result<Vec<Client>, EngineError<S::Error>>,
    ) {
        let mut with_fail = TransactionEngine::builder()
            .fail_on_error(true)
            .store(S::default())
            .build();

        let mut no_fail = TransactionEngine::builder()
            .fail_on_error(false)
            .store(S::default())
            .build();

        fn get_clients<S: TransactionEngineStore>(
            engine: &TransactionEngine<S>,
        ) -> Result<Vec<Client>, EngineError<S::Error>> {
            let mut clients: Vec<_> = engine.get_all_clients()?.cloned().collect();
            clients.sort_by_key(|client: &Client| client.id);
            Ok(clients)
        }

        (
            with_fail
                .run(transactions.clone())
                .and_then(|_| get_clients(&with_fail)),
            no_fail
                .run(transactions)
                .and_then(|_| get_clients(&no_fail)),
        )
    }

    #[test_log::test]
    fn test_engine_process_no_fail() {
        let transactions = vec![
            TransactionUpdate::Transaction(Transaction {
                client: ClientId::from(1),
                tx: TxId::from(1),
                transaction: TransactionType::Deposit {
                    amount: Amount::from(dec!(52)),
                },
            }),
            TransactionUpdate::Transaction(Transaction {
                client: ClientId::from(3),
                tx: TxId::from(2),
                transaction: TransactionType::Deposit {
                    amount: Amount::from(dec!(100.23)),
                },
            }),
            TransactionUpdate::Transaction(Transaction {
                client: ClientId::from(3),
                tx: TxId::from(3),
                transaction: TransactionType::Withdrawal {
                    amount: Amount::from(dec!(28.13)),
                },
            }),
            TransactionUpdate::Transaction(Transaction {
                client: ClientId::from(1),
                tx: TxId::from(4),
                transaction: TransactionType::Deposit {
                    amount: Amount::from(dec!(80)),
                },
            }),
            TransactionUpdate::Dispute(Dispute {
                client: ClientId::from(1),
                tx: TxId::from(1),
                dispute: DisputeType::Dispute,
            }),
            TransactionUpdate::Transaction(Transaction {
                client: ClientId::from(1),
                tx: TxId::from(5),
                transaction: TransactionType::Withdrawal {
                    amount: Amount::from(dec!(40)),
                },
            }),
            TransactionUpdate::Transaction(Transaction {
                client: ClientId::from(3),
                tx: TxId::from(6),
                transaction: TransactionType::Deposit {
                    amount: Amount::from(dec!(30)),
                },
            }),
            TransactionUpdate::Dispute(Dispute {
                client: ClientId::from(1),
                tx: TxId::from(1),
                dispute: DisputeType::Chargeback,
            }),
            TransactionUpdate::Dispute(Dispute {
                client: ClientId::from(3),
                tx: TxId::from(2),
                dispute: DisputeType::Dispute,
            }),
        ];

        let (with_fail, no_fail) =
            test_fail_engine_process::<InMemoryTransactionEngine>(transactions);

        let expected = vec![
            Client {
                id: ClientId::from(1),
                available: Amount::from(dec!(40)),
                held: Amount::from(dec!(0)),
                locked: true,
            },
            Client {
                id: ClientId::from(3),
                available: Amount::from(dec!(1.87)),
                held: Amount::from(dec!(100.23)),
                locked: false,
            },
        ];

        assert_eq!(with_fail.as_ref(), Ok(&expected));
        assert_eq!(no_fail.as_ref(), Ok(&expected));
    }
}
