# Challenge Transaction Engine

This is a a simple toy payments engine that reads a series of transactions from a CSV, updates client accounts, handles disputes and chargebacks, and then outputs the state of clients accounts as a CSV.

## Usage

It's a typical Rust project, so you can use `cargo build` and `cargo run` to build and run the program.

Crate provides a CLI interface, please run `cargo run -- --help` to see the available options.

The general example of running the program is following:

```bash
cargo run -- transactions.csv
```

where `transactions.csv` is a CSV file with a list of transactions.

If you want to output the result to a file:

```bash
cargo run -- transactions.csv > accounts.csv
# or for nushell
cargo run -- transactions.csv out> accounts.csv
```

The program will output tracing logs to stderr if proper `RUST_LOG` environment variable is set (see `.env.example` for an example).

## Architecture

### Project structure

- `src/main.rs` - the main entry for CLI
- `src/transaction_engine` - the main logic for the transaction engine
    - `src/transaction_engine/engine.rs` - the main implementation of the transaction engine. Most of the unit tests are in this file.
    - `src/transaction_engine/store` - implementation of the transaction store (in-memory only for now)
- `src/ser_deser` - various serialization and deserialization implementations (csv only for now)
- `src/types` - various types used in the program

### Type-safety

All the used types are represented by type-safe wrappers to make sure the right usage of the types when running serialization/deserialization and prevent wrong combining of types. It's done by using enums where applicable and new-type pattern for primitive types. This approach allows to minimize the amount of runtime checks, make the code more readable and reduce the risk of bugs.

### Serialization/deserialization

Serialization/deserialization is done using `serde` crate. `csv` crate is used for CSV serialization/deserialization.

### Transaction engine

Transaction engine could use different stores implementation for storing the transactions. This allows to process the transactions in different ways that are more suitable for the particular use case. For now, only in-memory store is implemented that uses `hashbrown::HashMap` for storing transactions, dispute and clients.

The transaction engine processes the transactions sequentially and updates the store accordingly. This is done by using `run` method of the `TransactionEngine` struct that accepts an Iterator of transaction updates. The `run` method could be called multiple times to process transactions in batches and/or transactions from different sources.

The `TransactionEngine` implementation is heavily covered by unit tests provided in the `src/transaction_engine/engine.rs` file. Please, check the tests for more details on the implementation and handling different cases while processing transactions.

## Used libraries

- `rust_decimal` - to represent amounts and amount operations with high performance and without round-off errors
- `serde` - for serialization/deserialization
- `csv` - for CSV serialization/deserialization
- `derive_more` - derive macros that simplify the traits implementations for new-types and wrapper types
- `bon` - handful macros for implementing Type Builder pattern
- `tracing` - for logging
- `hashbrown` - HashMap implementation with better performance than std
- `clap` - for CLI interface

## Notes

### AI usage

The AI was used to discuss the parts of the transactions logic and to verify the edge cases. For coding AI tools were used mostly as an augmented code-completion tool to speed up writing repetitive code like traits implementation, enums pattern matching, tests setup. The agents were used only for most simple cases like setting up the tracing subscriber or for experiments on how to workaround some issues (with csv enum parsing for example). All the code was heavily reviewed and verified by the human. During the development no LLMs were hurt and minimal amount of tokens was burned.
