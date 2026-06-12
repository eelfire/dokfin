use rusqlite::{Connection, params};

fn query_global<T, F>(
    conn: &Connection,
    base_sql: &str,
    entity_id: &Option<String>,
    entity_col: &str,
    bind_params: &[&dyn rusqlite::types::ToSql],
    map_fn: F,
) -> anyhow::Result<Vec<T>>
where
    F: Fn(&rusqlite::Row) -> rusqlite::Result<T>,
{
    if let Some(ref eid) = entity_id {
        let sql = format!("{} AND {} = ?", base_sql, entity_col);
        let mut stmt = conn.prepare(&sql)?;
        let mut all_params: Vec<&dyn rusqlite::types::ToSql> = bind_params.to_vec();
        all_params.push(eid);
        let rows = stmt.query_map(rusqlite::params_from_iter(all_params), map_fn)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    } else {
        let mut stmt = conn.prepare(base_sql)?;
        let rows = if bind_params.is_empty() {
            stmt.query_map([], map_fn)?
        } else {
            stmt.query_map(rusqlite::params_from_iter(bind_params.iter().copied()), map_fn)?
        };
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}

pub fn calculate(conn: &Connection, book_id: Option<&str>, _date: Option<&str>) -> anyhow::Result<serde_json::Value> {
    let gold_rate: f64 = 7300.0; // current market rate for 22K per gram

    let entity_id: Option<String> = if let Some(bid) = book_id {
        conn.query_row(
            "SELECT entity_id FROM books WHERE id = ?1",
            params![bid],
            |row| row.get::<_, Option<String>>(0),
        ).ok().flatten()
    } else {
        None
    };

    let mut assets = Vec::new();
    let mut liabilities = Vec::new();

    // Assets from books
    let book_list: Vec<String> = if let Some(bid) = book_id {
        vec![bid.to_string()]
    } else {
        conn.prepare("SELECT id FROM books")?
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?
    };

    for book in &book_list {
        let mut stmt = conn.prepare(
            "SELECT a.id, a.name, a.type, \
             COALESCE(SUM(CASE WHEN el.side = 'debit' THEN el.amount ELSE -el.amount END), 0) as balance
             FROM accounts a
             LEFT JOIN entry_lines el ON el.account_id = a.id
             LEFT JOIN entries e ON el.entry_id = e.id
             WHERE a.book_id = ?1 AND a.type IN ('asset','liability')
             GROUP BY a.id, a.name, a.type",
        )?;

        let rows = stmt.query_map(params![book.as_str()], |row| {
            let atype: String = row.get(2)?;
            let raw_balance: f64 = row.get(3)?;
            let balance = if atype == "liability" { -raw_balance } else { raw_balance };

            Ok(serde_json::json!({
                "account_id": row.get::<_, String>(0)?,
                "name": row.get::<_, String>(1)?,
                "type": atype,
                "balance": balance,
                "book_id": book.clone(),
            }))
        })?;

        for row in rows {
            let row = row?;
            let is_asset = row["type"] != "liability" || row["balance"].as_f64().unwrap_or(0.0) < 0.0;
            if is_asset {
                assets.push(row);
            } else {
                liabilities.push(row);
            }
        }
    }

    // Gold holdings value
    let gold_items: Vec<serde_json::Value> = query_global(
        conn,
        "SELECT description, grams, purity, owner_entity_id FROM gold_holdings WHERE pledged = 0",
        &entity_id,
        "owner_entity_id",
        &[],
        |row| {
            let grams: f64 = row.get(1)?;
            let purity: String = row.get(2)?;
            let rate = if purity == "24K" { gold_rate * 24.0 / 22.0 } else { gold_rate };
            Ok(serde_json::json!({
                "description": row.get::<_, Option<String>>(0)?,
                "grams": grams,
                "purity": purity,
                "value": grams * rate,
                "owner": row.get::<_, Option<String>>(3)?,
            }))
        },
    )?;

    let mut total_gold_value = 0.0;
    for item in &gold_items {
        total_gold_value += item["value"].as_f64().unwrap_or(0.0);
    }

    // Properties
    let properties: Vec<serde_json::Value> = query_global(
        conn,
        "SELECT name, current_value FROM properties",
        &entity_id,
        "entity_id",
        &[],
        |row| {
            Ok(serde_json::json!({
                "name": row.get::<_, String>(0)?,
                "value": row.get::<_, Option<f64>>(1)?,
            }))
        },
    )?;

    // FDs from holdings (avg_price is the deposit amount, quantity=1.0 per FD unit)
    let fds: Vec<serde_json::Value> = query_global(
        conn,
        "SELECT name, avg_price FROM holdings WHERE type = 'fd'",
        &entity_id,
        "entity_id",
        &[],
        |row| {
            Ok(serde_json::json!({
                "name": row.get::<_, String>(0)?,
                "value": row.get::<_, f64>(1)?,
            }))
        },
    )?;

    // Stocks
    let stocks: Vec<serde_json::Value> = query_global(
        conn,
        "SELECT name, symbol, avg_price, quantity FROM holdings WHERE type = 'stock'",
        &entity_id,
        "entity_id",
        &[],
        |row| {
            let price: f64 = row.get(2)?;
            let qty: f64 = row.get(3)?;
            Ok(serde_json::json!({
                "name": row.get::<_, String>(0)?,
                "symbol": row.get::<_, Option<String>>(1)?,
                "value": price * qty,
            }))
        },
    )?;

    // Mutual funds
    let mutual_funds: Vec<serde_json::Value> = query_global(
        conn,
        "SELECT name, avg_price, quantity FROM holdings WHERE type = 'mf'",
        &entity_id,
        "entity_id",
        &[],
        |row| {
            let price: f64 = row.get(1)?;
            let qty: f64 = row.get(2)?;
            Ok(serde_json::json!({
                "name": row.get::<_, String>(0)?,
                "value": price * qty,
            }))
        },
    )?;

    // PPF accounts
    let ppf_items: Vec<serde_json::Value> = query_global(
        conn,
        "SELECT account_no, current_balance FROM ppf_accounts",
        &entity_id,
        "entity_id",
        &[],
        |row| {
            Ok(serde_json::json!({
                "name": format!("PPF: {}", row.get::<_, String>(0)?),
                "value": row.get::<_, f64>(1)?,
            }))
        },
    )?;

    let total_stocks: f64 = stocks.iter().filter_map(|s| s["value"].as_f64()).sum();
    let total_mf: f64 = mutual_funds.iter().filter_map(|s| s["value"].as_f64()).sum();

    // Active loans from loans table
    let loan_items: Vec<serde_json::Value> = conn.prepare(
        "SELECT id, lender, type, COALESCE(remaining_principal, principal) as balance
         FROM loans WHERE status = 'active'"
    )?
    .query_map([], |row| {
        let balance: f64 = row.get(3)?;
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "name": row.get::<_, String>(1)?,
            "type": format!("loan_{}", row.get::<_, String>(2)?),
            "balance": balance,
        }))
    })?
    .collect::<Result<Vec<_>, _>>()?;

    // Total
    let total_assets: f64 = assets.iter()
        .filter_map(|a| a["balance"].as_f64())
        .filter(|&b| b > 0.0)
        .sum::<f64>()
        + total_gold_value
        + properties.iter().filter_map(|p| p["value"].as_f64()).sum::<f64>()
        + fds.iter().filter_map(|f| f["value"].as_f64()).sum::<f64>()
        + ppf_items.iter().filter_map(|p| p["value"].as_f64()).sum::<f64>()
        + total_stocks
        + total_mf;

    let journal_liabilities: f64 = liabilities.iter()
        .filter_map(|l| l["balance"].as_f64())
        .filter(|&b| b > 0.0)
        .sum();

    let loan_liabilities: f64 = loan_items.iter()
        .filter_map(|l| l["balance"].as_f64())
        .sum();

    let total_liabilities: f64 = journal_liabilities + loan_liabilities;

    Ok(serde_json::json!({
        "net_worth": total_assets - total_liabilities,
        "total_assets": total_assets,
        "total_liabilities": total_liabilities,
        "assets": {
            "bank_balances": assets,
            "gold": {
                "items": gold_items,
                "total": total_gold_value,
                "gold_rate_22k_per_gram": gold_rate,
            },
            "properties": properties,
            "fixed_deposits": fds,
            "stocks": stocks,
            "mutual_funds": mutual_funds,
            "ppf_accounts": ppf_items,
        },
        "liabilities": liabilities,
        "loans": loan_items,
    }))
}
