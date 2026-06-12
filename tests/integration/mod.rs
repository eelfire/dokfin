use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;
use std::path::PathBuf;

fn test_db_path(dir: &tempfile::TempDir) -> PathBuf {
    let mut path = dir.path().to_path_buf();
    path.push("dokfin.db");
    path
}

fn init_test_db(dir: &tempfile::TempDir) -> PathBuf {
    let db_path = test_db_path(dir);
    let mut cmd = Command::cargo_bin("dokfin").unwrap();
    cmd.arg("-D").arg(db_path.to_str().unwrap());
    cmd.arg("config").arg("init").arg("--force");
    cmd.assert().success();
    db_path
}

fn dokfin(dir: &tempfile::TempDir) -> Command {
    let mut cmd = Command::cargo_bin("dokfin").unwrap();
    cmd.arg("-D").arg(test_db_path(dir).to_str().unwrap());
    cmd
}

#[test]
fn test_config_init() {
    let dir = tempdir().unwrap();
    let db_path = test_db_path(&dir);
    assert!(!db_path.exists());

    let mut cmd = dokfin(&dir);
    cmd.arg("config").arg("init").arg("--force");
    cmd.assert().success()
        .stdout(predicate::str::contains("Database initialized"));

    assert!(db_path.exists());
}

#[test]
fn test_entity_create_and_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Create entity
    let mut cmd = dokfin(&dir);
    cmd.args([
        "entity", "create",
        "--id", "entity-test",
        "--name", "Test Person",
        "--type", "individual",
        "--pan", "TEST1234E",
    ]);
    cmd.assert().success()
        .stdout(predicate::str::contains("created successfully"));

    // List entities
    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let entities: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entities.len(), 1);
    assert_eq!(entities[0]["name"], "Test Person");
    assert_eq!(entities[0]["type"], "individual");
}

#[test]
fn test_entity_create_duplicate_fails() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "One", "--type", "individual"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "One", "--type", "individual"]);
    cmd.assert().code(2);
}

#[test]
fn test_family_member_create_and_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "create", "--id", "member-1", "--name", "Test Member", "--relation", "head"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("created successfully"));

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "list", "--format", "json"]);
    let output = cmd.output().unwrap();

    let members: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0]["name"], "Test Member");
}

#[test]
fn test_ledger_create_book_and_account() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Create book
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "test-book", "--name", "Test Book"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("created successfully"));

    // Create asset account
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "create", "--id", "acc-bank", "--book", "test-book", "--name", "Bank:Savings", "--type", "asset"]);
    cmd.assert().success();

    // Create income account
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "create", "--id", "acc-income", "--book", "test-book", "--name", "Income:Salary", "--type", "income"]);
    cmd.assert().success();

    // List accounts
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "list", "--book", "test-book", "--format", "json"]);
    let output = cmd.output().unwrap();

    let accounts: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(accounts.len(), 2);
}

#[test]
fn test_ledger_entry_and_trial_balance() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Setup: book + accounts
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "book-test", "--name", "Test"]);
    cmd.assert().success();

    for (id, name, atype) in [
        ("bank", "Bank", "asset"),
        ("income", "Income", "income"),
    ] {
        let mut cmd = dokfin(&dir);
        cmd.args(["ledger", "account", "create", "--id", id, "--book", "book-test", "--name", name, "--type", atype]);
        cmd.assert().success();
    }

    // Create entry: bank debit 50000, income credit 50000
    let mut cmd = dokfin(&dir);
    cmd.args([
        "ledger", "entry", "create",
        "--book", "book-test",
        "--date", "2025-06-01",
        "--narration", "Test entry",
        "--lines", "bank:d:50000,income:c:50000",
    ]);
    cmd.assert().success()
        .stdout(predicate::str::contains("created with id"));

    // Trial balance
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "trial-balance", "--book", "book-test", "--format", "json"]);
    let output = cmd.output().unwrap();

    let tb: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    let bank = tb.iter().find(|r| r["account_id"] == "bank").unwrap();
    let income = tb.iter().find(|r| r["account_id"] == "income").unwrap();

    assert_eq!(bank["total_debit"].as_f64().unwrap(), 50000.0);
    assert_eq!(bank["total_credit"].as_f64().unwrap(), 0.0);
    assert_eq!(income["total_credit"].as_f64().unwrap(), 50000.0);
}

