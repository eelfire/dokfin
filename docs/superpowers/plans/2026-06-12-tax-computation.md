# Tax Computation Implementation Plan

> **For agentic workers:** Use subagent-driven-development or executing-plans to implement. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Full capital gains (FIFO), ITR estimation (old vs new regime), 80C/80D/24(b) tracking, TDS listing, and wire TDS section into CLI ledger.

**Architecture:** `src/models/tax.rs` holds all computation logic. `cli/tax.rs` is rewritten. No new tables. FY parsing utility shared.

**Tech Stack:** Rust, rusqlite, serde_json, clap.

---

### Task 1: Create tax computation model

**Files:**
- Create: `src/models/tax.rs`
- Modify: `src/models/mod.rs`

- [ ] **Step 1: Write the model file**

Create `src/models/tax.rs`:

```rust
use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CapitalGain {
    pub symbol: String,
    pub buy_date: String,
    pub sell_date: String,
    pub quantity: f64,
    pub buy_price: f64,
    pub sell_price: f64,
    pub gain: f64,
    pub holding_period_days: i64,
    pub is_long_term: bool,
}

#[derive(Debug, Serialize)]
pub struct CapitalGainsSummary {
    pub stcg_total: f64,
    pub ltcg_total: f64,
    pub ltcg_exemption: f64,
    pub ltcg_taxable: f64,
    pub stcg_tax: f64,
    pub ltcg_tax: f64,
    pub total_tax: f64,
    pub gains: Vec<CapitalGain>,
}

#[derive(Debug, Serialize)]
pub struct Deduction80c {
    pub source: String,
    pub detail: String,
    pub amount: f64,
}

#[derive(Debug, Serialize)]
pub struct ItrEstimate {
    pub fy: String,
    pub gross_income: f64,
    pub income_breakdown: Vec<IncomeSource>,
    pub deductions_80c: f64,
    pub deductions_80d: f64,
    pub deductions_80ccd1b: f64,
    pub deductions_80tta: f64,
    pub deductions_24b: f64,
    pub total_deductions: f64,
    pub taxable_old: f64,
    pub tax_old: f64,
    pub regime_old: Vec<TaxSlab>,
    pub taxable_new: f64,
    pub tax_new: f64,
    pub regime_new: Vec<TaxSlab>,
    pub recommended: String,
    pub saving: f64,
}

#[derive(Debug, Serialize)]
pub struct IncomeSource {
    pub source: String,
    pub amount: f64,
}

#[derive(Debug, Serialize)]
pub struct TaxSlab {
    pub slab: String,
    pub rate: f64,
    pub amount_in_slab: f64,
    pub tax_in_slab: f64,
}

pub fn compute_capital_gains(
    conn: &Connection,
    fy_start: &str,
    fy_end: &str,
    entity_id: Option<&str>,
) -> anyhow::Result<CapitalGainsSummary> {
    let mut stmt_sells = conn.prepare(
        "SELECT st.holding_id, st.transaction_date, st.quantity, st.price, h.symbol, h.name
         FROM stock_transactions st
         JOIN holdings h ON h.id = st.holding_id
         WHERE st.transaction_type = 'sell'
         AND st.transaction_date >= ?1 AND st.transaction_date < ?2
         ORDER BY st.transaction_date"
    )?;

    let sells: Vec<(String, String, f64, f64, Option<String>, String)> = stmt_sells
        .query_map(params![fy_start, fy_end], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, f64>(2)?,
                row.get::<_, f64>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut gains = Vec::new();
    for (holding_id, sell_date, sell_qty, sell_price, symbol, name) in &sells {
        let mut remaining = *sell_qty;
        let mut stmt_buys = conn.prepare(
            "SELECT transaction_date, quantity, price
             FROM stock_transactions
             WHERE holding_id = ?1 AND transaction_type = 'buy'
             AND transaction_date < ?2
             ORDER BY transaction_date ASC"
        )?;
        let buy_rows: Vec<(String, f64, f64)> = stmt_buys
            .query_map(params![holding_id, sell_date], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?, row.get::<_, f64>(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        for (buy_date, buy_qty, buy_price) in &buy_rows {
            if remaining <= 0.0 { break; }
            let matched_qty = remaining.min(*buy_qty);
            let buy_cost = matched_qty * buy_price;
            let sell_rev = matched_qty * sell_price;
            let gain = sell_rev - buy_cost;

            let holding_days = days_between(buy_date, sell_date);
            let is_long_term = holding_days >= 365;

            gains.push(CapitalGain {
                symbol: symbol.clone().unwrap_or_else(|| name.clone()),
                buy_date: buy_date.clone(),
                sell_date: sell_date.clone(),
                quantity: matched_qty,
                buy_price: *buy_price,
                sell_price: *sell_price,
                gain: (gain * 100.0).round() / 100.0,
                holding_period_days: holding_days,
                is_long_term,
            });

            remaining -= matched_qty;
        }
    }

    let stcg_total: f64 = gains.iter().filter(|g| !g.is_long_term).map(|g| g.gain).sum();
    let ltcg_total: f64 = gains.iter().filter(|g| g.is_long_term).map(|g| g.gain).sum();
    let ltcg_exemption = 125000.0f64;
    let ltcg_taxable = (ltcg_total - ltcg_exemption).max(0.0);
    let stcg_tax = (stcg_total * 0.15 * 100.0).round() / 100.0;
    let ltcg_tax = (ltcg_taxable * 0.10 * 100.0).round() / 100.0;
    let total_tax = stcg_tax + ltcg_tax;

    Ok(CapitalGainsSummary {
        stcg_total: (stcg_total * 100.0).round() / 100.0,
        ltcg_total: (ltcg_total * 100.0).round() / 100.0,
        ltcg_exemption,
        ltcg_taxable: (ltcg_taxable * 100.0).round() / 100.0,
        stcg_tax,
        ltcg_tax,
        total_tax,
        gains,
    })
}

fn days_between(date1: &str, date2: &str) -> i64 {
    use chrono::NaiveDate;
    let d1 = NaiveDate::parse_from_str(date1, "%Y-%m-%d").unwrap_or(NaiveDate::MIN);
    let d2 = NaiveDate::parse_from_str(date2, "%Y-%m-%d").unwrap_or(NaiveDate::MIN);
    (d2 - d1).num_days()
}

pub fn compute_80c(conn: &Connection, fy_start: &str, fy_end: &str) -> anyhow::Result<Vec<Deduction80c>> {
    let mut deductions = Vec::new();

    // PPF contributions
    let mut stmt = conn.prepare("SELECT account_no, bank_post_office, annual_contribution FROM ppf_accounts WHERE annual_contribution > 0")?;
    let rows = stmt.query_map([], |row| {
        Ok(Deduction80c {
            source: "PPF".to_string(),
            detail: format!("{} ({})", row.get::<_, String>(0)?, row.get::<_, String>(1)?),
            amount: row.get::<_, f64>(2)?,
        })
    })?;
    for r in rows { deductions.push(r?); }

    // Life insurance premiums paid in FY
    let mut stmt = conn.prepare(
        "SELECT p.policy_no, p.provider, SUM(pp.amount)
         FROM premium_payments pp
         JOIN policies p ON p.id = pp.policy_id
         WHERE p.type = 'life' AND pp.status = 'paid'
         AND pp.paid_date >= ?1 AND pp.paid_date < ?2
         GROUP BY p.id"
    )?;
    let rows = stmt.query_map(params![fy_start, fy_end], |row| {
        Ok(Deduction80c {
            source: "Life Insurance".to_string(),
            detail: format!("{} ({})", row.get::<_, String>(0)?, row.get::<_, String>(1)?),
            amount: row.get::<_, f64>(2)?,
        })
    })?;
    for r in rows { deductions.push(r?); }

    // ELSS mutual funds (holdings with type='mf' where name contains ELSS or goal is tax-saving)
    let mut stmt = conn.prepare(
        "SELECT name, avg_price * COALESCE(quantity, 1) as value
         FROM holdings WHERE type = 'mf'
         AND (LOWER(name) LIKE '%elss%' OR LOWER(name) LIKE '%tax saver%' OR LOWER(name) LIKE '%tax saving%')"
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Deduction80c {
            source: "ELSS".to_string(),
            detail: row.get::<_, String>(0)?,
            amount: row.get::<_, f64>(1)?,
        })
    })?;
    for r in rows { deductions.push(r?); }

    // NPS (holdings with type='nps')
    let mut stmt = conn.prepare("SELECT name, avg_price * COALESCE(quantity, 1) as value FROM holdings WHERE type = 'nps'")?;
    let rows = stmt.query_map([], |row| {
        Ok(Deduction80c {
            source: "NPS (80CCD)".to_string(),
            detail: row.get::<_, String>(0)?,
            amount: row.get::<_, f64>(1)?,
        })
    })?;
    for r in rows { deductions.push(r?); }

    Ok(deductions)
}

pub fn compute_80d(conn: &Connection, fy_start: &str, fy_end: &str) -> anyhow::Result<f64> {
    let total: f64 = conn.query_row(
        "SELECT COALESCE(SUM(pp.amount), 0)
         FROM premium_payments pp
         JOIN policies p ON p.id = pp.policy_id
         WHERE p.type = 'health' AND pp.status = 'paid'
         AND pp.paid_date >= ?1 AND pp.paid_date < ?2",
        params![fy_start, fy_end],
        |row| row.get(0),
    )?;
    Ok(total)
}

pub fn compute_24b(conn: &Connection, fy_start: &str, fy_end: &str) -> anyhow::Result<f64> {
    let total: f64 = conn.query_row(
        "SELECT COALESCE(SUM(lr.interest_component), 0)
         FROM loan_repayments lr
         JOIN loans l ON l.id = lr.loan_id
         WHERE l.type = 'home' AND lr.date >= ?1 AND lr.date < ?2",
        params![fy_start, fy_end],
        |row| row.get(0),
    )?;
    Ok(total)
}

pub fn compute_tds(conn: &Connection, fy_start: &str, fy_end: &str) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut stmt = conn.prepare(
        "SELECT el.tds_section, SUM(el.amount) as total, a.name as account_name, b.name as book_name,
                b.id as book_id, e.date
         FROM entry_lines el
         JOIN accounts a ON a.id = el.account_id
         JOIN entries e ON e.id = el.entry_id
         JOIN books b ON b.id = e.book_id
         WHERE el.tds_section IS NOT NULL AND el.tds_section != ''
         AND e.date >= ?1 AND e.date < ?2
         GROUP BY el.tds_section, a.id
         ORDER BY el.tds_section"
    )?;

    let rows = stmt.query_map(params![fy_start, fy_end], |row| {
        Ok(serde_json::json!({
            "tds_section": row.get::<_, String>(0)?,
            "total": row.get::<_, f64>(1)?,
            "account_name": row.get::<_, String>(2)?,
            "book_name": row.get::<_, String>(3)?,
            "book_id": row.get::<_, String>(4)?,
            "last_date": row.get::<_, Option<String>>(5)?,
        }))
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn compute_itr(
    conn: &Connection,
    fy: &str,
    fy_start: &str,
    fy_end: &str,
    entity_id: Option<&str>,
) -> anyhow::Result<ItrEstimate> {
    let cg = compute_capital_gains(conn, fy_start, fy_end, entity_id)?;

    // Gross income from ledger (income-type accounts with credit balances)
    let mut income_breakdown = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT a.name, COALESCE(SUM(CASE WHEN el.side='credit' THEN el.amount ELSE -el.amount END), 0) as balance
         FROM accounts a
         LEFT JOIN entry_lines el ON el.account_id = a.id
         LEFT JOIN entries e ON el.entry_id = e.id
         WHERE a.type = 'income' AND e.date >= ?1 AND e.date < ?2
         GROUP BY a.id, a.name ORDER BY balance DESC"
    )?;
    let rows = stmt.query_map(params![fy_start, fy_end], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
    })?;

    for r in rows {
        let (name, amount) = r?;
        if amount.abs() > 0.0 {
            income_breakdown.push(IncomeSource { source: name, amount });
        }
    }

    let gross_income: f64 = income_breakdown.iter().map(|s| s.amount).sum::<f64>() + cg.stcg_total + cg.ltcg_total;

    let deductions_80c_list = compute_80c(conn, fy_start, fy_end)?;
    let deductions_80c: f64 = deductions_80c_list.iter().map(|d| d.amount).sum::<f64>().min(150000.0);
    let deductions_80d = compute_80d(conn, fy_start, fy_end)?.min(75000.0);
    let deductions_80tta = 10000.0f64; // default savings interest deduction
    let deductions_24b = compute_24b(conn, fy_start, fy_end)?.min(200000.0);
    let deductions_80ccd1b = 0.0; // extra NPS deduction

    let total_deductions = deductions_80c + deductions_80d + deductions_80tta + deductions_24b + deductions_80ccd1b;

    // Old Regime
    let taxable_old = (gross_income - total_deductions).max(0.0);
    let tax_old = compute_old_regime_tax(taxable_old);
    let regime_old = compute_old_regime_slabs(taxable_old);

    // New Regime (no deductions)
    let taxable_new = gross_income.max(0.0);
    let tax_new = compute_new_regime_tax(taxable_new);
    let regime_new = compute_new_regime_slabs(taxable_new);

    let (recommended, saving) = if tax_old <= tax_new {
        ("Old Regime".to_string(), (tax_new - tax_old).max(0.0))
    } else {
        ("New Regime".to_string(), (tax_old - tax_new).max(0.0))
    };

    Ok(ItrEstimate {
        fy: fy.to_string(),
        gross_income: (gross_income * 100.0).round() / 100.0,
        income_breakdown,
        deductions_80c: (deductions_80c * 100.0).round() / 100.0,
        deductions_80d: (deductions_80d * 100.0).round() / 100.0,
        deductions_80ccd1b,
        deductions_80tta,
        deductions_24b: (deductions_24b * 100.0).round() / 100.0,
        total_deductions: (total_deductions * 100.0).round() / 100.0,
        taxable_old: (taxable_old * 100.0).round() / 100.0,
        tax_old: (tax_old * 100.0).round() / 100.0,
        regime_old,
        taxable_new: (taxable_new * 100.0).round() / 100.0,
        tax_new: (tax_new * 100.0).round() / 100.0,
        regime_new,
        recommended,
        saving: (saving * 100.0).round() / 100.0,
    })
}

fn compute_old_regime_tax(taxable: f64) -> f64 {
    let mut remaining = taxable;
    let mut tax = 0.0;
    let slabs = [(250000.0, 0.05), (250000.0, 0.20)]; // 2.5-5L at 5%, 5-10L at 20%
    let top_rate = 0.30; // >10L at 30%
    let mut threshold = 250000.0;

    for (_width, rate) in &slabs {
        let in_slab = remaining.min(250000.0);
        tax += in_slab * rate;
        remaining -= in_slab;
        if remaining <= 0.0 { break; }
    }
    if remaining > 0.0 {
        tax += remaining * top_rate;
    }
    (tax * 1.04 * 100.0).round() / 100.0 // 4% cess
}

fn compute_new_regime_tax(taxable: f64) -> f64 {
    let mut remaining = taxable;
    let mut tax = 0.0;
    let slabs = [(300000.0, 0.0), (400000.0, 0.05), (300000.0, 0.10), (200000.0, 0.15), (300000.0, 0.20)];
    let top_rate = 0.30;

    tax += remaining.min(300000.0) * 0.0;
    remaining = (remaining - 300000.0).max(0.0);

    for (width, rate) in &slabs[1..] {
        let in_slab = remaining.min(*width);
        tax += in_slab * rate;
        remaining -= in_slab;
        if remaining <= 0.0 { break; }
    }
    if remaining > 0.0 {
        tax += remaining * top_rate;
    }
    (tax * 1.04 * 100.0).round() / 100.0
}

fn compute_old_regime_slabs(taxable: f64) -> Vec<TaxSlab> {
    let slabs_def = [
        ("0 - 2,50,000", 0.0, 250000.0),
        ("2,50,000 - 5,00,000", 0.05, 250000.0),
        ("5,00,000 - 10,00,000", 0.20, 500000.0),
        ("Above 10,00,000", 0.30, f64::MAX),
    ];
    compute_slabs(taxable, &slabs_def)
}

fn compute_new_regime_slabs(taxable: f64) -> Vec<TaxSlab> {
    let slabs_def = [
        ("0 - 3,00,000", 0.0, 300000.0),
        ("3,00,000 - 7,00,000", 0.05, 400000.0),
        ("7,00,000 - 10,00,000", 0.10, 300000.0),
        ("10,00,000 - 12,00,000", 0.15, 200000.0),
        ("12,00,000 - 15,00,000", 0.20, 300000.0),
        ("Above 15,00,000", 0.30, f64::MAX),
    ];
    compute_slabs(taxable, &slabs_def)
}

fn compute_slabs(taxable: f64, slabs_def: &[(&str, f64, f64)]) -> Vec<TaxSlab> {
    let mut result = Vec::new();
    let mut remaining = taxable;
    for (label, rate, width) in slabs_def {
        let in_slab = remaining.min(*width);
        result.push(TaxSlab {
            slab: label.to_string(),
            rate: *rate,
            amount_in_slab: (in_slab * 100.0).round() / 100.0,
            tax_in_slab: (in_slab * rate * 100.0).round() / 100.0,
        });
        remaining -= in_slab;
    }
    result
}

pub fn parse_fy(fy: &str) -> anyhow::Result<(String, String)> {
    let parts: Vec<&str> = fy.split('-').collect();
    if parts.len() != 2 {
        anyhow::bail!("Invalid FY format. Use YYYY-YY, e.g. 2024-25");
    }
    let start_year: i32 = parts[0].parse()?;
    let end_year: i32 = 2000 + &end_year_str[..2].parse::<i32>()?;
    let fy_start = format!("{}-04-01", start_year);
    let fy_end = format!("{}-04-01", start_year + 1);
    Ok((fy_start, fy_end))
}

fn end_year_str(s: &str) -> anyhow::Result<&str> {
    Ok(s)
}
```

