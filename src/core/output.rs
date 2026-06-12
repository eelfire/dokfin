use comfy_table::{Table, ContentArrangement};
use serde::Serialize;
use std::io::Write;

#[derive(Debug, Clone)]
pub enum OutputFormat {
    Json,
    Csv,
    Table,
}

impl OutputFormat {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "json" => OutputFormat::Json,
            "csv" => OutputFormat::Csv,
            "table" => OutputFormat::Table,
            _ => OutputFormat::Json,
        }
    }

    pub fn write<T: Serialize>(
        &self,
        writer: &mut dyn Write,
        data: &[T],
        columns: Option<Vec<&str>>,
    ) -> anyhow::Result<()> {
        match self {
            OutputFormat::Json => write_json(writer, data),
            OutputFormat::Csv => write_csv(writer, data),
            OutputFormat::Table => write_table(writer, data, columns),
        }
    }

    pub fn write_single<T: Serialize>(&self, writer: &mut dyn Write, data: &T) -> anyhow::Result<()> {
        match self {
            OutputFormat::Json => {
                let json = serde_json::to_string_pretty(data)?;
                writeln!(writer, "{json}")?;
            }
            OutputFormat::Csv => {
                write_csv(writer, &[data])?;
            }
            OutputFormat::Table => {
                let json = serde_json::to_value(data)?;
                if let Some(obj) = json.as_object() {
                    let mut table = Table::new();
                    table.set_content_arrangement(ContentArrangement::Dynamic);
                    table.set_header(vec!["Field", "Value"]);
                    for (k, v) in obj {
                        let val = match v {
                            serde_json::Value::Null => "null".to_string(),
                            serde_json::Value::String(s) => s.clone(),
                            other => other.to_string(),
                        };
                        table.add_row(vec![k.as_str(), val.as_str()]);
                    }
                    writeln!(writer, "{table}")?;
                } else {
                    write_json(writer, &[data])?;
                }
            }
        }
        Ok(())
    }

    pub fn write_message(&self, writer: &mut dyn Write, msg: &str) -> anyhow::Result<()> {
        match self {
            OutputFormat::Json => {
                let resp = serde_json::json!({"message": msg});
                writeln!(writer, "{}", serde_json::to_string(&resp)?)?;
            }
            _ => {
                writeln!(writer, "{msg}")?;
            }
        }
        Ok(())
    }

    pub fn write_raw_json(&self, writer: &mut dyn Write, json: &serde_json::Value) -> anyhow::Result<()> {
        match self {
            OutputFormat::Json => {
                writeln!(writer, "{}", serde_json::to_string_pretty(json)?)?;
            }
            OutputFormat::Table => {
                if let Some(arr) = json.as_array() {
                    write_json_table(writer, arr)?;
                } else if let Some(obj) = json.as_object() {
                    let mut table = Table::new();
                    table.set_content_arrangement(ContentArrangement::Dynamic);
                    table.set_header(vec!["Field", "Value"]);
                    for (k, v) in obj {
                        table.add_row(vec![k.as_str(), &v.to_string()]);
                    }
                    writeln!(writer, "{table}")?;
                } else {
                    writeln!(writer, "{json}")?;
                }
            }
            OutputFormat::Csv => {
                if let Some(arr) = json.as_array() {
                    write_csv_json(writer, arr)?;
                }
            }
        }
        Ok(())
    }
}

fn write_json<T: Serialize>(writer: &mut dyn Write, data: &[T]) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(data)?;
    writeln!(writer, "{json}")?;
    Ok(())
}

fn write_csv<T: Serialize>(writer: &mut dyn Write, data: &[T]) -> anyhow::Result<()> {
    if data.is_empty() {
        return Ok(());
    }
    let mut wtr = csv::Writer::from_writer(writer);
    for record in data {
        wtr.serialize(record)?;
    }
    wtr.flush()?;
    Ok(())
}

fn write_table<T: Serialize>(
    writer: &mut dyn Write,
    data: &[T],
    columns: Option<Vec<&str>>,
) -> anyhow::Result<()> {
    if data.is_empty() {
        return Ok(());
    }
    let json_data: Vec<serde_json::Value> = data
        .iter()
        .map(|d| serde_json::to_value(d))
        .collect::<Result<_, _>>()?;

    write_json_table(writer, &json_data)?;
    let _ = columns;
    Ok(())
}

fn write_json_table(writer: &mut dyn Write, data: &[serde_json::Value]) -> anyhow::Result<()> {
    if data.is_empty() {
        return Ok(());
    }
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);

    let headers: Vec<String> = data[0]
        .as_object()
        .map(|obj| obj.keys().cloned().collect())
        .unwrap_or_default();

    table.set_header(&headers);

    for row in data {
        if let Some(obj) = row.as_object() {
            let cells: Vec<String> = headers
                .iter()
                .map(|h| {
                    obj.get(h)
                        .map(|v| match v {
                            serde_json::Value::Null => "-".to_string(),
                            serde_json::Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .unwrap_or_else(|| "-".to_string())
                })
                .collect();
            table.add_row(cells);
        }
    }

    writeln!(writer, "{table}")?;
    Ok(())
}

fn write_csv_json(writer: &mut dyn Write, data: &[serde_json::Value]) -> anyhow::Result<()> {
    if data.is_empty() {
        return Ok(());
    }
    let mut wtr = csv::Writer::from_writer(writer);
    let headers: Vec<String> = data[0]
        .as_object()
        .map(|obj| obj.keys().cloned().collect())
        .unwrap_or_default();

    wtr.write_record(&headers)?;
    for row in data {
        if let Some(obj) = row.as_object() {
            let cells: Vec<String> = headers
                .iter()
                .map(|h| {
                    obj.get(h)
                        .map(|v| match v {
                            serde_json::Value::Null => String::new(),
                            serde_json::Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .unwrap_or_default()
                })
                .collect();
            wtr.write_record(&cells)?;
        }
    }
    wtr.flush()?;
    Ok(())
}
