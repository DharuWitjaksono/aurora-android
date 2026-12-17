use aurora_core::{accounting, open_database, subledgers};
use chrono::Local;
use rust_decimal::Decimal;
use slint::{ModelRc, SharedString, VecModel};
use std::path::PathBuf;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

slint::include_modules!();

fn format_rp(d: Decimal) -> String {
    let val = d.round_dp(0).to_string();
    let (neg, digits) = if let Some(rest) = val.strip_prefix('-') {
        (true, rest)
    } else {
        (false, val.as_str())
    };
    let mut rev = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            rev.push('.');
        }
        rev.push(ch);
    }
    let out: String = rev.chars().rev().collect();
    if neg {
        format!("-Rp {out}")
    } else {
        format!("Rp {out}")
    }
}

fn sync_ui(ui: &MainWindow, conn: &aurora_core::Connection) {
    if let Ok(s) = accounting::dashboard_summary(conn) {
        ui.set_cash_balance(SharedString::from(format_rp(s.cash_balance)));
        ui.set_ar_balance(SharedString::from(format_rp(s.ar_balance)));
        ui.set_ap_balance(SharedString::from(format_rp(s.ap_balance)));
        ui.set_net_income(SharedString::from(format_rp(s.net_income)));
        ui.set_journal_count(s.journal_count as i32);
    }
    if let Ok(rows) = accounting::list_recent_journals(conn, 15) {
        let model: Vec<JournalItem> = rows
            .into_iter()
            .map(|r| {
                let d = Decimal::from_str(&r.total_debit).unwrap_or(Decimal::ZERO);
                JournalItem {
                    id: r.journal_id.into(),
                    date: r.transaction_date.into(),
                    desc: r.description.into(),
                    amount: format_rp(d).into(),
                }
            })
            .collect();
        ui.set_journals(ModelRc::from(Rc::new(VecModel::from(model))));
    }
}

pub fn run_app(db_path: PathBuf) -> Result<(), slint::PlatformError> {
    let conn = open_database(&db_path).expect("Gagal membuka SQLite AURORA Android");
    let state = Arc::new(Mutex::new(conn));
    let ui = MainWindow::new()?;

    {
        let conn = state.lock().unwrap();
        sync_ui(&ui, &conn);
    }

    ui.set_input_date(SharedString::from(Local::now().format("%Y-%m-%d").to_string()));

    {
        let ui_handle = ui.as_weak();
        let st = Arc::clone(&state);
        ui.on_refresh_data(move || {
            if let Some(ui) = ui_handle.upgrade() {
                let conn = st.lock().unwrap();
                sync_ui(&ui, &conn);
                ui.set_status_msg("Data diperbarui".into());
            }
        });
    }

    {
        let ui_handle = ui.as_weak();
        let st = Arc::clone(&state);
        ui.on_submit_journal(move |date, desc, amt_str, debit_acc, credit_acc| {
            if let Some(ui) = ui_handle.upgrade() {
                let amt = match Decimal::from_str(amt_str.trim()) {
                    Ok(v) if v > Decimal::ZERO => v,
                    _ => {
                        ui.set_status_msg("Nominal tidak valid".into());
                        return;
                    }
                };
                let label = if desc.trim().is_empty() {
                    "Jurnal Mobile".to_string()
                } else {
                    desc.trim().to_string()
                };
                let lines = vec![
                    (debit_acc.trim().to_string(), label.clone(), amt, Decimal::ZERO),
                    (credit_acc.trim().to_string(), label.clone(), Decimal::ZERO, amt),
                ];
                let conn = st.lock().unwrap();
                match accounting::post_balanced(&conn, date.trim(), &label, "android", lines) {
                    Ok(jid) => {
                        sync_ui(&ui, &conn);
                        ui.set_input_desc("".into());
                        ui.set_input_amount("".into());
                        ui.set_status_msg(SharedString::from(format!("Posted: {jid}")));
                    }
                    Err(e) => ui.set_status_msg(SharedString::from(e)),
                }
            }
        });
    }

    {
        let ui_handle = ui.as_weak();
        let st = Arc::clone(&state);
        ui.on_quick_receipt(move |desc, amt_str| {
            if let Some(ui) = ui_handle.upgrade() {
                let today = Local::now().format("%Y-%m-%d").to_string();
                let label = if desc.trim().is_empty() {
                    "Penerimaan Kas/Bank".to_string()
                } else {
                    desc.trim().to_string()
                };
                let conn = st.lock().unwrap();
                match subledgers::record_cash_bank(
                    &conn,
                    "RECEIPT",
                    &today,
                    "4000",
                    "1010",
                    amt_str.trim(),
                    &label,
                    "android",
                    "HQ",
                ) {
                    Ok(tid) => {
                        sync_ui(&ui, &conn);
                        ui.set_input_desc("".into());
                        ui.set_input_amount("".into());
                        ui.set_status_msg(SharedString::from(format!("Tercatat: {tid}")));
                    }
                    Err(e) => ui.set_status_msg(SharedString::from(e)),
                }
            }
        });
    }

    ui.run()
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let data_dir = app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp"));
    slint::android::init(app).expect("Gagal init Slint Android backend");
    run_app(data_dir.join("aurora_accounting.db")).expect("Gagal menjalankan AURORA Android");
}
