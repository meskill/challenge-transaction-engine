use crate::transaction_engine::dispute::DisputeState;
use crate::types::{ClientId, TxId};

#[derive(Debug, Display, Clone, From, Error, PartialEq, Eq)]
pub enum EngineError<StoreError: std::error::Error> {
    #[display("Insufficient funds to make the withdrawal for client: {client}")]
    InsufficientFundsWithdrawal { client: ClientId },
    #[display("Insufficient funds to start the dispute for client: {client} and tx: {tx}")]
    InsufficientFundsDispute { client: ClientId, tx: TxId },
    #[display("Client account is locked for client: {client}")]
    ClientAccountLocked { client: ClientId },
    #[display("Transaction not found for dispute with tx: {tx}")]
    DisputeTransactionNotFound { tx: TxId },
    #[display(
        "Dispute transaction client mismatch for tx: {tx}, requested client: {requested_client}, actual client: {actual_client}"
    )]
    DisputeTransactionClientMismatch {
        tx: TxId,
        requested_client: ClientId,
        actual_client: ClientId,
    },
    #[display("Dispute already exists for tx: {tx} and a state: {state}")]
    DisputeAlreadyExists { tx: TxId, state: DisputeState },
    #[display("Dispute not found for tx: {tx}")]
    DisputeNotFound { tx: TxId },
    #[display("Dispute already finalized for tx: {tx} and a state: {state}")]
    DisputeAlreadyFinalized { tx: TxId, state: DisputeState },
    #[from]
    StoreError(StoreError),
}
