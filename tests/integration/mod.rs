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
fn test_entity_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "One", "--type", "individual"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "update", "e1", "--name", "One Updated", "--pan", "ABCDE1234F"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "get", "e1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let entity: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entity["name"], "One Updated");
    assert_eq!(entity["pan"], "ABCDE1234F");
    // untouched field survives a partial update
    assert_eq!(entity["type"], "individual");
}

#[test]
fn test_entity_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_entity_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "One", "--type", "individual"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "delete", "e1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let entities: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entities.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "get", "e1"]);
    cmd.assert().code(2);
}

#[test]
fn test_entity_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "delete", "missing"]);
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
fn test_family_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "create", "--id", "f1", "--name", "Kid", "--relation", "son"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "update", "f1", "--name", "Kid Updated", "--relation", "daughter"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "get", "f1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let member: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(member["name"], "Kid Updated");
    assert_eq!(member["relation"], "daughter");
}

#[test]
fn test_family_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_family_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "create", "--id", "f1", "--name", "Kid", "--relation", "son"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "delete", "f1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let members: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(members.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "get", "f1"]);
    cmd.assert().code(2);
}

#[test]
fn test_family_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["family", "delete", "missing"]);
    cmd.assert().code(2);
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
fn test_ledger_account_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "create", "--id", "a1", "--book", "bk1", "--name", "Cash", "--type", "asset"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "update", "a1", "--name", "Cash in Hand"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "get", "a1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let account: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(account["name"], "Cash in Hand");
    // untouched field survives a partial update
    assert_eq!(account["type"], "asset");
}

#[test]
fn test_ledger_account_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_account_update_invalid_type() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "create", "--id", "a1", "--book", "bk1", "--name", "Cash", "--type", "asset"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "update", "a1", "--type", "not-a-real-type"]);
    cmd.assert().code(1);
}

#[test]
fn test_ledger_account_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();
    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "create", "--id", "a1", "--book", "bk1", "--name", "Cash", "--type", "asset"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "delete", "a1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "list", "--book", "bk1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let accounts: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(accounts.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "get", "a1"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_account_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "account", "delete", "missing"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_book_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "update", "bk1", "--name", "Personal Updated", "--currency", "USD"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "get", "bk1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let book: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(book["name"], "Personal Updated");
    assert_eq!(book["currency"], "USD");
    // untouched field survives a partial update
    assert_eq!(book["fiscal_year_start"], "04-01");
}

#[test]
fn test_ledger_book_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_book_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "bk1", "--name", "Personal"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "delete", "bk1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let books: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(books.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "get", "bk1"]);
    cmd.assert().code(2);
}

#[test]
fn test_ledger_book_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "delete", "missing"]);
    cmd.assert().code(2);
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
fn test_entry_list_total_amount_is_not_doubled() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "book-a", "--name", "Book A"]);
    cmd.assert().success();

    for (id, atype) in [("acct-expense", "expense"), ("acct-bank", "asset")] {
        let mut cmd = dokfin(&dir);
        cmd.args(["ledger", "account", "create", "--id", id, "--book", "book-a", "--name", id, "--type", atype]);
        cmd.assert().success();
    }

    let mut cmd = dokfin(&dir);
    cmd.args([
        "ledger", "entry", "create",
        "--book", "book-a",
        "--date", "2026-01-01",
        "--narration", "Grocery",
        "--lines", "acct-expense:d:1240,acct-bank:c:1240",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "entry", "list", "--book", "book-a", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let entries: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entries[0]["total_amount"], 1240.0);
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
fn test_goal_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "create", "--id", "g1", "--name", "Car", "--target-amount", "500000", "--target-date", "2027-01-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "update", "g1", "--name", "Car Updated", "--target-amount", "600000"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let goals: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(goals.len(), 1);
    assert_eq!(goals[0]["name"], "Car Updated");
    assert_eq!(goals[0]["target_amount"], 600000.0);
}

#[test]
fn test_goal_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_goal_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "create", "--id", "g1", "--name", "Car", "--target-amount", "500000", "--target-date", "2027-01-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "delete", "g1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let goals: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(goals.len(), 0);
}

#[test]
fn test_goal_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["goal", "delete", "missing"]);
    cmd.assert().code(2);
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