Wait — the `parse_fy` function has a bug with dynamic `end_year_str`. Fix:

```rust
pub fn parse_fy(fy: &str) -> anyhow::Result<(String, String)> {
    let parts: Vec<&str> = fy.split('-').collect();
    if parts.len() != 2 {
        anyhow::bail!("Invalid FY format. Use YYYY-YY, e.g. 2024-25");
    }
    let start_year: i32 = parts[0].parse()?;
    let end_short: i32 = parts[1].parse()?;
    let end_year = 2000 + end_short;
    let fy_start = format!("{}-04-01", start_year);
    let fy_end = format!("{}-04-01", end_year + 1);
    Ok((fy_start, fy_end))
}
```

- [ ] **Step 2: Register model module**

In `src/models/mod.rs`, add `pub mod tax;`.

- [ ] **Step 3: Verify compilation**

Run: `cargo check`
Expected: SUCCESS

- [ ] **Step 4: Commit**

```bash
git add src/models/tax.rs src/models/mod.rs
git commit -m "feat(tax): add tax computation model with FIFO, ITR estimation, deductions"
```

---

### Task 2: Rewrite CLI tax.rs with real commands

**Files:**
- Rewrite: `src/cli/tax.rs`

- [ ] **Step 1: Rewrite the file**

Replace `src/cli/tax.rs` entirely:

