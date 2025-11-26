# Payment Engine

A simple payment processing engine that reads transaction CSV files and outputs account states.

## Building

```bash
cargo build
```

For release build:

```bash
cargo build --release
```

## Running

The program reads a CSV file with transactions and outputs account states to stdout:

```bash
cargo run -- <transactions.csv> > accounts.csv
```

Example:

```bash
cargo run -- data/test_spec_example.csv > output.csv
```

## Testing

Run all unit tests:

```bash
cargo test
```

Run tests with output:

```bash
cargo test -- --nocapture
```

Run specific test:

```bash
cargo test test_fraud_scenario
```

## Input Format

CSV file with columns:
- `type` - transaction type: `deposit`, `withdrawal`, `dispute`, `resolve`, `chargeback`
- `client` - client ID (u16)
- `tx` - transaction ID (u32, unique globally)
- `amount` - decimal amount (up to 4 decimal places, optional for dispute/resolve/chargeback)

Example:
```csv
type,client,tx,amount
deposit,1,1,1.0
deposit,2,2,2.0
withdrawal,1,3,1.5
dispute,1,1,
resolve,1,1,
chargeback,2,2,
```

## Output Format

CSV file with columns:
- `client` - client ID
- `available` - funds available for trading/withdrawal
- `held` - funds held due to dispute
- `total` - available + held
- `locked` - account frozen (chargeback occurred)

Example:
```csv
client,available,held,total,locked
1,1.5000,0.0000,1.5000,false
2,2.0000,0.0000,2.0000,false
```

## Transaction Types

1. **Deposit** - Increases available and total
2. **Withdrawal** - Decreases available and total (ignored if insufficient funds)
3. **Dispute** - Moves amount from available to held (only deposits can be disputed)
4. **Resolve** - Moves amount back from held to available
5. **Chargeback** - Removes held funds permanently and locks account

## Design Decisions and Assumptions

### Dispute Rules

**Assumption: Only deposit transactions can be disputed.**

The specification does not explicitly state this, but from a banking perspective, only incoming payments (deposits) can be reversed via chargeback. Withdrawal transactions cannot be disputed, as they represent outgoing funds that have already left the account.

### Fraud Scenario Handling

**Assumption: Negative available and total values are allowed.**

The specification describes a fraud scenario: "deposit → buy BTC → withdraw → reverse fiat payment". To support this flow, the engine allows `available` to become negative when a deposit is disputed after the funds have been withdrawn.

After a chargeback in this scenario, `total` may be negative, representing the net position of the bank after the fraudulent transaction. This is a deliberate design choice to accurately model the fraud case where the bank is in a net negative position.

### Account Invariants

**Guarantee: `total` always equals `available + held`.**

The engine maintains the invariant that `total = available + held` at all times. This is enforced by computing `total` as a derived value rather than storing it separately.

### Decimal Precision

**Output format: Exactly 4 decimal places.**

All decimal values in the output are formatted with exactly 4 decimal places (e.g., `1.5000`, `0.0000`). This ensures consistent formatting and matches the specification requirement of "up to 4 decimal places".

## Sample Data

Test CSV files are located in the `data/` directory:

- `test_spec_example.csv` - Basic example from specification
- `test_transactions.csv` - Tests dispute/resolve/chargeback flows
- `test_complex.csv` - Complex scenario with multiple clients
- `test_fraud.csv` - Fraud scenario: deposit → withdraw → dispute → chargeback

## Project Structure

- `src/main.rs` - CLI interface and CSV I/O
- `src/engine.rs` - Payment engine logic
- `src/models.rs` - Data models and types
- `src/errors.rs` - Error handling

## Features

- Streams large CSV files (doesn't load entire file into memory)
- Handles all transaction types including disputes and chargebacks
- Supports fraud scenario: dispute after withdrawal
- Type-safe decimal arithmetic (no floating-point errors)
- Comprehensive unit tests
- Integration tests for CSV I/O

## Performance

The engine is designed for efficiency:

- **Memory**: O(1) per transaction - streams records one at a time, doesn't load entire file
- **Time**: O(n) where n is the number of transactions
- **Storage**: Uses HashMap for O(1) lookup of accounts and transactions
- **Decimal precision**: Uses `rust_decimal` for exact decimal arithmetic (no floating-point errors)

The implementation can handle very large datasets (millions of transactions) as long as the number of unique clients and transactions fits in memory. Transaction IDs are u32, supporting up to ~4 billion unique transactions.

## Error Handling

Invalid CSV records are skipped with a warning message printed to stderr. The program continues processing remaining records. At the end, statistics are printed showing how many records were processed and how many were skipped.

Example output:
```
Warning: Skipping invalid record: CSV error: ...
Processed 1000 records, skipped 5 invalid records
```

