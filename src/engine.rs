use crate::models::{
    Account, ClientId, InputRecord, StoredTx, TransactionId, TransactionType, TxStatus,
};
use rust_decimal::Decimal;
use std::collections::HashMap;

pub struct Engine {
    accounts: HashMap<ClientId, Account>,
    transactions: HashMap<TransactionId, StoredTx>,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
            transactions: HashMap::new(),
        }
    }

    fn get_or_create_account(&mut self, client_id: ClientId) -> &mut Account {
        self.accounts.entry(client_id).or_default()
    }

    pub fn process(&mut self, record: InputRecord) {
        match record.tx_kind.as_str() {
            "deposit" => self.handle_deposit(record),
            "withdrawal" => self.handle_withdrawal(record),
            "dispute" => self.handle_dispute(record),
            "resolve" => self.handle_resolve(record),
            "chargeback" => self.handle_chargeback(record),
            _ => {}
        }
    }

    fn handle_deposit(&mut self, record: InputRecord) {
        let amount = match record.amount {
            Some(amt) if amt > Decimal::ZERO => amt,
            _ => return,
        };

        let account = self.get_or_create_account(record.client);
        if account.locked {
            return;
        }

        account.available += amount;
        self.transactions.insert(
            record.tx,
            StoredTx {
                client_id: record.client,
                tx_type: TransactionType::Deposit,
                amount,
                status: TxStatus::Regular,
            },
        );
    }

    fn handle_withdrawal(&mut self, record: InputRecord) {
        let amount = match record.amount {
            Some(amt) if amt > Decimal::ZERO => amt,
            _ => return,
        };

        let account = self.get_or_create_account(record.client);
        if account.locked || account.available < amount {
            return;
        }

        account.available -= amount;
        self.transactions.insert(
            record.tx,
            StoredTx {
                client_id: record.client,
                tx_type: TransactionType::Withdrawal,
                amount,
                status: TxStatus::Regular,
            },
        );
    }

    fn handle_dispute(&mut self, record: InputRecord) {
        let (client_id, amount, status, tx_type) = match self.transactions.get(&record.tx) {
            Some(tx) => (tx.client_id, tx.amount, tx.status, tx.tx_type),
            None => return,
        };

        if client_id != record.client
            || status != TxStatus::Regular
            || tx_type != TransactionType::Deposit
        {
            return;
        }

        let account = self.get_or_create_account(record.client);
        if account.locked {
            return;
        }

        account.available -= amount;
        account.held += amount;

        if let Some(tx) = self.transactions.get_mut(&record.tx) {
            tx.status = TxStatus::Disputed;
        }
    }

    fn handle_resolve(&mut self, record: InputRecord) {
        let (client_id, amount, status) = match self.transactions.get(&record.tx) {
            Some(tx) => (tx.client_id, tx.amount, tx.status),
            None => return,
        };

        if client_id != record.client || status != TxStatus::Disputed {
            return;
        }

        let account = self.get_or_create_account(record.client);
        if account.locked || account.held < amount {
            return;
        }

        account.held -= amount;
        account.available += amount;

        if let Some(tx) = self.transactions.get_mut(&record.tx) {
            tx.status = TxStatus::Regular;
        }
    }

    fn handle_chargeback(&mut self, record: InputRecord) {
        let (client_id, amount, status) = match self.transactions.get(&record.tx) {
            Some(tx) => (tx.client_id, tx.amount, tx.status),
            None => return,
        };

        if client_id != record.client || status != TxStatus::Disputed {
            return;
        }

        let account = self.get_or_create_account(record.client);
        if account.locked || account.held < amount {
            return;
        }

        account.held -= amount;
        account.locked = true;

        if let Some(tx) = self.transactions.get_mut(&record.tx) {
            tx.status = TxStatus::ChargedBack;
        }
    }

    pub fn get_accounts(&self) -> &HashMap<ClientId, Account> {
        &self.accounts
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