```rust
use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use crate::models;

#[derive(Args)]
pub struct TaxCmd {
    #[command(subcommand)]
    pub subcommand: TaxSubCmd,
}

#[derive(Subcommand)]
pub enum TaxSubCmd {
    #[command(about = "Capital gains summary with FIFO calculation")]
    CapitalGains(CapitalGainsArgs),

    #[command(about = "ITR estimation (old vs new regime)")]
    Itr(ItrCmd),

    #[command(about = "Check 80C deduction usage")]
    Check80c(Check80cArgs),

    #[command(about = "Check 80D health insurance deduction")]
    Check80d(Check80dArgs),

    #[command(about = "List TDS deductions by section")]
    Tds(TdsArgs),
}

#[derive(Args)]
pub struct CapitalGainsArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

#[derive(Args)]
pub struct ItrCmd {
    #[command(subcommand)]
    pub subcommand: ItrSubCmd,
}

#[derive(Subcommand)]
pub enum ItrSubCmd {
    #[command(about = "Estimate tax under old and new regime")]
    Estimate(ItrEstimateArgs),
}

#[derive(Args)]
pub struct ItrEstimateArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

#[derive(Args)]
pub struct Check80cArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

#[derive(Args)]
pub struct Check80dArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

#[derive(Args)]
pub struct TdsArgs {
    #[arg(long, default_value = "2024-25")]
    pub fy: String,
}

pub fn run(cmd: TaxSubCmd, format: &OutputFormat, conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        TaxSubCmd::CapitalGains(args) => {
            let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
            let summary = models::tax::compute_capital_gains(conn, &fy_start, &fy_end, None)?;
            format.write_raw_json(&mut stdout, &serde_json::to_value(&summary)?)?;
        }
        TaxSubCmd::Itr(itr_cmd) => match itr_cmd.subcommand {
            ItrSubCmd::Estimate(args) => {
                let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
                let estimate = models::tax::compute_itr(conn, &args.fy, &fy_start, &fy_end, None)?;
                format.write_raw_json(&mut stdout, &serde_json::to_value(&estimate)?)?;
            }
        },
        TaxSubCmd::Check80c(args) => {
            let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
            let deductions = models::tax::compute_80c(conn, &fy_start, &fy_end)?;
            let total: f64 = deductions.iter().map(|d| d.amount).sum();
            let limit = 150000.0;
            let result = serde_json::json!({
                "fy": args.fy,
                "deductions": deductions,
                "used": { "total": total.min(limit) },
                "remaining": (limit - total).max(0.0),
                "limit": limit,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        TaxSubCmd::Check80d(args) => {
            let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
            let total = models::tax::compute_80d(conn, &fy_start, &fy_end)?;
            let result = serde_json::json!({
                "fy": args.fy,
                "deduction_80d": total,
            });
            format.write_raw_json(&mut stdout, &result)?;
        }
        TaxSubCmd::Tds(args) => {
            let (fy_start, fy_end) = models::tax::parse_fy(&args.fy)?;
            let tds_list = models::tax::compute_tds(conn, &fy_start, &fy_end)?;
            let result = serde_json::json!({ "tds_entries": tds_list });
            format.write_raw_json(&mut stdout, &result)?;
        }
    }
    Ok(())
}
```

