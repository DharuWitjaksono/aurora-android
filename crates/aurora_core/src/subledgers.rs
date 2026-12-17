use crate::accounting::post_balanced_entity;
use chrono::Utc;
use rusqlite::{params, Connection};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashBankRow {
    pub txn_id: String,
    pub txn_type: String,
    pub txn_date: String,
    pub from_account: String,
    pub to_account: String,
    pub amount: String,
    pub description: String,
    pub journal_id: String,
}

#[allow(clippy::too_many_arguments)]
pub fn record_cash_bank(
    conn: &Connection,
    txn_type: &str,
    txn_date: &str,
    from_account: &str,
    to_account: &str,
    amount_str: &str,
    description: &str,
    actor: &str,
    entity_id: &str,
) -> Result<String, String> {
    let amount = Decimal::from_str(amount_str.trim())
        .map_err(|_| "Nominal harus berupa angka valid.".to_string())?;
    if amount <= Decimal::ZERO {
        return Err("Nominal harus lebih dari 0.".to_string());
    }

    let lines = vec![
        (to_account.to_string(), description.to_string(), amount, Decimal::ZERO),
        (from_account.to_string(), description.to_string(), Decimal::ZERO, amount),
    ];

    let journal_id = post_balanced_entity(conn, txn_date, description, actor, entity_id, lines)?;
    let txn_id = format!("CB-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO cash_bank_txns (txn_id, txn_type, txn_date, from_account, to_account, amount, description, journal_id, created_at, entity_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            txn_id,
            txn_type,
            txn_date,
            from_account,
            to_account,
            format!("{amount:.2}"),
            description,
            journal_id,
            now,
            entity_id
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(txn_id)
}

pub fn list_cash_bank(conn: &Connection, limit: i64) -> Result<Vec<CashBankRow>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT txn_id, txn_type, txn_date, from_account, to_account, amount, description, journal_id
             FROM cash_bank_txns
             ORDER BY created_at DESC
             LIMIT ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![limit], |r| {
            Ok(CashBankRow {
                txn_id: r.get(0)?,
                txn_type: r.get(1)?,
                txn_date: r.get(2)?,
                from_account: r.get(3)?,
                to_account: r.get(4)?,
                amount: r.get(5)?,
                description: r.get(6)?,
                journal_id: r.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    Ok(rows)
}
