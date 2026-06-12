use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct EpfoTransaction {
    pub date: String,
    pub description: String,
    pub amount: f64,
    pub balance: f64,
}

pub fn parse_passbook<P: AsRef<Path>>(path: P) -> anyhow::Result<Vec<EpfoTransaction>> {
    let mut reader = csv::Reader::from_path(path)?;
    let mut transactions = Vec::new();
    for result in reader.records() {
        let record = result?;
        if record.len() < 4 { continue; }
        let date = record.get(0).unwrap_or("").trim().to_string();
        if date.is_empty() || date.eq_ignore_ascii_case("date") { continue; }
        let transaction = EpfoTransaction {
            date,
            description: record.get(1).unwrap_or("").trim().to_string(),
            amount: record.get(2).unwrap_or("0").trim().parse().unwrap_or(0.0),
            balance: record.get(3).unwrap_or("0").trim().parse().unwrap_or(0.0),
        };
        transactions.push(transaction);
    }
    Ok(transactions)
}