- [ ] **Step 2: Wire TDS section into ledger CLI parser**

In `src/cli/ledger.rs`, find `parse_entry_lines()` and modify to support an optional TDS segment. The current format is `account_id:D:amount`. Extend to `account_id:D:amount[:tds_section]`:

Find the parsing section in `parse_entry_lines`:

```rust
let side = match parts[1].to_lowercase().as_str() {
    "d" | "debit" | "dr" => journal::Side::Debit,
    "c" | "credit" | "cr" => journal::Side::Credit,
    _ => return Err(DokfinError::InvalidInput(...).into()),
};
let amount: f64 = parts[2].parse()
    .map_err(|_| DokfinError::InvalidInput(...))?;

result.push(journal::JournalLine {
    account_id,
    amount,
    side,
    tds_section: None,
    linked_transaction_id: None,
});
```

Change to:

```rust
let tds_section = if parts.len() > 3 && !parts[3].is_empty() {
    Some(parts[3].to_string())
} else {
    None
};
result.push(journal::JournalLine {
    account_id,
    amount,
    side,
    tds_section,
    linked_transaction_id: None,
});
```

- [ ] **Step 3: Verify compilation**

Run: `cargo check`
Expected: SUCCESS

- [ ] **Step 4: Commit**

```bash
git add src/cli/tax.rs src/cli/ledger.rs
git commit -m "feat(tax): rewrite tax CLI with real computations, wire TDS section to ledger parser"
```