#[test]
fn test_ledger_entry_unbalanced_rejected() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "b", "--name", "B"]);
    cmd.assert().success();

    for (id, atype) in [("a1", "asset"), ("a2", "income")] {
        let mut cmd = dokfin(&dir);
        cmd.args(["ledger", "account", "create", "--id", id, "--book", "b", "--name", id, "--type", atype]);
        cmd.assert().success();
    }

    // Unbalanced: 50000 debit, 40000 credit
    let mut cmd = dokfin(&dir);
    cmd.args([
        "ledger", "entry", "create",
        "--book", "b",
        "--date", "2025-01-01",
        "--narration", "bad",
        "--lines", "a1:d:50000,a2:c:40000",
    ]);
    cmd.assert().code(3); // system error for journal violation
}

#[test]
fn test_report_networth_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["report", "networth", "--format", "json"]);
    let output = cmd.output().unwrap();

    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["net_worth"].as_f64().unwrap(), 0.0);
    assert_eq!(report["total_assets"].as_f64().unwrap(), 0.0);
}

#[test]
fn test_report_networth_with_data() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Setup
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "b1", "--name", "B1"]);
    cmd.assert().success();

    for (id, atype) in [("bank", "asset"), ("salary", "income")] {
        let mut cmd = dokfin(&dir);
        cmd.args(["ledger", "account", "create", "--id", id, "--book", "b1", "--name", id, "--type", atype]);
        cmd.assert().success();
    }

    // Add income
    let mut cmd = dokfin(&dir);
    cmd.args([
        "ledger", "entry", "create",
        "--book", "b1", "--date", "2025-06-01", "--narration", "Salary",
        "--lines", "bank:d:75000,salary:c:75000",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["report", "networth", "--format", "json"]);
    let output = cmd.output().unwrap();

    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["net_worth"].as_f64().unwrap(), 75000.0);
    assert_eq!(report["total_assets"].as_f64().unwrap(), 75000.0);
}

#[test]
fn test_docs_add_and_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "docs", "add",
        "--id", "doc-1",
        "--path", "/fake/path/doc1.pdf",
        "--category", "identity",
        "--tags", "pan,important",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["docs", "list", "--format", "json"]);
    let output = cmd.output().unwrap();

    let docs: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0]["category"], "identity");
    assert!(docs[0]["tags"].as_array().unwrap().contains(&serde_json::json!("pan")));
}

#[test]
fn test_docs_filter_by_category() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["docs", "add", "--id", "d1", "--path", "/a.pdf", "--category", "identity", "--tags", "pan"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["docs", "add", "--id", "d2", "--path", "/b.pdf", "--category", "property", "--tags", "home"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["docs", "list", "--category", "identity", "--format", "json"]);
    let output = cmd.output().unwrap();
    let docs: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(docs.len(), 1);
}

#[test]
fn test_format_outputs() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "Test", "--type", "individual"]);
    cmd.assert().success();

    // JSON (default)
    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    assert!(serde_json::from_slice::<Vec<serde_json::Value>>(&output.stdout).is_ok());

    // Table
    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "list", "--format", "table"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Test"));
    assert!(stdout.contains("individual"));
}

// ===== Phase 2 Tests =====