#[test]
fn test_snapshot_take_with_data() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "book", "create", "--id", "b1", "--name", "Book1"]);
    cmd.assert().success();

    for (id, atype) in [("bank", "asset"), ("salary", "income")] {
        let mut cmd = dokfin(&dir);
        cmd.args(["ledger", "account", "create", "--id", id, "--book", "b1", "--name", id, "--type", atype]);
        cmd.assert().success();
    }

    let mut cmd = dokfin(&dir);
    cmd.args([
        "ledger", "entry", "create",
        "--book", "b1", "--date", "2025-06-01", "--narration", "Salary",
        "--lines", "bank:d:75000,salary:c:75000",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let snap: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snap["net_worth"].as_f64().unwrap(), 75000.0);
    assert_eq!(snap["total_assets"].as_f64().unwrap(), 75000.0);
    assert_eq!(snap["total_liabilities"].as_f64().unwrap(), 0.0);
    assert_eq!(snap["breakdown"]["assets"]["bank_balances"].as_array().unwrap().len(), 1);
    assert_eq!(snap["breakdown"]["assets"]["bank_balances"][0]["balance"].as_f64().unwrap(), 75000.0);
}

#[test]
fn test_snapshot_take_with_label() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--label", "Before Diwali 2025", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let snap: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snap["label"].as_str().unwrap(), "Before Diwali 2025");
}

#[test]
fn test_snapshot_list_and_limit() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    for _ in 0..3 {
        let mut cmd = dokfin(&dir);
        cmd.args(["snapshot", "take"]);
        cmd.assert().success();
    }

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let snapshots: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snapshots.len(), 3);
    assert!(snapshots[0]["taken_at"].as_str().unwrap() >= snapshots[1]["taken_at"].as_str().unwrap());

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "list", "--limit", "2", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let snapshots: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snapshots.len(), 2);
}

#[test]
fn test_snapshot_get() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--format", "json"]);
    let output = cmd.output().unwrap();
    let created: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let id = created["id"].as_i64().unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "get", &id.to_string(), "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let snap: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(snap["id"].as_i64().unwrap(), id);
}

#[test]
fn test_snapshot_get_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "get", "99999", "--format", "json"]);
    cmd.assert().code(2);
}

#[test]
fn test_snapshot_history() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, label, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-03T10:00:00', NULL, 180000.0, 30000.0, 150000.0, '{}')",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, label, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-02T10:00:00', NULL, 150000.0, 30000.0, 120000.0, '{}')",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, label, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-01T10:00:00', NULL, 130000.0, 30000.0, 100000.0, '{}')",
        [],
    ).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "history", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let history: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(history.len(), 3);

    assert_eq!(history[0]["net_worth"].as_f64().unwrap(), 150000.0);
    assert_eq!(history[0]["growth_pct"].as_f64().unwrap(), 25.0);

    assert_eq!(history[1]["net_worth"].as_f64().unwrap(), 120000.0);
    assert_eq!(history[1]["growth_pct"].as_f64().unwrap(), 20.0);

    assert_eq!(history[2]["net_worth"].as_f64().unwrap(), 100000.0);
    assert!(history[2]["growth_pct"].is_null());
}

#[test]
fn test_snapshot_delta() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();

    let b1 = serde_json::json!({
        "net_worth": 100000.0,
        "total_assets": 120000.0,
        "total_liabilities": 20000.0,
        "assets": {
            "bank_balances": [{"balance": 50000.0}],
            "gold": {"items": [], "total": 30000.0, "gold_rate_22k_per_gram": 7300.0},
            "properties": [{"value": 30000.0}],
            "fixed_deposits": [{"value": 10000.0}],
            "stocks": [],
            "mutual_funds": [],
            "ppf_accounts": []
        },
        "liabilities": [{"balance": 10000.0}],
        "loans": [{"balance": 10000.0}]
    });

    let b2 = serde_json::json!({
        "net_worth": 150000.0,
        "total_assets": 180000.0,
        "total_liabilities": 30000.0,
        "assets": {
            "bank_balances": [{"balance": 100000.0}],
            "gold": {"items": [], "total": 30000.0, "gold_rate_22k_per_gram": 7300.0},
            "properties": [{"value": 30000.0}],
            "fixed_deposits": [{"value": 20000.0}],
            "stocks": [],
            "mutual_funds": [],
            "ppf_accounts": []
        },
        "liabilities": [{"balance": 15000.0}],
        "loans": [{"balance": 15000.0}]
    });

    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-01T10:00:00', 120000.0, 20000.0, 100000.0, ?1)",
        rusqlite::params![b1.to_string()],
    ).unwrap();

    conn.execute(
        "INSERT INTO net_worth_snapshots (taken_at, total_assets, total_liabilities, net_worth, breakdown) \
         VALUES ('2025-06-03T10:00:00', 180000.0, 30000.0, 150000.0, ?1)",
        rusqlite::params![b2.to_string()],
    ).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "delta", "1", "2", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let delta: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(delta["deltas"]["net_worth"]["from"].as_f64().unwrap(), 100000.0);
    assert_eq!(delta["deltas"]["net_worth"]["to"].as_f64().unwrap(), 150000.0);
    assert_eq!(delta["deltas"]["net_worth"]["change"].as_f64().unwrap(), 50000.0);
    assert_eq!(delta["deltas"]["net_worth"]["change_pct"].as_f64().unwrap(), 50.0);
    assert_eq!(delta["deltas"]["total_assets"]["change"].as_f64().unwrap(), 60000.0);
    assert_eq!(delta["deltas"]["total_liabilities"]["change"].as_f64().unwrap(), 10000.0);
    assert_eq!(delta["deltas"]["fixed_deposits"]["change"].as_f64().unwrap(), 10000.0);
    assert_eq!(delta["deltas"]["gold"]["change"].as_f64().unwrap(), 0.0);
}