---

### Task 3: Integration tests

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write tests**

Append to `tests/integration/mod.rs`:

```rust
// ===== Tax Tests =====

#[test]
fn test_tax_capital_gains_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "capital-gains", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["stcg_total"].as_f64().unwrap(), 0.0);
    assert_eq!(result["ltcg_total"].as_f64().unwrap(), 0.0);
    assert!(result["gains"].as_array().unwrap().is_empty());
}

#[test]
fn test_tax_capital_gains_fifo() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();

    // Create holding
    conn.execute("INSERT INTO holdings (id, entity_id, type, symbol, name, quantity, avg_price)
        VALUES ('hold-infy', NULL, 'stock', 'INFY', 'Infosys', 100.0, 1500.0)", []).unwrap();
    // Buy: 100 shares at ₹1500 on 2023-01-01
    conn.execute("INSERT INTO stock_transactions (holding_id, transaction_type, quantity, price, transaction_date)
        VALUES ('hold-infy', 'buy', 100.0, 1500.0, '2023-01-01')", []).unwrap();
    // Sell: 50 shares at ₹2000 on 2025-06-01 (LTCG, >1yr)
    conn.execute("INSERT INTO stock_transactions (holding_id, transaction_type, quantity, price, transaction_date)
        VALUES ('hold-infy', 'sell', 50.0, 2000.0, '2025-06-01')", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "capital-gains", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["gains"].as_array().unwrap().len(), 1);
    assert_eq!(result["ltcg_total"].as_f64().unwrap(), 25000.0); // (2000-1500)*50
    assert!(result["gains"][0]["is_long_term"].as_bool().unwrap());
}

#[test]
fn test_tax_check80c_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "check80c", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["limit"].as_f64().unwrap(), 150000.0);
}

#[test]
fn test_tax_check80c_with_ppf() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute("INSERT INTO ppf_accounts (id, entity_id, account_no, bank_post_office, opened_date, maturity_date, extended_count, extension_type, current_balance, annual_contribution)
        VALUES ('ppf-t1', NULL, 'PPF001', 'SBI', '2020-01-01', '2035-01-01', 0, 'none', 75000.0, 150000.0)", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "check80c", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["used"]["total"].as_f64().unwrap(), 150000.0);
}

#[test]
fn test_tax_itr_estimate_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "itr", "estimate", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["gross_income"].as_f64().unwrap(), 0.0);
    assert!(result["recommended"].as_str().unwrap().contains("Regime"));
}

#[test]
fn test_tax_tds_list_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "tds", "list", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(result["tds_entries"].as_array().unwrap().is_empty());
}

#[test]
fn test_tax_tds_list_with_data() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();

    // Setup book + accounts
    conn.execute("INSERT INTO books (id, name, entity_id) VALUES ('b1', 'TestBook', NULL)", []).unwrap();
    conn.execute("INSERT INTO accounts (id, book_id, name, type) VALUES ('acc-bank', 'b1', 'Bank', 'asset')", []).unwrap();
    conn.execute("INSERT INTO accounts (id, book_id, name, type) VALUES ('acc-tds', 'b1', 'TDS Receivable', 'asset')", []).unwrap();
    conn.execute("INSERT INTO accounts (id, book_id, name, type) VALUES ('acc-income', 'b1', 'Interest Income', 'income')", []).unwrap();

    // Entry: TDS on interest
    conn.execute("INSERT INTO entries (id, book_id, date, narration) VALUES (1, 'b1', '2025-01-15', 'Interest with TDS')", []).unwrap();
    conn.execute("INSERT INTO entry_lines (entry_id, account_id, amount, side, tds_section) VALUES (1, 'acc-bank', 9000.0, 'debit', NULL)", []).unwrap();
    conn.execute("INSERT INTO entry_lines (entry_id, account_id, amount, side, tds_section) VALUES (1, 'acc-tds', 1000.0, 'debit', '194A')", []).unwrap();
    conn.execute("INSERT INTO entry_lines (entry_id, account_id, amount, side, tds_section) VALUES (1, 'acc-income', 10000.0, 'credit', NULL)", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "tds", "list", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let entries = result["tds_entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["tds_section"], "194A");
    assert_eq!(entries[0]["total"].as_f64().unwrap(), 1000.0);
}
```

