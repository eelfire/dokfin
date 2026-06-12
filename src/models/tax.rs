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

pub fn parse_fy(fy: &str) -> anyhow::Result<(String, String)> {
    let parts: Vec<&str> = fy.split('-').collect();
    if parts.len() != 2 {
        anyhow::bail!("Invalid FY format. Use YYYY-YY, e.g. 2024-25");
    }
    let start_year: i32 = parts[0].parse()?;
    let fy_start = format!("{}-04-01", start_year);
    let fy_end = format!("{}-04-01", start_year + 1);
    Ok((fy_start, fy_end))
}

fn days_between(date1: &str, date2: &str) -> i64 {
    use chrono::NaiveDate;
    let d1 = NaiveDate::parse_from_str(date1, "%Y-%m-%d").unwrap_or(NaiveDate::MIN);
    let d2 = NaiveDate::parse_from_str(date2, "%Y-%m-%d").unwrap_or(NaiveDate::MIN);
    (d2 - d1).num_days()
}

pub fn compute_capital_gains(
    conn: &Connection,
    fy_start: &str,
    fy_end: &str,
    _entity_id: Option<&str>,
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

pub fn compute_80c(conn: &Connection, fy_start: &str, fy_end: &str) -> anyhow::Result<Vec<Deduction80c>> {
    let mut deductions = Vec::new();

    let mut stmt = conn.prepare("SELECT account_no, bank_post_office, annual_contribution FROM ppf_accounts WHERE annual_contribution > 0")?;
    let rows = stmt.query_map([], |row| {
        Ok(Deduction80c {
            source: "PPF".to_string(),
            detail: format!("{} ({})", row.get::<_, String>(0)?, row.get::<_, String>(1)?),
            amount: row.get::<_, f64>(2)?,
        })
    })?;
    for r in rows { deductions.push(r?); }

    let mut stmt = conn.prepare(
        "SELECT p.policy_no, p.provider, COALESCE(SUM(pp.amount), 0)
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
                b.id as book_id, MAX(e.date)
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

    let deductions_80c: f64 = compute_80c(conn, fy_start, fy_end)?
        .iter().map(|d| d.amount).sum::<f64>().min(150000.0);
    let deductions_80d = compute_80d(conn, fy_start, fy_end)?.min(75000.0);
    let deductions_80tta = 10000.0f64;
    let deductions_24b = compute_24b(conn, fy_start, fy_end)?.min(200000.0);
    let deductions_80ccd1b = 0.0f64;

    let total_deductions = deductions_80c + deductions_80d + deductions_80tta + deductions_24b + deductions_80ccd1b;

    let taxable_old = (gross_income - total_deductions).max(0.0);
    let tax_old = compute_old_regime_tax(taxable_old);
    let regime_old = compute_old_regime_slabs(taxable_old);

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

    let in_slab = remaining.min(250000.0);
    remaining -= in_slab;

    let in_slab = remaining.min(250000.0);
    tax += in_slab * 0.05;
    remaining -= in_slab;

    if remaining > 0.0 {
        let in_slab = remaining.min(500000.0);
        tax += in_slab * 0.20;
        remaining -= in_slab;
    }
    if remaining > 0.0 {
        tax += remaining * 0.30;
    }

    (tax * 1.04 * 100.0).round() / 100.0
}

fn compute_new_regime_tax(taxable: f64) -> f64 {
    let mut remaining = taxable;
    let mut tax = 0.0;

    remaining = (remaining - 300000.0).max(0.0);

    let in_slab = remaining.min(400000.0);
    tax += in_slab * 0.05;
    remaining -= in_slab;

    if remaining > 0.0 {
        let in_slab = remaining.min(300000.0);
        tax += in_slab * 0.10;
        remaining -= in_slab;
    }
    if remaining > 0.0 {
        let in_slab = remaining.min(200000.0);
        tax += in_slab * 0.15;
        remaining -= in_slab;
    }
    if remaining > 0.0 {
        let in_slab = remaining.min(300000.0);
        tax += in_slab * 0.20;
        remaining -= in_slab;
    }
    if remaining > 0.0 {
        tax += remaining * 0.30;
    }

    (tax * 1.04 * 100.0).round() / 100.0
}

fn compute_old_regime_slabs(taxable: f64) -> Vec<TaxSlab> {
    compute_slabs(taxable, &[
        ("0 - 2,50,000", 0.0, 250000.0),
        ("2,50,000 - 5,00,000", 0.05, 250000.0),
        ("5,00,000 - 10,00,000", 0.20, 500000.0),
        ("Above 10,00,000", 0.30, f64::MAX),
    ])
}

fn compute_new_regime_slabs(taxable: f64) -> Vec<TaxSlab> {
    compute_slabs(taxable, &[
        ("0 - 3,00,000", 0.0, 300000.0),
        ("3,00,000 - 7,00,000", 0.05, 400000.0),
        ("7,00,000 - 10,00,000", 0.10, 300000.0),
        ("10,00,000 - 12,00,000", 0.15, 200000.0),
        ("12,00,000 - 15,00,000", 0.20, 300000.0),
        ("Above 15,00,000", 0.30, f64::MAX),
    ])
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