#[test]
fn test_snapshot_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "take", "--format", "json"]);
    let output = cmd.output().unwrap();
    let created: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let id = created["id"].as_i64().unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "delete", &id.to_string()]);
    cmd.assert().success()
        .stdout(predicate::str::contains(format!("Snapshot {} deleted", id)));

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "get", &id.to_string(), "--format", "json"]);
    cmd.assert().code(2);
}

#[test]
fn test_snapshot_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["snapshot", "delete", "99999"]);
    cmd.assert().code(2);
}

// ===== Retirement Tests =====

#[test]
fn test_retirement_corpus_calculator() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "corpus",
        "--monthly-expense", "50000",
        "--current-age", "40",
        "--retire-age", "60",
        "--format", "json",
    ]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let corpus = result["corpus_needed"].as_f64().unwrap();
    assert!(corpus > 0.0);
    assert_eq!(result["current_age"].as_i64().unwrap(), 40);
    assert_eq!(result["retire_age"].as_i64().unwrap(), 60);
    assert_eq!(result["years_to_retirement"].as_i64().unwrap(), 20);
    assert_eq!(result["years_in_retirement"].as_i64().unwrap(), 25);
    assert!(result["monthly_expense_at_retirement"].as_f64().unwrap() > 50000.0);
}

#[test]
fn test_retirement_withdraw_simulator() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "withdraw",
        "--corpus", "20000000",
        "--rate", "4",
        "--years", "30",
        "--format", "json",
    ]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["corpus"].as_f64().unwrap(), 20000000.0);
    assert_eq!(result["withdrawal_rate_pct"].as_f64().unwrap(), 4.0);
    assert_eq!(result["annual_withdrawal"].as_f64().unwrap(), 800000.0);
    assert!(result["schedule"].as_array().unwrap().len() >= 1);
    assert_eq!(result["schedule"].as_array().unwrap()[0]["year"].as_i64().unwrap(), 1);
}

#[test]
fn test_retirement_score() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "score",
        "--monthly-expense", "50000",
        "--current-age", "40",
        "--retire-age", "60",
        "--format", "json",
    ]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(result["corpus_needed"].as_f64().unwrap() > 0.0);
    assert!(result["readiness_pct"].as_f64().unwrap() >= 0.0);
    assert!(result["readiness_pct"].as_f64().unwrap() <= 100.0);
    assert!(result["shortfall"].as_f64().unwrap() >= 0.0);
}

#[test]
fn test_retirement_score_default_expense() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "score", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["monthly_expense"].as_f64().unwrap(), 50000.0);
}

#[test]
fn test_retirement_plan_create_and_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "plan", "create",
        "--id", "rp-test",
        "--monthly-expense", "60000",
        "--current-age", "45",
        "--retire-age", "65",
        "--life-expectancy", "90",
        "--inflation", "7.0",
        "--expected-return", "9.0",
    ]);
    cmd.assert().success()
        .stdout(predicate::str::contains("Retirement plan created"));

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "plan", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let plans: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0]["id"], "rp-test");
    assert_eq!(plans[0]["monthly_expense"].as_f64().unwrap(), 60000.0);
    assert_eq!(plans[0]["current_age"].as_i64().unwrap(), 45);
}

#[test]
fn test_retirement_plan_get_and_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "plan", "create",
        "--id", "rp-del",
        "--monthly-expense", "40000",
        "--current-age", "35",
        "--retire-age", "55",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "plan", "get", "rp-del", "--format", "json"]);
    let output = cmd.output().unwrap();
    let plan: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["id"], "rp-del");

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "plan", "delete", "rp-del"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("Retirement plan rp-del deleted"));

    let mut cmd = dokfin(&dir);
    cmd.args(["retirement", "plan", "get", "rp-del", "--format", "json"]);
    cmd.assert().code(2);
}

