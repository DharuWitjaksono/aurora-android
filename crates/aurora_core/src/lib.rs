pub mod accounting;
pub mod db;
pub mod subledgers;

pub use rusqlite::Connection;
use std::path::Path;

pub fn open_database(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder DB: {e}"))?;
        }
    }
    let conn = Connection::open(path).map_err(|e| format!("Gagal membuka SQLite: {e}"))?;
    db::init_db(&conn).map_err(|e| format!("Gagal inisialisasi skema DB: {e}"))?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection, String> {
    let conn = Connection::open_in_memory().map_err(|e| format!("Gagal membuka SQLite in-memory: {e}"))?;
    db::init_db(&conn).map_err(|e| format!("Gagal inisialisasi skema DB: {e}"))?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    #[test]
    fn test_balanced_journal_and_summary() {
        let conn = open_in_memory().expect("init db");
        let lines = vec![
            (
                "1000".to_string(),
                "Terima kas".to_string(),
                Decimal::from_str("250000.00").unwrap(),
                Decimal::ZERO,
            ),
            (
                "4000".to_string(),
                "Penjualan".to_string(),
                Decimal::ZERO,
                Decimal::from_str("250000.00").unwrap(),
            ),
        ];
        let jid = accounting::post_balanced(&conn, "2026-12-18", "Penjualan Tunai", "mobile", lines)
            .expect("post journal");
        assert!(jid.starts_with("JRN-"));

        let s = accounting::dashboard_summary(&conn).expect("summary");
        assert_eq!(s.cash_balance, Decimal::from_str("250000.00").unwrap());
        assert_eq!(s.revenue_total, Decimal::from_str("250000.00").unwrap());
        assert_eq!(s.journal_count, 1);
    }

    #[test]
    fn test_rejects_unbalanced_journal() {
        let conn = open_in_memory().expect("init db");
        let lines = vec![
            (
                "1000".to_string(),
                "Debit".to_string(),
                Decimal::from_str("100000.00").unwrap(),
                Decimal::ZERO,
            ),
            (
                "4000".to_string(),
                "Kredit tidak sama".to_string(),
                Decimal::ZERO,
                Decimal::from_str("50000.00").unwrap(),
            ),
        ];
        let err = accounting::post_balanced(&conn, "2026-12-18", "Salah", "mobile", lines);
        assert!(err.is_err());
    }

    #[test]
    fn test_cash_bank_receipt_and_closed_period_guard() {
        let conn = open_in_memory().expect("init db");
        subledgers::record_cash_bank(
            &conn,
            "RECEIPT",
            "2026-12-18",
            "4100",
            "1010",
            "500000.00",
            "Pendapatan Jasa",
            "mobile",
            "HQ",
        )
        .expect("record receipt");

        accounting::close_period(&conn, "2026-12", "owner").expect("close period");
        let blocked = accounting::ensure_period_open(&conn, "2026-12-20");
        assert!(blocked.is_err());
    }
}
