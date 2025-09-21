use crate::transaction_engine::dispute::Dispute;
use crate::types::{Client, ClientId, Transaction, TxId};

/// Transaction engine store trait for accessing clients, transactions, and disputes data.
pub trait TransactionEngineStore {
    type Error: std::error::Error;

    /// Get an existing client or create a new one if it doesn't exist.
    fn get_or_create_client(&mut self, client: ClientId) -> Result<&mut Client, Self::Error>;

    /// Add a new transaction to the transaction store.
    fn add_transaction(&mut self, transaction: Transaction) -> Result<(), Self::Error>;
    /// Get an existing transaction from store.
    fn get_transaction(&self, tx: TxId) -> Result<Option<&Transaction>, Self::Error>;

    /// Get previously stored dispute by transaction ID.
    fn get_dispute(&self, tx: TxId) -> Result<Option<&Dispute>, Self::Error>;
    /// Update an existing dispute or create a new one if it doesn't exist.
    fn update_or_create_dispute(&mut self, tx: TxId, dispute: Dispute) -> Result<(), Self::Error>;

    /// Get current state for all clients.
    fn get_all_clients(&self) -> Result<impl Iterator<Item = &Client>, Self::Error>;
}
