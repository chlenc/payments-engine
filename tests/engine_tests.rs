use rust_coding_test::engine::Engine;
use rust_coding_test::models::{ClientId, InputRecord, TransactionId};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn create_deposit(client: ClientId, tx: TransactionId, amount: Decimal) -> InputRecord {
    InputRecord {
        tx_kind: "deposit".to_string(),
        client,
        tx,
        amount: Some(amount),
    }
}

fn create_withdrawal(client: ClientId, tx: TransactionId, amount: Decimal) -> InputRecord {
    InputRecord {
        tx_kind: "withdrawal".to_string(),
        client,
        tx,
        amount: Some(amount),
    }
}

fn create_dispute(client: ClientId, tx: TransactionId) -> InputRecord {
    InputRecord {
        tx_kind: "dispute".to_string(),
        client,
        tx,
        amount: None,
    }
}

fn create_resolve(client: ClientId, tx: TransactionId) -> InputRecord {
    InputRecord {
        tx_kind: "resolve".to_string(),
        client,
        tx,
        amount: None,
    }
}

fn create_chargeback(client: ClientId, tx: TransactionId) -> InputRecord {
    InputRecord {
        tx_kind: "chargeback".to_string(),
        client,
        tx,
        amount: None,
    }
}

#[test]
fn test_deposit() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.5)));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(10.5));
    assert_eq!(account.held, dec!(0));
    assert_eq!(account.total(), dec!(10.5));
    assert!(!account.locked);
}

#[test]
fn test_withdrawal_sufficient_funds() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_withdrawal(1, 2, dec!(3.5)));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(6.5));
    assert_eq!(account.total(), dec!(6.5));
}

#[test]
fn test_withdrawal_insufficient_funds() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_withdrawal(1, 2, dec!(15.0)));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(10.0));
}

#[test]
fn test_dispute_and_resolve() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_dispute(1, 1));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(0));
    assert_eq!(account.held, dec!(10.0));
    assert_eq!(account.total(), dec!(10.0));

    engine.process(create_resolve(1, 1));
    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(10.0));
    assert_eq!(account.held, dec!(0));
    assert_eq!(account.total(), dec!(10.0));
}

#[test]
fn test_chargeback() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_dispute(1, 1));
    engine.process(create_chargeback(1, 1));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(0));
    assert_eq!(account.held, dec!(0));
    assert_eq!(account.total(), dec!(0));
    assert!(account.locked);
}

#[test]
fn test_dispute_nonexistent_tx() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_dispute(1, 999));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(10.0));
    assert_eq!(account.held, dec!(0));
}

#[test]
fn test_resolve_without_dispute() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_resolve(1, 1));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(10.0));
    assert_eq!(account.held, dec!(0));
}

#[test]
fn test_chargeback_without_dispute() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_chargeback(1, 1));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(10.0));
    assert!(!account.locked);
}

#[test]
fn test_locked_account_ignores_deposit() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_dispute(1, 1));
    engine.process(create_chargeback(1, 1));

    engine.process(create_deposit(1, 2, dec!(5.0)));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(0));
    assert!(account.locked);
}

#[test]
fn test_dispute_wrong_client() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_dispute(2, 1));

    let account1 = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account1.available, dec!(10.0));
}

#[test]
fn test_multiple_clients() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_deposit(2, 2, dec!(20.0)));
    engine.process(create_withdrawal(1, 3, dec!(5.0)));

    let account1 = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account1.available, dec!(5.0));

    let account2 = engine.get_accounts().get(&2).unwrap();
    assert_eq!(account2.available, dec!(20.0));
}

#[test]
fn test_fraud_scenario_deposit_withdraw_dispute_chargeback() {
    let mut engine = Engine::new();

    engine.process(create_deposit(1, 1, dec!(10.0)));
    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(10.0));
    assert_eq!(account.held, dec!(0));

    engine.process(create_withdrawal(1, 2, dec!(10.0)));
    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(0));
    assert_eq!(account.held, dec!(0));

    engine.process(create_dispute(1, 1));
    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(-10.0));
    assert_eq!(account.held, dec!(10.0));
    assert_eq!(account.total(), dec!(0));

    engine.process(create_chargeback(1, 1));
    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(-10.0));
    assert_eq!(account.held, dec!(0));
    assert_eq!(account.total(), dec!(-10.0));
    assert!(account.locked);
}

#[test]
fn test_dispute_after_withdrawal() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_withdrawal(1, 2, dec!(10.0)));
    engine.process(create_dispute(1, 1));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(-10.0));
    assert_eq!(account.held, dec!(10.0));
    assert_eq!(account.total(), dec!(0));
}

#[test]
fn test_dispute_withdrawal_ignored() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_withdrawal(1, 2, dec!(5.0)));
    engine.process(create_dispute(1, 2));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, dec!(5.0));
    assert_eq!(account.held, dec!(0));
}

#[test]
fn test_locked_account_ignores_withdrawal() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_dispute(1, 1));
    engine.process(create_chargeback(1, 1));

    let account_before = engine.get_accounts().get(&1).unwrap().clone();
    engine.process(create_withdrawal(1, 2, dec!(5.0)));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, account_before.available);
    assert_eq!(account.held, account_before.held);
    assert!(account.locked);
}

#[test]
fn test_locked_account_ignores_dispute() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_deposit(1, 2, dec!(5.0)));
    engine.process(create_dispute(1, 1));
    engine.process(create_chargeback(1, 1));

    let account_before = engine.get_accounts().get(&1).unwrap().clone();
    engine.process(create_dispute(1, 2));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, account_before.available);
    assert_eq!(account.held, account_before.held);
    assert!(account.locked);
}

#[test]
fn test_locked_account_ignores_resolve() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_dispute(1, 1));
    engine.process(create_chargeback(1, 1));

    let account_before = engine.get_accounts().get(&1).unwrap().clone();
    engine.process(create_resolve(1, 1));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, account_before.available);
    assert_eq!(account.held, account_before.held);
    assert!(account.locked);
}

#[test]
fn test_locked_account_ignores_chargeback() {
    let mut engine = Engine::new();
    engine.process(create_deposit(1, 1, dec!(10.0)));
    engine.process(create_deposit(1, 2, dec!(5.0)));
    engine.process(create_dispute(1, 1));
    engine.process(create_chargeback(1, 1));

    engine.process(create_dispute(1, 2));
    let account_before = engine.get_accounts().get(&1).unwrap().clone();
    engine.process(create_chargeback(1, 2));

    let account = engine.get_accounts().get(&1).unwrap();
    assert_eq!(account.available, account_before.available);
    assert_eq!(account.held, account_before.held);
    assert!(account.locked);
}