#[test]
fn test_retirement_plan_duplicate_fails() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "plan", "create",
        "--id", "dup-test",
        "--monthly-expense", "30000",
        "--current-age", "30",
        "--retire-age", "60",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args([
        "retirement", "plan", "create",
        "--id", "dup-test",
        "--monthly-expense", "30000",
        "--current-age", "30",
        "--retire-age", "60",
    ]);
    cmd.assert().code(2);
}

#[test]
fn test_epfo_sync_import() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let csv_path = dir.path().join("epfo.csv");
    std::fs::write(&csv_path, "Date,Description,Amount,Balance\n\
        2024-01-01,Employee Contribution,3000,80000\n\
        2024-01-01,Employer Contribution,3000,86000\n\
        2024-03-31,Interest,1200,87200\n").unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["sync", "epfo", csv_path.to_str().unwrap(), "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["transactions"].as_u64().unwrap(), 3);
    assert_eq!(result["total_employee_contribution"].as_f64().unwrap(), 3000.0);
    assert_eq!(result["total_employer_contribution"].as_f64().unwrap(), 3000.0);
    assert_eq!(result["current_balance"].as_f64().unwrap(), 87200.0);
}

// ===== Tax Tests =====

#[test]
fn test_tax_capital_gains_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "capital-gains", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["stcg_total"].as_f64().unwrap(), 0.0);
    assert_eq!(result["ltcg_total"].as_f64().unwrap(), 0.0);
    assert!(result["gains"].as_array().unwrap().is_empty());
}

#[test]
fn test_tax_capital_gains_fifo() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();

    conn.execute("INSERT INTO holdings (id, entity_id, type, symbol, name, quantity, avg_price)
        VALUES ('hold-infy', NULL, 'stock', 'INFY', 'Infosys', 100.0, 1500.0)", []).unwrap();
    conn.execute("INSERT INTO stock_transactions (holding_id, transaction_type, quantity, price, transaction_date)
        VALUES ('hold-infy', 'buy', 100.0, 1500.0, '2023-01-01')", []).unwrap();
    conn.execute("INSERT INTO stock_transactions (holding_id, transaction_type, quantity, price, transaction_date)
        VALUES ('hold-infy', 'sell', 50.0, 2000.0, '2024-06-01')", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "capital-gains", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["gains"].as_array().unwrap().len(), 1);
    assert_eq!(result["ltcg_total"].as_f64().unwrap(), 25000.0);
    assert!(result["gains"][0]["is_long_term"].as_bool().unwrap());
}

#[test]
fn test_tax_check80c_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "check80c", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["limit"].as_f64().unwrap(), 150000.0);
}

#[test]
fn test_tax_check80c_with_ppf() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute("INSERT INTO ppf_accounts (id, entity_id, account_no, bank_post_office, opened_date, maturity_date, extended_count, extension_type, current_balance, annual_contribution)
        VALUES ('ppf-t1', NULL, 'PPF001', 'SBI', '2020-01-01', '2035-01-01', 0, 'none', 75000.0, 150000.0)", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "check80c", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(result["used"]["total"].as_f64().unwrap() >= 15000.0);
}

#[test]
fn test_tax_itr_estimate_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "itr", "estimate", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["gross_income"].as_f64().unwrap(), 0.0);
    assert!(result["recommended"].as_str().unwrap().contains("Regime"));
}

#[test]
fn test_tax_tds_list_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "tds", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(result["tds_entries"].as_array().unwrap().is_empty());
}

