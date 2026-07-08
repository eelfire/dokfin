# Demo Seed Command Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add `dokfin config seed-demo` so a new user (or developer) can load the Shah Parivaar demo household in one command and immediately see meaningful net worth, chits, budgets, and loans in the web UI.

**Architecture:** New `ConfigSubCmd::SeedDemo` runs `demo/seed.sql` via `execute_batch` on a fresh or `--force` overwritten database file. Unlike `config init` (which runs `migrations/001_initial.sql`), seed-demo replaces the entire DB with the demo schema + data. The SQL file is embedded with `include_str!`. Integration test verifies net worth is non-zero after seed.

**Tech Stack:** Rust, rusqlite, clap, assert_cmd.

---

### File structure

| File | Responsibility |
|------|----------------|
| `src/cli/config.rs` | Add `SeedDemo` subcommand |
| `demo/seed.sql` | Full demo schema + Shah Parivaar data (already exists) |
| `tests/integration/mod.rs` | Test seed-demo produces non-empty net worth |
| `Makefile` | Optional `demo-db` target wrapping the command |

---

### Task 1: Add seed-demo subcommand

**Files:**
- Modify: `src/cli/config.rs`

- [ ] **Step 1: Extend ConfigSubCmd enum**

In `src/cli/config.rs`, add to `ConfigSubCmd`:

```rust
    #[command(about = "Load Shah Parivaar demo database")]
    SeedDemo(ConfigSeedDemoArgs),
```

Add args struct after `ConfigInitArgs`:

```rust
#[derive(Args)]
pub struct ConfigSeedDemoArgs {
    #[arg(long, default_value_t = false)]
    pub force: bool,
}
```

- [ ] **Step 2: Implement SeedDemo handler**

In the `run` match, add:

```rust
        ConfigSubCmd::SeedDemo(args) => {
            let db_path = crate::get_db_path();

            if db_path.exists() && !args.force {
                format.write_message(out, &format!(
                    "Database already exists at {}. Pass --force to overwrite.",
                    db_path.display()
                ))?;
                return Ok(());
            }

            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            if db_path.exists() {
                std::fs::remove_file(&db_path)?;
            }

            let conn = rusqlite::Connection::open(&db_path)?;
            conn.execute_batch(include_str!("../../demo/seed.sql"))?;

            format.write_message(out, &format!("Demo database loaded at {}", db_path.display()))?;
        }
```

- [ ] **Step 3: Verify compilation**

Run: `cargo check`
Expected: SUCCESS

- [ ] **Step 4: Commit**

```bash
git add src/cli/config.rs
git commit -m "feat(config): add seed-demo to load Shah Parivaar demo DB"
```

---

### Task 2: Integration test for seed-demo

**Files:**
- Modify: `tests/integration/mod.rs`

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn test_config_seed_demo_networth() {
    let dir = tempdir().unwrap();
    let db_path = test_db_path(&dir);

    let mut cmd = Command::cargo_bin("dokfin").unwrap();
    cmd.arg("-D").arg(db_path.to_str().unwrap());
    cmd.args(["config", "seed-demo", "--force"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("Demo database loaded"));

    let mut cmd = dokfin(&dir);
    cmd.args(["report", "networth", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(report["net_worth"].as_f64().unwrap() > 0.0);
    assert!(report["total_assets"].as_f64().unwrap() > 0.0);
}
```

- [ ] **Step 2: Run test**

Run: `cargo test test_config_seed_demo_networth`
Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add tests/integration/mod.rs
git commit -m "test(config): verify seed-demo loads non-zero net worth"
```

---

### Task 3: Makefile target and README note

**Files:**
- Modify: `Makefile`

- [ ] **Step 1: Add demo-db target**

Append to `Makefile`:

```makefile
demo-db:
	cargo run -- config seed-demo --force
```

- [ ] **Step 2: Manual smoke test**

Run: `cargo run -- -D /tmp/dokfin-demo.db config seed-demo --force`
Then: `cargo run -- -D /tmp/dokfin-demo.db report networth`
Expected: JSON with positive `net_worth`

- [ ] **Step 3: Commit**

```bash
git add Makefile
git commit -m "chore: add make demo-db for Shah Parivaar seed"
```

---

### Task 4: Full suite verification

- [ ] **Step 1: Run all tests**

Run: `cargo test`
Expected: all PASS

- [ ] **Step 2: Commit fixups if needed**

```bash
git add -A
git commit -m "chore: fixups after seed-demo implementation"
```
