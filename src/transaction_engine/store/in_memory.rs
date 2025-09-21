use super::traits::TransactionEngineStore;
use crate::hashmap::HashMap;
use crate::transaction_engine::dispute::Dispute;
use crate::types::{Client, ClientId, Transaction, TxId};

/// In-memory storage for the transactions data.
#[derive(Default)]
pub struct InMemoryTransactionEngine {
    clients: HashMap<ClientId, Client>,
    transactions: HashMap<TxId, Transaction>,
    disputes: HashMap<TxId, Dispute>,
}

impl InMemoryTransactionEngine {
    pub fn new() -> Self {
        Self::default()
    }
}

impl TransactionEngineStore for InMemoryTransactionEngine {
    type Error = std::convert::Infallible;

    fn get_or_create_client(&mut self, client: ClientId) -> Result<&mut Client, Self::Error> {
        let client = self
            .clients
            .entry(client)
            .or_insert_with(|| Client::new(client));

        Ok(client)
    }

    fn add_transaction(&mut self, transaction: Transaction) -> Result<(), Self::Error> {
        self.transactions.insert(transaction.tx, transaction);
        Ok(())
    }

    fn get_transaction(&self, tx: TxId) -> Result<Option<&Transaction>, Self::Error> {
        Ok(self.transactions.get(&tx))
    }

    fn get_dispute(&self, tx: TxId) -> Result<Option<&Dispute>, Self::Error> {
        Ok(self.disputes.get(&tx))
    }

    fn update_or_create_dispute(&mut self, tx: TxId, dispute: Dispute) -> Result<(), Self::Error> {
        self.disputes.insert(tx, dispute);
        Ok(())
    }

    fn get_all_clients(&self) -> Result<impl Iterator<Item = &Client>, Self::Error> {
        Ok(self.clients.values())
    }
}
