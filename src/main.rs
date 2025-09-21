use challenge_transaction_engine::ser_deser::csv::{FromCsv, IntoCsv};
use challenge_transaction_engine::transaction_engine::{
    InMemoryTransactionEngine, TransactionEngine,
};
use challenge_transaction_engine::types::TransactionUpdate;
use clap::Parser;

type AnyError = Box<dyn std::error::Error>;

/// Run a simple toy transactions engine that processes the payments crediting and debiting accounts
#[derive(Debug, Parser)]
#[command(version, author, about)]
struct Cli {
    /// Input to csv file with transactions.
    input_file: String,
    /// Fail on error encountered during processing.
    /// If false, errors are logged and processing continues.
    #[arg(long)]
    fail_on_error: bool,
}

fn main() -> Result<(), AnyError> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    let mut engine = TransactionEngine::builder()
        .fail_on_error(cli.fail_on_error)
        .store(InMemoryTransactionEngine::new())
        .build();

    let mut csv_reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(cli.input_file)?;

    let transactions = <Vec<TransactionUpdate> as FromCsv>::from_csv(&mut csv_reader)?;

    engine.run(transactions)?;

    let mut writer = csv::Writer::from_writer(std::io::stdout());

    engine.get_all_clients()?.into_csv(&mut writer)?;

    Ok(())
}
