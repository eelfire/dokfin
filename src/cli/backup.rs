use clap::{Args, Subcommand};
use crate::core::output::OutputFormat;
use std::path::PathBuf;

#[derive(Args)]
pub struct BackupCmd {
    #[command(subcommand)]
    pub subcommand: BackupSubCmd,
}

#[derive(Subcommand)]
pub enum BackupSubCmd {
    #[command(about = "Create a database backup")]
    Create(BackupCreateArgs),

    #[command(about = "List backups")]
    List,

    #[command(about = "Restore database from backup")]
    Restore(BackupRestoreArgs),

    #[command(about = "Delete a backup")]
    Delete(BackupDeleteArgs),
}

#[derive(Args)]
pub struct BackupCreateArgs {
    #[arg(long)]
    pub label: Option<String>,

    #[arg(long)]
    pub dest: Option<String>,
}

#[derive(Args)]
pub struct BackupRestoreArgs {
    pub path: String,
}

#[derive(Args)]
pub struct BackupDeleteArgs {
    pub path: String,
}

fn backup_dir() -> PathBuf {
    let mut dir = crate::default_data_dir();
    dir.push("backups");
    dir
}

fn ensure_backup_dir() -> anyhow::Result<PathBuf> {
    let dir = backup_dir();
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn run(cmd: BackupSubCmd, format: &OutputFormat, _conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let mut stdout = std::io::stdout();

    match cmd {
        BackupSubCmd::Create(args) => {
            let db_path = crate::get_db_path();
            let backup_dir = ensure_backup_dir()?;

            let filename = if let Some(label) = &args.label {
                format!("dokfin-{}.db", label.replace(' ', "-"))
            } else {
                let now = chrono::Local::now();
                format!("dokfin-{}.db", now.format("%Y-%m-%dT%H-%M-%S"))
            };

            let dest = if let Some(out) = &args.dest {
                PathBuf::from(out)
            } else {
                backup_dir.join(&filename)
            };

            std::fs::copy(&db_path, &dest)?;
            format.write_raw_json(&mut stdout, &serde_json::json!({
                "backup_path": dest.to_string_lossy(),
                "source": db_path.to_string_lossy(),
                "label": args.label,
            }))?;
        }
        BackupSubCmd::List => {
            let dir = ensure_backup_dir()?;
            let mut backups = Vec::new();
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map_or(false, |e| e == "db") {
                        let metadata = entry.metadata().ok();
                        backups.push(serde_json::json!({
                            "filename": path.file_name().unwrap_or_default().to_string_lossy(),
                            "path": path.to_string_lossy(),
                            "size_bytes": metadata.as_ref().map(|m| m.len()).unwrap_or(0),
                            "modified": metadata.and_then(|m| m.modified().ok())
                                .map(|t| {
                                    let dt: chrono::DateTime<chrono::Local> = t.into();
                                    dt.format("%Y-%m-%d %H:%M:%S").to_string()
                                }),
                        }));
                    }
                }
            }
            backups.sort_by(|a, b| b["modified"].as_str().cmp(&a["modified"].as_str()));
            format.write_raw_json(&mut stdout, &serde_json::Value::Array(backups))?;
        }
        BackupSubCmd::Restore(args) => {
            let backup_path = PathBuf::from(&args.path);
            if !backup_path.exists() {
                anyhow::bail!("Backup file not found: {}", args.path);
            }
            let db_path = crate::get_db_path();
            std::fs::copy(&backup_path, &db_path)?;
            format.write_message(&mut stdout, &format!("Database restored from {}", args.path))?;
        }
        BackupSubCmd::Delete(args) => {
            let path = PathBuf::from(&args.path);
            if !path.exists() {
                anyhow::bail!("Backup file not found: {}", args.path);
            }
            std::fs::remove_file(&path)?;
            format.write_message(&mut stdout, &format!("Backup deleted: {}", args.path))?;
        }
    }
    Ok(())
}
