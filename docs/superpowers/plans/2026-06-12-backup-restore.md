# Backup/Restore Implementation Plan

> **For agentic workers:** Use subagent-driven-development or executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Add database backup/restore with create/list/restore/delete commands using filesystem copy operations.

**Architecture:** Pure filesystem ops — copy the SQLite DB to `~/.dokfin/backups/` with timestamped names. No new tables, no crypto deps. Backup CLI accesses `get_db_path()` and `default_data_dir()` from lib.rs.

**Tech Stack:** Rust, std::fs, clap, assert_cmd + predicates.

---

### Task 1: Create backup CLI

**Files:**
- Create: `src/cli/backup.rs`
- Modify: `src/cli/mod.rs`
- Modify: `src/main.rs`

- [ ] **Step 1: Create src/cli/backup.rs**

```rust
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
    pub output: Option<String>,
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

            let dest = if let Some(output) = &args.output {
                PathBuf::from(output)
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
```

- [ ] **Step 2: Register in src/cli/mod.rs**

Add `pub mod backup;` after existing `pub mod` lines.

Add to `Commands` enum:

```rust
    #[command(about = "Database backup and restore")]
    Backup(backup::BackupCmd),
```

- [ ] **Step 3: Register dispatch in src/main.rs**

Add match arm:

```rust
        Commands::Backup(cmd) => dokfin::cli::backup::run(cmd.subcommand, &format, &conn)?,
```

- [ ] **Step 4: Verify compilation**

Run: `cargo check`
Expected: SUCCESS

- [ ] **Step 5: Commit**

```bash
git add src/cli/backup.rs src/cli/mod.rs src/main.rs
git commit -m "feat(backup): add backup CLI with create/list/restore/delete commands"
```

---

### Task 2: Integration tests

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write tests**

Append to `tests/integration/mod.rs`:

```rust
// ===== Backup Tests =====

#[test]
fn test_backup_create_and_list() {
    let dir = tempdir().unwrap();
    let db_path = test_db_path(&dir);
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "create", "--label", "test-backup", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["label"], "test-backup");
    assert!(result["backup_path"].as_str().unwrap().contains("test-backup"));

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let backups: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(backups.len() >= 1);
    assert!(backups[0]["filename"].as_str().unwrap().contains("test-backup"));
}

#[test]
fn test_backup_create_no_label() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "create", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(result["backup_path"].as_str().unwrap().contains("dokfin-"));
    assert!(result["label"].is_null());
}

#[test]
fn test_backup_create_custom_output() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let custom_path = dir.path().join("my-backup.db");

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "create", "--output", custom_path.to_str().unwrap(), "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    assert!(custom_path.exists());
}

#[test]
fn test_backup_restore() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Create an entity to have something in the DB
    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "Test", "--type", "individual"]);
    cmd.assert().success();

    // Backup
    let backup_path = dir.path().join("pre-restore.db");
    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "create", "--output", backup_path.to_str().unwrap()]);
    cmd.assert().success();

    // Verify entity exists
    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "get", "e1", "--format", "json"]);
    cmd.assert().code(0);

    // Now restore from backup (should still have the entity)
    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "restore", backup_path.to_str().unwrap()]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "get", "e1", "--format", "json"]);
    cmd.assert().code(0);
}

#[test]
fn test_backup_restore_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "restore", "/nonexistent/backup.db"]);
    cmd.assert().code(3);
}

#[test]
fn test_backup_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let backup_path = dir.path().join("to-delete.db");
    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "create", "--output", backup_path.to_str().unwrap()]);
    cmd.assert().success();
    assert!(backup_path.exists());

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "delete", backup_path.to_str().unwrap()]);
    cmd.assert().success();
    assert!(!backup_path.exists());
}

#[test]
fn test_backup_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "delete", "/nonexistent/backup.db"]);
    cmd.assert().code(3);
}
```

- [ ] **Step 2: Run backup tests**

Run: `cargo test --test integration test_backup`
Expected: 6 PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(backup): add integration tests for backup create/list/restore/delete"
```

---

### Task 3: Full suite + dogfood QA

- [ ] **Step 1: Run full test suite**

Run: `cargo test`
Expected: All PASS

- [ ] **Step 2: Dogfood QA**

```bash
# Create backup
cargo run -- backup create --label "pre-qa" --format json

# List backups
cargo run -- backup list --format json

# Create a custom path backup
cargo run -- backup create --output /tmp/dokfin-qa-backup.db --format json

# Restore from it
cargo run -- backup restore /tmp/dokfin-qa-backup.db

# Delete
cargo run -- backup delete /tmp/dokfin-qa-backup.db

# Verify not found error
cargo run -- backup restore /nonexistent/backup.db
```

- [ ] **Step 3: Commit any fixups**

```bash
git add -A && git commit -m "chore: finalize backup feature with dogfood QA"
```