#[test]
fn test_tax_tds_list_with_data() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();

    conn.execute("INSERT INTO books (id, name, entity_id) VALUES ('b1', 'TestBook', NULL)", []).unwrap();
    conn.execute("INSERT INTO accounts (id, book_id, name, type) VALUES ('acc-bank', 'b1', 'Bank', 'asset')", []).unwrap();
    conn.execute("INSERT INTO accounts (id, book_id, name, type) VALUES ('acc-tds', 'b1', 'TDS Receivable', 'asset')", []).unwrap();
    conn.execute("INSERT INTO accounts (id, book_id, name, type) VALUES ('acc-income', 'b1', 'Interest Income', 'income')", []).unwrap();

    conn.execute("INSERT INTO entries (id, book_id, date, narration) VALUES (1, 'b1', '2025-01-15', 'Interest with TDS')", []).unwrap();
    conn.execute("INSERT INTO entry_lines (entry_id, account_id, amount, side, tds_section) VALUES (1, 'acc-bank', 9000.0, 'debit', NULL)", []).unwrap();
    conn.execute("INSERT INTO entry_lines (entry_id, account_id, amount, side, tds_section) VALUES (1, 'acc-tds', 1000.0, 'debit', '194A')", []).unwrap();
    conn.execute("INSERT INTO entry_lines (entry_id, account_id, amount, side, tds_section) VALUES (1, 'acc-income', 10000.0, 'credit', NULL)", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["tax", "tds", "--fy", "2024-25", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let entries = result["tds_entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["tds_section"], "194A");
    assert_eq!(entries[0]["total"].as_f64().unwrap(), 1000.0);
}

// ===== Backup Tests =====

#[test]
fn test_backup_create_and_list() {
    let dir = tempdir().unwrap();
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
    let found = backups.iter().any(|b| b["filename"].as_str().unwrap().contains("test-backup"));
    assert!(found, "test-backup not found in backup list");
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
fn test_backup_create_custom_dest() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let custom_path = dir.path().join("my-backup.db");

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "create", "--dest", custom_path.to_str().unwrap(), "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    assert!(custom_path.exists());
}

#[test]
fn test_backup_restore() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "create", "--id", "e1", "--name", "Test", "--type", "individual"]);
    cmd.assert().success();

    let backup_path = dir.path().join("pre-restore.db");
    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "create", "--dest", backup_path.to_str().unwrap()]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["entity", "get", "e1", "--format", "json"]);
    cmd.assert().code(0);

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
    cmd.args(["backup", "create", "--dest", backup_path.to_str().unwrap()]);
    cmd.assert().success();
    assert!(backup_path.exists());

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "delete", backup_path.to_str().unwrap()]);
    cmd.assert().success();
    assert!(!backup_path.exists());
}

// ===== SIP Tests =====

#[test]
fn test_sip_create_and_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute("INSERT INTO holdings (id, entity_id, type, name, quantity, avg_price)
        VALUES ('mf-test', NULL, 'mf', 'Test Fund', 100.0, 50.0)", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args([
        "sip", "create",
        "--id", "sip-test",
        "--holding", "mf-test",
        "--amount", "5000",
        "--frequency", "monthly",
        "--sip-date", "10",
        "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let sips: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(sips.len(), 1);
    assert_eq!(sips[0]["id"], "sip-test");
    assert_eq!(sips[0]["amount"].as_f64().unwrap(), 5000.0);
}

#[test]
fn test_sip_get_and_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute("INSERT INTO holdings (id, entity_id, type, name, quantity, avg_price)
        VALUES ('mf-test', NULL, 'mf', 'Test Fund', 100.0, 50.0)", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "create", "--id", "sip-del", "--holding", "mf-test",
        "--amount", "3000", "--frequency", "monthly", "--sip-date", "5", "--start-date", "2026-01-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "get", "sip-del", "--format", "json"]);
    let output = cmd.output().unwrap();
    let sip: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(sip["id"], "sip-del");

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "delete", "sip-del"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "get", "sip-del", "--format", "json"]);
    cmd.assert().code(2);
}

#[test]
fn test_sip_calendar() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute("INSERT INTO holdings (id, entity_id, type, name, quantity, avg_price)
        VALUES ('mf-cal', NULL, 'mf', 'Calendar Fund', 100.0, 50.0)", []).unwrap();

    // SIP on the 15th, started earlier, active
    conn.execute("INSERT INTO sip_configs (id, holding_id, amount, frequency, sip_date, start_date, status)
        VALUES ('sip-cal', 'mf-cal', 5000.0, 'monthly', 15, '2026-01-01', 'active')", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "calendar", "--month", "2026-06", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let calendar: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(calendar.len(), 1);
    assert_eq!(calendar[0]["sip_id"], "sip-cal");
    assert!(calendar[0]["next_date"].as_str().unwrap().contains("2026-06-15"));
}

#[test]
fn test_sip_record() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute("INSERT INTO holdings (id, entity_id, type, name, quantity, avg_price)
        VALUES ('mf-rec', NULL, 'mf', 'Record Fund', 100.0, 50.0)", []).unwrap();

    conn.execute("INSERT INTO sip_configs (id, holding_id, amount, frequency, sip_date, start_date, status)
        VALUES ('sip-rec', 'mf-rec', 5000.0, 'monthly', 10, '2026-01-01', 'active')", []).unwrap();

    // Record SIP with NAV
    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "record", "--sip", "sip-rec", "--nav", "100", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["nav"].as_f64().unwrap(), 100.0);
    assert_eq!(result["units_added"].as_f64().unwrap(), 50.0);

    // Verify holding updated
    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "get", "mf-rec", "--format", "json"]);
    let output = cmd.output().unwrap();
    let holding: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(holding["quantity"].as_f64().unwrap(), 150.0);
}

