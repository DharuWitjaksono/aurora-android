use rusqlite::{Connection, Result};

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS accounts (
            code TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            account_type TEXT NOT NULL,
            normal_balance TEXT NOT NULL,
            is_cash INTEGER NOT NULL DEFAULT 0,
            active INTEGER NOT NULL DEFAULT 1
        );
        CREATE TABLE IF NOT EXISTS customers (
            customer_id TEXT PRIMARY KEY,
            code TEXT UNIQUE NOT NULL,
            name TEXT NOT NULL,
            phone TEXT DEFAULT '',
            email TEXT DEFAULT '',
            npwp TEXT DEFAULT '',
            payment_term_days INTEGER NOT NULL DEFAULT 30,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS vendors (
            vendor_id TEXT PRIMARY KEY,
            code TEXT UNIQUE NOT NULL,
            name TEXT NOT NULL,
            phone TEXT DEFAULT '',
            email TEXT DEFAULT '',
            npwp TEXT DEFAULT '',
            payment_term_days INTEGER NOT NULL DEFAULT 30,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS items (
            item_id TEXT PRIMARY KEY,
            sku TEXT UNIQUE NOT NULL,
            name TEXT NOT NULL,
            item_type TEXT NOT NULL,
            unit TEXT NOT NULL DEFAULT 'PCS',
            purchase_price TEXT NOT NULL DEFAULT '0',
            sales_price TEXT NOT NULL DEFAULT '0',
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS tax_codes (
            tax_code TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            rate_percent TEXT NOT NULL DEFAULT '0',
            tax_type TEXT NOT NULL,
            sales_account_code TEXT,
            purchase_account_code TEXT
        );
        CREATE TABLE IF NOT EXISTS documents (
            document_id TEXT PRIMARY KEY,
            file_name TEXT NOT NULL,
            stored_name TEXT NOT NULL,
            sha256 TEXT NOT NULL,
            ocr_text TEXT NOT NULL DEFAULT '',
            received_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS journals (
            journal_id TEXT PRIMARY KEY,
            transaction_date TEXT NOT NULL,
            description TEXT NOT NULL,
            source_document_id TEXT,
            status TEXT NOT NULL DEFAULT 'DRAFT',
            prepared_by TEXT NOT NULL,
            approved_by TEXT,
            posted_by TEXT,
            created_at TEXT NOT NULL,
            approved_at TEXT,
            posted_at TEXT,
            reversal_of TEXT
        );
        CREATE TABLE IF NOT EXISTS journal_lines (
            line_id INTEGER PRIMARY KEY AUTOINCREMENT,
            journal_id TEXT NOT NULL REFERENCES journals(journal_id),
            line_no INTEGER NOT NULL,
            account_code TEXT NOT NULL REFERENCES accounts(code),
            line_description TEXT DEFAULT '',
            debit TEXT NOT NULL DEFAULT '0.00',
            credit TEXT NOT NULL DEFAULT '0.00',
            UNIQUE(journal_id, line_no)
        );
        CREATE TABLE IF NOT EXISTS audit_log (
            event_id INTEGER PRIMARY KEY AUTOINCREMENT,
            event_time TEXT NOT NULL,
            actor TEXT NOT NULL,
            action TEXT NOT NULL,
            entity_type TEXT NOT NULL,
            entity_id TEXT NOT NULL,
            after_json TEXT
        );
        CREATE TABLE IF NOT EXISTS cash_bank_txns (
            txn_id TEXT PRIMARY KEY,
            txn_type TEXT NOT NULL,
            txn_date TEXT NOT NULL,
            from_account TEXT NOT NULL,
            to_account TEXT NOT NULL,
            amount TEXT NOT NULL,
            description TEXT NOT NULL,
            journal_id TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS sales_invoices (
            invoice_id TEXT PRIMARY KEY,
            invoice_no TEXT UNIQUE NOT NULL,
            customer_id TEXT NOT NULL,
            invoice_date TEXT NOT NULL,
            due_date TEXT NOT NULL,
            subtotal TEXT NOT NULL,
            tax_amount TEXT NOT NULL,
            total_amount TEXT NOT NULL,
            paid_amount TEXT NOT NULL DEFAULT '0.00',
            status TEXT NOT NULL DEFAULT 'OPEN',
            journal_id TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS sales_invoice_lines (
            line_id INTEGER PRIMARY KEY AUTOINCREMENT,
            invoice_id TEXT NOT NULL REFERENCES sales_invoices(invoice_id),
            description TEXT NOT NULL,
            qty TEXT NOT NULL,
            unit_price TEXT NOT NULL,
            tax_code TEXT NOT NULL DEFAULT 'NON_TAX',
            line_total TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS purchase_bills (
            bill_id TEXT PRIMARY KEY,
            bill_no TEXT UNIQUE NOT NULL,
            vendor_id TEXT NOT NULL,
            bill_date TEXT NOT NULL,
            due_date TEXT NOT NULL,
            subtotal TEXT NOT NULL,
            tax_amount TEXT NOT NULL,
            total_amount TEXT NOT NULL,
            paid_amount TEXT NOT NULL DEFAULT '0.00',
            status TEXT NOT NULL DEFAULT 'OPEN',
            journal_id TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS purchase_bill_lines (
            line_id INTEGER PRIMARY KEY AUTOINCREMENT,
            bill_id TEXT NOT NULL REFERENCES purchase_bills(bill_id),
            description TEXT NOT NULL,
            qty TEXT NOT NULL,
            unit_price TEXT NOT NULL,
            tax_code TEXT NOT NULL DEFAULT 'NON_TAX',
            line_total TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS company_info (
            id TEXT PRIMARY KEY DEFAULT 'DEFAULT',
            company_name TEXT NOT NULL,
            legal_form TEXT NOT NULL,
            business_field TEXT DEFAULT '',
            npwp TEXT DEFAULT '',
            base_currency TEXT NOT NULL DEFAULT 'IDR',
            fiscal_year_start_month INTEGER NOT NULL DEFAULT 1,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS app_users (
            user_id TEXT PRIMARY KEY,
            user_name TEXT UNIQUE NOT NULL,
            role TEXT NOT NULL,
            is_active INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS financial_policies (
            id TEXT PRIMARY KEY DEFAULT 'DEFAULT',
            accounting_standard TEXT NOT NULL DEFAULT 'UNSET',
            inventory_method TEXT NOT NULL DEFAULT 'UNSET',
            depreciation_method TEXT NOT NULL DEFAULT 'UNSET',
            default_ar_account TEXT NOT NULL DEFAULT '1100',
            default_ap_account TEXT NOT NULL DEFAULT '2000',
            default_sales_account TEXT NOT NULL DEFAULT '4000',
            default_inventory_account TEXT NOT NULL DEFAULT '1200',
            default_cogs_account TEXT NOT NULL DEFAULT '5000',
            default_bank_account TEXT NOT NULL DEFAULT '1010',
            prevent_negative_stock INTEGER NOT NULL DEFAULT 1,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS periods (
            period_key TEXT PRIMARY KEY,
            status TEXT NOT NULL DEFAULT 'OPEN',
            closed_by TEXT,
            closed_at TEXT
        );
        CREATE TABLE IF NOT EXISTS inventory_movements (
            move_id TEXT PRIMARY KEY,
            item_id TEXT NOT NULL,
            move_date TEXT NOT NULL,
            move_type TEXT NOT NULL,
            qty TEXT NOT NULL,
            unit_cost TEXT NOT NULL,
            total_cost TEXT NOT NULL,
            notes TEXT DEFAULT '',
            journal_id TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS fixed_assets (
            asset_id TEXT PRIMARY KEY,
            asset_code TEXT UNIQUE NOT NULL,
            name TEXT NOT NULL,
            acquisition_date TEXT NOT NULL,
            cost TEXT NOT NULL,
            residual_value TEXT NOT NULL DEFAULT '0.00',
            useful_life_months INTEGER NOT NULL,
            method TEXT NOT NULL DEFAULT 'STRAIGHT_LINE',
            accumulated_dep TEXT NOT NULL DEFAULT '0.00',
            status TEXT NOT NULL DEFAULT 'ACTIVE',
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS bank_statements (
            stmt_id TEXT PRIMARY KEY,
            bank_account_code TEXT NOT NULL,
            stmt_date TEXT NOT NULL,
            description TEXT NOT NULL,
            amount TEXT NOT NULL,
            direction TEXT NOT NULL CHECK(direction IN ('IN','OUT')),
            matched_journal_id TEXT,
            status TEXT NOT NULL DEFAULT 'UNMATCHED',
            created_at TEXT NOT NULL
        );
        ",
    )?;

    // Ensure columns exist if upgrading from Step 1 db
    for sql in [
        "ALTER TABLE journals ADD COLUMN source_document_id TEXT",
        "ALTER TABLE journals ADD COLUMN approved_by TEXT",
        "ALTER TABLE journals ADD COLUMN posted_by TEXT",
        "ALTER TABLE journals ADD COLUMN approved_at TEXT",
        "ALTER TABLE journals ADD COLUMN posted_at TEXT",
        "ALTER TABLE journals ADD COLUMN reversal_of TEXT",
        "ALTER TABLE journals ADD COLUMN entity_id TEXT NOT NULL DEFAULT 'HQ'",
        "ALTER TABLE cash_bank_txns ADD COLUMN entity_id TEXT NOT NULL DEFAULT 'HQ'",
        "ALTER TABLE sales_invoices ADD COLUMN entity_id TEXT NOT NULL DEFAULT 'HQ'",
        "ALTER TABLE purchase_bills ADD COLUMN entity_id TEXT NOT NULL DEFAULT 'HQ'",
    ] {
        let _ = conn.execute(sql, []);
    }

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS entities (
            entity_id TEXT PRIMARY KEY,
            code TEXT UNIQUE NOT NULL,
            name TEXT NOT NULL,
            entity_type TEXT NOT NULL DEFAULT 'BRANCH',
            npwp TEXT NOT NULL DEFAULT '',
            is_active INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );"
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO entities (entity_id, code, name, entity_type, npwp, is_active, created_at)
         VALUES ('HQ', 'HQ', 'Kantor Pusat', 'HEAD_OFFICE', '', 1, '2026-01-01T00:00:00Z')",
        [],
    )?;

    let default_accounts = [
        ("1000", "Kas Tunai", "ASSET", "DEBIT", 1),
        ("1010", "Bank Utama", "ASSET", "DEBIT", 1),
        ("1100", "Piutang Usaha", "ASSET", "DEBIT", 0),
        ("1200", "Persediaan Barang", "ASSET", "DEBIT", 0),
        ("1500", "Aset Tetap", "ASSET", "DEBIT", 0),
        ("1590", "Akumulasi Penyusutan", "ASSET", "CREDIT", 0),
        ("2000", "Hutang Usaha", "LIABILITY", "CREDIT", 0),
        ("2200", "PPN Keluaran", "LIABILITY", "CREDIT", 0),
        ("2210", "PPN Masukan", "ASSET", "DEBIT", 0),
        ("3000", "Modal Disetor", "EQUITY", "CREDIT", 0),
        ("3100", "Laba Ditahan", "EQUITY", "CREDIT", 0),
        ("4000", "Pendapatan Penjualan", "REVENUE", "CREDIT", 0),
        ("4100", "Pendapatan Jasa", "REVENUE", "CREDIT", 0),
        ("5000", "Harga Pokok Penjualan (HPP)", "COGS", "DEBIT", 0),
        ("6000", "Beban Gaji & Upah", "EXPENSE", "DEBIT", 0),
        ("6100", "Beban Sewa", "EXPENSE", "DEBIT", 0),
        ("6200", "Beban Listrik, Air & Internet", "EXPENSE", "DEBIT", 0),
        ("6300", "Beban Penyusutan", "EXPENSE", "DEBIT", 0),
        ("6900", "Beban Operasional Lainnya", "EXPENSE", "DEBIT", 0),
    ];

    for (code, name, acc_type, norm, is_cash) in default_accounts {
        conn.execute(
            "INSERT OR IGNORE INTO accounts (code, name, account_type, normal_balance, is_cash) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![code, name, acc_type, norm, is_cash],
        )?;
    }

    let default_taxes = [
        ("NON_TAX", "Tanpa Pajak (0%)", "0", "NONE", "", ""),
        ("PPN11", "PPN 11%", "11", "PPN", "2200", "2210"),
        ("PPN12", "PPN 12%", "12", "PPN", "2200", "2210"),
        ("PPH23_2", "PPh Pasal 23 Jasa (2%)", "2", "PPH", "2000", "2000"),
        ("PPH4_2_05", "PPh Final UMKM (0.5%)", "0.5", "PPH", "2000", "2000"),
    ];

    for (code, name, rate, ttype, s_acc, p_acc) in default_taxes {
        conn.execute(
            "INSERT OR IGNORE INTO tax_codes (tax_code, name, rate_percent, tax_type, sales_account_code, purchase_account_code) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![code, name, rate, ttype, s_acc, p_acc],
        )?;
    }

    Ok(())
}
