use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct ZerodhaTrade {
    pub symbol: String,
    pub scrip_name: String,
    pub trade_date: String,
    pub quantity: f64,
    pub price: f64,
    pub trade_type: String, // buy, sell
    pub brokerage: f64,
}

pub fn parse_tradebook<P: AsRef<Path>>(path: P) -> anyhow::Result<Vec<ZerodhaTrade>> {
    let mut reader = csv::Reader::from_path(path)?;
    let mut trades = Vec::new();

    for result in reader.records() {
        let record = result?;

        if record.len() < 8 {
            continue;
        }

        let symbol = record.get(0).unwrap_or("").to_string();
        if symbol.is_empty() || symbol == "symbol" || symbol == "Symbol" {
            continue; // skip header
        }

        let trade = ZerodhaTrade {
            symbol: symbol.to_uppercase(),
            scrip_name: record.get(1).unwrap_or("").to_string(),
            trade_date: record.get(2).unwrap_or("").to_string(),
            quantity: record.get(3).unwrap_or("0").parse().unwrap_or(0.0),
            price: record.get(4).unwrap_or("0").parse().unwrap_or(0.0),
            trade_type: record.get(5).unwrap_or("buy").to_lowercase(),
            brokerage: record.get(7).unwrap_or("0").parse().unwrap_or(0.0),
        };

        trades.push(trade);
    }

    Ok(trades)
}