#[test]
fn test_sip_duplicate_fails() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute("INSERT INTO holdings (id, entity_id, type, name, quantity, avg_price)
        VALUES ('mf-dup', NULL, 'mf', 'Dup Fund', 0.0, 50.0)", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "create", "--id", "dup-sip", "--holding", "mf-dup",
        "--amount", "1000", "--frequency", "monthly", "--sip-date", "1", "--start-date", "2026-01-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "create", "--id", "dup-sip", "--holding", "mf-dup",
        "--amount", "1000", "--frequency", "monthly", "--sip-date", "1", "--start-date", "2026-01-01"]);
    cmd.assert().code(2);
}

#[test]
fn test_sip_nav_set() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute("INSERT INTO holdings (id, entity_id, type, name, quantity, avg_price)
        VALUES ('mf-nav', NULL, 'mf', 'NAV Fund', 0.0, 0.0)", []).unwrap();

    let mut cmd = dokfin(&dir);
    cmd.args(["sip", "nav", "--holding", "mf-nav", "--date", "2026-06-15", "--nav", "125.5"]);
    cmd.assert().success();

    let nav: f64 = conn.query_row(
        "SELECT nav FROM nav_history WHERE holding_id = 'mf-nav' AND date = '2026-06-15'",
        [], |row| row.get(0),
    ).unwrap();
    assert_eq!(nav, 125.5);
}

#[test]
fn test_backup_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["backup", "delete", "/nonexistent/backup.db"]);
    cmd.assert().code(3);
}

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

#[test]
fn test_config_seed_demo_budget_contributions_and_chit() {
    let dir = tempdir().unwrap();
    let db_path = test_db_path(&dir);

    let mut cmd = Command::cargo_bin("dokfin").unwrap();
    cmd.arg("-D").arg(db_path.to_str().unwrap());
    cmd.args(["config", "seed-demo", "--force"]);
    cmd.assert().success();

    // budget_contributions: seed data must be readable through the real (migration) schema
    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "contributions", "budget-priya-wedding", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let contributions: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let rows = contributions.as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["contributor"], "entity-bhupendra");
    assert_eq!(rows[0]["amount"], 1000000.0);

    // chit_funds: seed data must satisfy the migration's NOT NULL total_members column
    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let funds: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(funds[0]["id"], "chit-vadodara-1");
    assert_eq!(funds[0]["total_members"], 4);

    // tables the migration adds that seed.sql never created must exist and be queryable
    for args in [
        vec!["sip", "list"],
        vec!["retirement", "plan", "list"],
        vec!["snapshot", "list"],
    ] {
        let mut cmd = dokfin(&dir);
        cmd.args(&args).arg("--format").arg("json");
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{:?} failed: {}", args, String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn test_budget_contribute_on_fresh_db() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "budget", "create",
            "--id", "budget-wedding",
            "--name", "Priya Wedding",
            "--period-type", "event",
            "--total", "1500000",
            "--start-date", "2023-01-01",
        ])
        .assert()
        .success();

    dokfin(&dir)
        .args([
            "budget", "contribute",
            "--budget-id", "budget-wedding",
            "--contributor", "entity-bhupendra",
            "--amount", "1000000",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Contribution recorded"));
}

#[test]
fn test_budget_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "budget", "create", "--id", "b1", "--name", "Groceries", "--period-type", "monthly",
        "--total", "10000", "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "update", "b1", "--name", "Groceries Updated", "--total", "12000"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let budgets: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0]["name"], "Groceries Updated");
    assert_eq!(budgets[0]["total_limit"], 12000.0);
}

#[test]
fn test_budget_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_budget_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "budget", "create", "--id", "b1", "--name", "Groceries", "--period-type", "monthly",
        "--total", "10000", "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "delete", "b1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let budgets: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(budgets.len(), 0);
}

#[test]
fn test_budget_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "delete", "missing"]);
    cmd.assert().code(2);
}

