use chrono::Utc;
use rusqlite::{params, Connection};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountRow {
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub normal_balance: String,
    pub is_cash: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalSummaryRow {
    pub journal_id: String,
    pub transaction_date: String,
    pub description: String,
    pub status: String,
    pub total_debit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub cash_balance: Decimal,
    pub ar_balance: Decimal,
    pub ap_balance: Decimal,
    pub revenue_total: Decimal,
    pub expense_total: Decimal,
    pub net_income: Decimal,
    pub journal_count: i64,
}

pub fn ensure_period_open(conn: &Connection, tx_date: &str) -> Result<(), String> {
    if tx_date.len() < 7 {
        return Err("Format tanggal transaksi harus YYYY-MM-DD.".to_string());
    }
    let period_key = &tx_date[..7];
    let status: Option<String> = conn
        .query_row(
            "SELECT status FROM periods WHERE period_key = ?1",
            params![period_key],
            |r| r.get(0),
        )
        .ok();
    if status.as_deref() == Some("CLOSED") {
        return Err(format!(
            "Periode {period_key} sudah CLOSED. Posting ditolak oleh Accounting Core."
        ));
    }
    let _ = conn.execute(
        "INSERT OR IGNORE INTO periods (period_key, status) VALUES (?1, 'OPEN')",
        params![period_key],
    );
    Ok(())
}

pub fn close_period(conn: &Connection, period_key: &str, actor: &str) -> Result<(), String> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO periods (period_key, status, closed_by, closed_at)
         VALUES (?1, 'CLOSED', ?2, ?3)
         ON CONFLICT(period_key) DO UPDATE SET status='CLOSED', closed_by=?2, closed_at=?3",
        params![period_key, actor, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn post_balanced(
    conn: &Connection,
    tdate: &str,
    desc: &str,
    actor: &str,
    lines: Vec<(String, String, Decimal, Decimal)>,
) -> Result<String, String> {
    post_balanced_entity(conn, tdate, desc, actor, "HQ", lines)
}

pub fn post_balanced_entity(
    conn: &Connection,
    tdate: &str,
    desc: &str,
    actor: &str,
    entity_id: &str,
    lines: Vec<(String, String, Decimal, Decimal)>,
) -> Result<String, String> {
    ensure_period_open(conn, tdate)?;
    let sum_d: Decimal = lines.iter().map(|l| l.2).sum();
    let sum_c: Decimal = lines.iter().map(|l| l.3).sum();
    if sum_d <= Decimal::ZERO || sum_d != sum_c {
        return Err(format!("Jurnal tidak seimbang: Debit={sum_d} Kredit={sum_c}"));
    }
    let jid = format!("JRN-{}", &Uuid::new_v4().to_string()[..8]);
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO journals (journal_id, transaction_date, description, status, prepared_by, approved_by, posted_by, created_at, approved_at, posted_at, entity_id)
         VALUES (?1, ?2, ?3, 'POSTED', ?4, 'accounting_core', ?4, ?5, ?5, ?5, ?6)",
        params![jid, tdate, desc, actor, now, entity_id],
    )
    .map_err(|e| e.to_string())?;
    for (idx, (acc, ldesc, d, c)) in lines.iter().enumerate() {
        conn.execute(
            "INSERT INTO journal_lines (journal_id, line_no, account_code, line_description, debit, credit)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![jid, (idx + 1) as i64, acc, ldesc, format!("{d:.2}"), format!("{c:.2}")],
        )
        .map_err(|e| format!("Akun {acc} gagal: {e}"))?;
    }
    Ok(jid)
}

pub fn list_accounts(conn: &Connection) -> Result<Vec<AccountRow>, String> {
    let mut stmt = conn
        .prepare("SELECT code, name, account_type, normal_balance, is_cash FROM accounts WHERE active = 1 ORDER BY code ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(AccountRow {
                code: r.get(0)?,
                name: r.get(1)?,
                account_type: r.get(2)?,
                normal_balance: r.get(3)?,
                is_cash: r.get::<_, i64>(4)? != 0,
            })
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    Ok(rows)
}

pub fn list_recent_journals(conn: &Connection, limit: i64) -> Result<Vec<JournalSummaryRow>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT j.journal_id, j.transaction_date, j.description, j.status,
                    COALESCE(SUM(CAST(jl.debit AS REAL)), 0)
             FROM journals j
             LEFT JOIN journal_lines jl ON jl.journal_id = j.journal_id
             GROUP BY j.journal_id
             ORDER BY j.created_at DESC
             LIMIT ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![limit], |r| {
            let total: f64 = r.get(4)?;
            Ok(JournalSummaryRow {
                journal_id: r.get(0)?,
                transaction_date: r.get(1)?,
                description: r.get(2)?,
                status: r.get(3)?,
                total_debit: format!("{total:.2}"),
            })
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    Ok(rows)
}

pub fn dashboard_summary(conn: &Connection) -> Result<DashboardSummary, String> {
    let mut cash = Decimal::ZERO;
    let mut ar = Decimal::ZERO;
    let mut ap = Decimal::ZERO;
    let mut rev = Decimal::ZERO;
    let mut exp = Decimal::ZERO;

    let mut stmt = conn
        .prepare(
            "SELECT a.code, a.account_type, a.is_cash, jl.debit, jl.credit
             FROM journal_lines jl
             JOIN journals j ON j.journal_id = jl.journal_id
             JOIN accounts a ON a.code = jl.account_code
             WHERE j.status = 'POSTED'",
        )
        .map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)? != 0,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    for row in iter.flatten() {
        let (code, acc_type, is_cash, d_str, c_str) = row;
        let d = Decimal::from_str(&d_str).unwrap_or(Decimal::ZERO);
        let c = Decimal::from_str(&c_str).unwrap_or(Decimal::ZERO);
        if is_cash {
            cash += d - c;
        }
        if code == "1100" {
            ar += d - c;
        }
        if code == "2000" {
            ap += c - d;
        }
        if acc_type == "REVENUE" {
            rev += c - d;
        }
        if acc_type == "EXPENSE" || acc_type == "COGS" {
            exp += d - c;
        }
    }

    let journal_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM journals WHERE status = 'POSTED'", [], |r| r.get(0))
        .unwrap_or(0);

    Ok(DashboardSummary {
        cash_balance: cash,
        ar_balance: ar,
        ap_balance: ap,
        revenue_total: rev,
        expense_total: exp,
        net_income: rev - exp,
        journal_count,
    })
}