- [ ] **Step 2: Run tax tests**

Run: `cargo test --test integration test_tax`
Expected: All PASS (7 tests)

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(tax): add integration tests for capital gains, ITR, 80C/80D, TDS"
```

---

### Task 4: Full suite + dogfood QA

- [ ] **Step 1: Run full test suite**

Run: `cargo test`
Expected: All PASS

- [ ] **Step 2: Dogfood QA**

```bash
# Capital gains (should be empty on fresh DB)
cargo run -- tax capital-gains --fy 2024-25 --format json

# ITR estimate on fresh DB
cargo run -- tax itr estimate --fy 2024-25 --format json

# 80C check
cargo run -- tax check80c --fy 2024-25 --format json

# 80D check
cargo run -- tax check80d --fy 2024-25 --format json

# TDS list
cargo run -- tax tds list --fy 2024-25 --format json

# Verify ledger TDS wiring works
rm -f ~/.dokfin/dokfin.db
cargo run -- config init --force
cargo run -- ledger book create --id b1 --name "Test"
cargo run -- ledger account create --id bank --book b1 --name Bank --type asset
cargo run -- ledger account create --id tds-rec --book b1 --name "TDS:Receivable" --type asset
cargo run -- ledger account create --id interest --book b1 --name "Interest:FD" --type income
# The extended format with tds_section:
# TODO: verify ledger parser supports account_id:D:amount:tds_section
```

- [ ] **Step 3: Fix any issues, commit**

```bash
git add -A && git commit -m "chore: finalize tax computation with QA verification"
```