#[test]
fn test_expense_split_create_and_settle() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "expense", "create",
            "--id", "split-goa",
            "--name", "Goa Trip",
            "--total", "12000",
            "--paid-by", "Jay",
            "--date", "2025-05-01",
            "--member", "Jay:4000",
            "--member", "Priya:4000",
            "--member", "Rina:4000",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Expense split created"));

    let mut cmd = dokfin(&dir);
    cmd.args(["expense", "show", "split-goa", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    let lines: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(lines.len(), 3);

    dokfin(&dir)
        .args(["expense", "settle", "split-goa"])
        .assert()
        .success();
}

#[test]
fn test_chit_create_member_auction() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "chit", "create",
            "--id", "chit-shah",
            "--name", "Shah Chit",
            "--monthly-amount", "5000",
            "--total-members", "20",
            "--total-months", "20",
            "--start-date", "2024-01-01",
        ])
        .assert()
        .success();

    dokfin(&dir)
        .args([
            "chit", "add-member", "chit-shah",
            "--name", "Bhupendra",
            "--contribution", "5000",
        ])
        .assert()
        .success();

    dokfin(&dir)
        .args([
            "chit", "auction", "chit-shah",
            "--month", "1",
            "--winner", "Vipul",
            "--bid", "45000",
            "--dividend", "250",
        ])
        .assert()
        .success();

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "auctions", "chit-shah", "--format", "json"]);
    let output = cmd.output().unwrap();
    let auctions: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(auctions.len(), 1);
    assert_eq!(auctions[0]["winner_name"], "Vipul");
}

#[test]
fn test_chit_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "chit", "create", "--id", "c1", "--name", "Vadodara Chit", "--monthly-amount", "5000",
        "--total-members", "20", "--total-months", "20", "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "update", "c1", "--name", "Vadodara Chit Updated", "--monthly-amount", "6000"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let chits: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(chits.len(), 1);
    assert_eq!(chits[0]["name"], "Vadodara Chit Updated");
    assert_eq!(chits[0]["monthly_amount"], 6000.0);
    // untouched field survives a partial update
    assert_eq!(chits[0]["total_members"], 20);
}

#[test]
fn test_chit_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_chit_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args([
        "chit", "create", "--id", "c1", "--name", "Vadodara Chit", "--monthly-amount", "5000",
        "--total-members", "20", "--total-months", "20", "--start-date", "2026-01-01",
    ]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "delete", "c1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let chits: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(chits.len(), 0);
}

#[test]
fn test_chit_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["chit", "delete", "missing"]);
    cmd.assert().code(2);
}

#[test]
fn test_budget_contribute_summary() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "budget", "create",
            "--id", "budget-wedding",
            "--name", "Wedding",
            "--period-type", "event",
            "--total", "1500000",
            "--start-date", "2023-01-01",
        ])
        .assert()
        .success();

    for (who, amt) in [("entity-bhupendra", "1000000"), ("entity-vipul", "350000")] {
        dokfin(&dir)
            .args([
                "budget", "contribute",
                "--budget-id", "budget-wedding",
                "--contributor", who,
                "--amount", amt,
            ])
            .assert()
            .success();
    }

    let mut cmd = dokfin(&dir);
    cmd.args(["budget", "contributions", "budget-wedding", "--format", "json"]);
    cmd.assert().success();
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&cmd.output().unwrap().stdout).unwrap();
    assert_eq!(rows.len(), 2);
    let total: f64 = rows.iter().filter_map(|r| r["amount"].as_f64()).sum();
    assert_eq!(total, 1350000.0);
}

#[test]
fn test_asset_pledge_add_and_list() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args([
            "entity", "create",
            "--id", "entity-test",
            "--name", "Test User",
            "--type", "individual",
        ])
        .assert()
        .success();

    let db_path = test_db_path(&dir);
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    conn.execute(
        "INSERT INTO loans (id, entity_id, type, lender, principal, rate_pa, tenure_months, start_date, emi, remaining_principal, status) \
         VALUES ('loan-gold', 'entity-test', 'gold', 'BOB', 500000.0, 12.0, 24, '2024-01-01', 23500.0, 500000.0, 'active')",
        [],
    )
    .unwrap();

    dokfin(&dir)
        .args([
            "portfolio", "pledge", "add",
            "--loan-id", "loan-gold",
            "--asset-type", "gold",
            "--asset-id", "gold-bangles-120g",
            "--description", "Kokila wedding bangles pledged",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Pledge pledge-"));

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "pledge", "list"]);
    cmd.assert().success();
    let stdout = String::from_utf8(cmd.output().unwrap().stdout).unwrap();
    let rows: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["asset_type"], "gold");
}

#[test]
fn test_cross_book_list_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    dokfin(&dir)
        .args(["ledger", "book", "create", "--id", "book-a", "--name", "Book A"])
        .assert()
        .success();
    dokfin(&dir)
        .args(["ledger", "book", "create", "--id", "book-b", "--name", "Book B"])
        .assert()
        .success();

    let mut cmd = dokfin(&dir);
    cmd.args(["ledger", "entry", "cross-book"]);
    cmd.assert().success();
    let stdout = String::from_utf8(cmd.output().unwrap().stdout).unwrap();
    let rows: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert!(rows.as_array().unwrap().is_empty());
}

