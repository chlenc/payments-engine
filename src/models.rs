use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer};
use std::str::FromStr;

pub type ClientId = u16;
pub type TransactionId = u32;

#[derive(Debug, Clone)]
pub struct Account {
    pub available: Decimal,
    pub held: Decimal,
    pub locked: bool,
}

impl Account {
    pub fn new() -> Self {
        Self {
            available: Decimal::ZERO,
            held: Decimal::ZERO,
            locked: false,
        }
    }

    pub fn total(&self) -> Decimal {
        self.available + self.held
    }
}

impl Default for Account {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionType {
    Deposit,
    Withdrawal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxStatus {
    Regular,
    Disputed,
    ChargedBack,
}

#[derive(Debug, Clone)]
pub struct StoredTx {
    pub client_id: ClientId,
    pub tx_type: TransactionType,
    pub amount: Decimal,
    pub status: TxStatus,
}

#[derive(Debug, Deserialize)]
pub struct InputRecord {
    #[serde(rename = "type")]
    pub tx_kind: String,
    pub client: ClientId,
    pub tx: TransactionId,
    #[serde(deserialize_with = "deserialize_optional_amount")]
    pub amount: Option<Decimal>,
}

fn deserialize_optional_amount<'de, D>(deserializer: D) -> Result<Option<Decimal>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        None => Ok(None),
        Some(ref s) if s.trim().is_empty() => Ok(None),
        Some(s) => Decimal::from_str(s.trim())
            .map(Some)
            .map_err(serde::de::Error::custom),
    }
}

#[derive(Debug)]
pub struct OutputRecord {
    pub client: ClientId,
    pub available: Decimal,
    pub held: Decimal,
    pub total: Decimal,
    pub locked: bool,
}

impl serde::Serialize for OutputRecord {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("OutputRecord", 5)?;
        state.serialize_field("client", &self.client)?;
        state.serialize_field("available", &format_decimal(self.available))?;
        state.serialize_field("held", &format_decimal(self.held))?;
        state.serialize_field("total", &format_decimal(self.total))?;
        state.serialize_field("locked", &self.locked)?;
        state.end()
    }
}

pub fn format_decimal(d: Decimal) -> String {
    format!("{:.4}", d.round_dp(4))
}