#[test]
fn test_loan_list_and_whatif() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Insert a loan
    use rusqlite::params;
    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute(
        "INSERT INTO loans (id, entity_id, type, lender, principal, rate_pa, tenure_months, start_date, emi, remaining_principal, status) \
         VALUES ('loan-test', NULL, 'home', 'Test Bank', 1000000.0, 8.5, 240, '2022-01-01', 8700.0, 900000.0, 'active')",
        [],
    ).unwrap();

    // List loans
    let mut cmd = dokfin(&dir);
    cmd.args(["loan", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let loans: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(loans.len(), 1);
    assert_eq!(loans[0]["type"], "home");

    // Whatif prepayment
    let mut cmd = dokfin(&dir);
    cmd.args(["loan", "whatif", "loan-test", "--prepayment", "100000", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let whatif: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(whatif["prepayment"].as_f64().unwrap(), 100000.0);
    assert!(whatif["reduce_emi"]["interest_saved"].as_f64().unwrap() > 0.0);
    assert!(whatif["reduce_tenure"]["interest_saved"].as_f64().unwrap() > 0.0);

    // Schedule
    let mut cmd = dokfin(&dir);
    cmd.args(["loan", "schedule", "loan-test", "--months", "6", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let schedule: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(schedule.len(), 6);

    // Status
    let mut cmd = dokfin(&dir);
    cmd.args(["loan", "status", "loan-test", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["percent_paid"].as_f64().unwrap(), 10.0);
}

#[test]
fn test_insurance_list_and_premium() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute(
        "INSERT INTO policies (id, entity_id, type, provider, policy_no, sum_assured, premium, premium_frequency, start_date, maturity_date, status) \
         VALUES ('pol-test', NULL, 'life', 'LIC', 'TEST-001', 500000.0, 12000.0, 'yearly', '2020-01-01', '2040-01-01', 'active')",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO premium_payments (policy_id, due_date, paid_date, amount, status) \
         VALUES ('pol-test', '2025-08-01', NULL, 12000.0, 'pending')",
        [],
    ).unwrap();

    // List policies
    let mut cmd = dokfin(&dir);
    cmd.args(["insurance", "policy", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let policies: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(policies.len(), 1);

    // Premium due
    let mut cmd = dokfin(&dir);
    cmd.args(["insurance", "premium", "--months", "3", "--format", "json"]);
    let output = cmd.output().unwrap();
    let due: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!(due[0]["amount"].as_f64().unwrap(), 12000.0);
}

#[test]
fn test_goal_list_and_create() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute(
        "INSERT INTO entities (id, name, type) VALUES ('etest', 'Test', 'individual')",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO goals (id, entity_id, name, target_amount, current_amount, target_date, status) \
         VALUES ('goal-test', 'etest', 'Test Goal', 100000.0, 25000.0, '2028-01-01', 'active')",
        [],
    ).unwrap();

    // List goals
    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "list", "--entity", "etest", "--format", "json"]);
    let output = cmd.output().unwrap();
    let goals: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(goals.len(), 1);
    assert_eq!(goals[0]["progress_percent"].as_f64().unwrap(), 25.0);

    // Create goal
    let mut cmd = dokfin(&dir);
    cmd.args([
        "goal", "create",
        "--id", "goal-test2",
        "--name", "Second Goal",
        "--entity-id", "etest",
        "--target-amount", "50000",
        "--target-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "list", "--entity", "etest", "--format", "json"]);
    let output = cmd.output().unwrap();
    let goals: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(goals.len(), 2);
}

#[test]
fn test_report_allocation_and_summary() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    // Allocation (empty)
    let mut cmd = dokfin(&dir);
    cmd.args(["report", "allocation", "--format", "json"]);
    let output = cmd.output().unwrap();
    let alloc: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(alloc["total"].as_f64().unwrap(), 0.0);

    // Summary (empty)
    let mut cmd = dokfin(&dir);
    cmd.args(["report", "summary", "--format", "json"]);
    let output = cmd.output().unwrap();
    let summary: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(summary["net_worth"].as_f64().unwrap() >= 0.0);
}

#[test]
fn test_realestate_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute(
        "INSERT INTO properties (id, entity_id, name, type, address, buy_price, current_value, area_sqft) \
         VALUES ('prop-test', NULL, 'Test Home', 'flat', 'Test Address', 1000000.0, 1500000.0, 1200.0)",
        [],
    ).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["realestate", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let props: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(props.len(), 1);
    assert_eq!(props[0]["current_value"].as_f64().unwrap(), 1500000.0);
}

#[test]
fn test_tax_80c_check() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute(
        "INSERT INTO ppf_accounts (id, entity_id, account_no, bank_post_office, opened_date, maturity_date, extended_count, extension_type, current_balance, annual_contribution) \
         VALUES ('ppf-test', NULL, 'PPF001', 'SBI', '2020-01-01', '2035-01-01', 0, 'none', 75000.0, 15000.0)",
        [],
    ).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "check80c", "--format", "json"]);
    let output = cmd.output().unwrap();
    let eightyc: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(eightyc["used"]["total"].as_f64().unwrap() >= 15000.0);
    assert!(eightyc["remaining"].as_f64().unwrap() <= 135000.0);
}

// ===== Snapshot Tests =====

#[test]
fn test_snapshot_take_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let snap: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snap["total_assets"].as_f64().unwrap(), 0.0);
    assert_eq!(snap["total_liabilities"].as_f64().unwrap(), 0.0);
    assert_eq!(snap["net_worth"].as_f64().unwrap(), 0.0);
    assert!(snap["id"].as_i64().is_some());
    assert!(snap["breakdown"]["assets"]["bank_balances"].is_array());
    assert!(snap["breakdown"]["assets"]["gold"]["items"].is_array());
    assert!(snap["breakdown"]["loans"].is_array());
}
