use rusqlite::Connection;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct LoanInfo {
    pub id: String,
    pub entity_id: Option<String>,
    #[serde(rename = "type")]
    pub loan_type: String,
    pub lender: String,
    pub principal: f64,
    pub rate_pa: f64,
    pub tenure_months: i64,
    pub start_date: String,
    pub emi: Option<f64>,
    pub remaining_principal: Option<f64>,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct LoanScheduleRow {
    pub month: i64,
    pub opening: f64,
    pub emi: f64,
    pub interest: f64,
    pub principal: f64,
    pub closing: f64,
}

pub fn list_all(conn: &Connection) -> anyhow::Result<Vec<LoanInfo>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_id, type, lender, principal, rate_pa, tenure_months, start_date, emi, \
         remaining_principal, status FROM loans ORDER BY status, start_date DESC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(LoanInfo {
            id: row.get(0)?,
            entity_id: row.get(1)?,
            loan_type: row.get(2)?,
            lender: row.get(3)?,
            principal: row.get(4)?,
            rate_pa: row.get(5)?,
            tenure_months: row.get(6)?,
            start_date: row.get(7)?,
            emi: row.get(8)?,
            remaining_principal: row.get(9)?,
            status: row.get(10)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn generate_schedule(principal: f64, rate_pa: f64, emi: f64) -> Vec<LoanScheduleRow> {
    let monthly_rate = rate_pa / 12.0 / 100.0;

    let mut schedule = Vec::new();
    let mut balance = principal;
    let mut month: i64 = 0;

    while balance > 0.0 && month < 1200 {
        month += 1;
        let interest = balance * monthly_rate;
        let principal_part = if emi > interest {
            (emi - interest).min(balance)
        } else {
            balance
        };
        let opening = balance;
        balance -= principal_part;
        if balance < 0.0 {
            balance = 0.0;
        }

        schedule.push(LoanScheduleRow {
            month,
            opening,
            emi,
            interest,
            principal: principal_part,
            closing: balance,
        });
    }

    schedule
}