#[test]
fn test_serve_exec_and_schema() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);
    let port = 58234;

    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_dokfin"))
        .arg("-D").arg(test_db_path(&dir).to_str().unwrap())
        .arg("serve").arg("--port").arg(port.to_string())
        .spawn().unwrap();

    let base = format!("http://127.0.0.1:{port}");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if ureq::get(&format!("{base}/api/schema")).call().is_ok() {
            break;
        }
        if std::time::Instant::now() > deadline {
            child.kill().ok();
            panic!("dokfin serve did not become ready in time");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    let create_body = ureq::post(&format!("{base}/api/exec"))
        .send_json(serde_json::json!({"args": ["entity", "create", "--id", "srv-e1", "--name", "Srv Test", "--type", "individual"]}))
        .unwrap()
        .into_string()
        .unwrap();
    assert!(create_body.contains("created successfully"));

    let list: serde_json::Value = ureq::post(&format!("{base}/api/exec"))
        .send_json(serde_json::json!({"args": ["entity", "list"]}))
        .unwrap()
        .into_json()
        .unwrap();
    assert_eq!(list[0]["id"], "srv-e1");

    let schema: serde_json::Value = ureq::get(&format!("{base}/api/schema")).call().unwrap().into_json().unwrap();
    assert_eq!(schema["name"], "dokfin");
    assert!(schema["subcommands"].as_array().unwrap().iter().any(|s| s["name"] == "entity"));

    // /api/upload: hand-build a multipart body since ureq has no multipart helper.
    let csv = "Date,Description,Amount,Balance\n2025-04-01,Employee Contribution,5000,50000\n2025-04-01,Employer Contribution,5000,55000\n";
    let boundary = "dokfintestboundary";
    let mut body = Vec::new();
    body.extend_from_slice(format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"args\"\r\n\r\n{}\r\n",
        serde_json::to_string(&["sync", "epfo"]).unwrap()
    ).as_bytes());
    body.extend_from_slice(format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"passbook.csv\"\r\nContent-Type: text/csv\r\n\r\n{csv}\r\n"
    ).as_bytes());
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    let upload: serde_json::Value = ureq::post(&format!("{base}/api/upload"))
        .set("content-type", &format!("multipart/form-data; boundary={boundary}"))
        .send_bytes(&body)
        .unwrap()
        .into_json()
        .unwrap();
    assert_eq!(upload["transactions"], 2);
    assert_eq!(upload["total_employee_contribution"], 5000.0);

    child.kill().ok();
}

#[test]
fn test_holding_update() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "add", "--id", "h1", "--name", "Infosys", "--type", "stock", "--quantity", "10", "--avg-price", "1500"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "update", "h1", "--name", "Infosys Ltd", "--quantity", "15"]);
    cmd.assert().success()
        .stdout(predicate::str::contains("updated"));

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "get", "h1", "--format", "json"]);
    let output = cmd.output().unwrap();
    let holding: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(holding["name"], "Infosys Ltd");
    assert_eq!(holding["quantity"], 15.0);
    // untouched field survives a partial update
    assert_eq!(holding["avg_price"], 1500.0);
}

#[test]
fn test_holding_update_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "update", "missing", "--name", "X"]);
    cmd.assert().code(2);
}

#[test]
fn test_holding_delete() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "add", "--id", "h1", "--name", "Infosys", "--type", "stock", "--quantity", "10", "--avg-price", "1500"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "delete", "h1"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "list", "--format", "json"]);
    let output = cmd.output().unwrap();
    let holdings: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(holdings.len(), 0);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "get", "h1"]);
    cmd.assert().code(2);
}

#[test]
fn test_holding_delete_not_found() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["portfolio", "holding", "delete", "missing"]);
    cmd.assert().code(2);
}

#[test]
fn test_config_set_and_show() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "set", "--fiscal-year-start", "2024-11-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "show"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let settings: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(settings["fiscal_year_start"], "2024-11-01");
}

#[test]
fn test_config_show_empty() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "show"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let settings: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(settings, serde_json::json!({}));
}

#[test]
fn test_config_set_upsert() {
    let dir = tempdir().unwrap();
    init_test_db(&dir);

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "set", "--fiscal-year-start", "2024-04-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "set", "--fiscal-year-start", "2024-11-01"]);
    cmd.assert().success();

    let mut cmd = dokfin(&dir);
    cmd.args(["config", "show"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());

    let settings: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(settings, serde_json::json!({"fiscal_year_start": "2024-11-01"}));
}
