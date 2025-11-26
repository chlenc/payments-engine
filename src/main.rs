mod engine;
mod errors;
mod models;

use csv::{ReaderBuilder, WriterBuilder};
use engine::Engine;
use errors::Error;
use models::{InputRecord, OutputRecord};
use std::env;
use std::io;

fn main() -> Result<(), Error> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <transactions.csv>", args[0]);
        std::process::exit(1);
    }

    let input_path = &args[1];
    let mut engine = Engine::new();

    let mut reader = ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(true)
        .from_path(input_path)?;

    let mut processed = 0u64;
    let mut skipped = 0u64;

    for result in reader.deserialize() {
        let record: InputRecord = match result {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Warning: Skipping invalid record: {}", e);
                skipped += 1;
                continue;
            }
        };
        engine.process(record);
        processed += 1;
    }

    if skipped > 0 {
        eprintln!(
            "Processed {} records, skipped {} invalid records",
            processed, skipped
        );
    }

    let mut writer = WriterBuilder::new()
        .has_headers(true)
        .from_writer(io::stdout());

    let mut accounts: Vec<_> = engine.get_accounts().iter().collect();
    accounts.sort_by_key(|(client_id, _)| *client_id);

    for (client_id, account) in accounts {
        writer.serialize(OutputRecord {
            client: *client_id,
            available: account.available.round_dp(4),
            held: account.held.round_dp(4),
            total: account.total().round_dp(4),
            locked: account.locked,
        })?;
    }

    writer.flush()?;
    Ok(())
}
