PRAGMA journal_mode=WAL;
PRAGMA foreign_keys=ON;

CREATE TABLE IF NOT EXISTS entities (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK(type IN ('individual','huf','company','trust')),
    pan TEXT,
    aadhaar TEXT,
    dob TEXT,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','deceased','dissolved','dormant')),
    dod TEXT,
    parent_entity_id TEXT REFERENCES entities(id),
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS entity_members (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_id TEXT NOT NULL REFERENCES entities(id),
    member_entity_id TEXT NOT NULL REFERENCES entities(id),
    role TEXT NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS books (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    currency TEXT DEFAULT 'INR',
    fiscal_year_start TEXT DEFAULT '04-01',
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY,
    book_id TEXT NOT NULL REFERENCES books(id),
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK(type IN ('asset','liability','income','expense','equity')),
    parent_id TEXT REFERENCES accounts(id),
    meta_json TEXT,
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    book_id TEXT NOT NULL REFERENCES books(id),
    date TEXT NOT NULL,
    narration TEXT,
    is_reversal INTEGER DEFAULT 0,
    reverses_entry_id INTEGER REFERENCES entries(id),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS entry_lines (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entry_id INTEGER NOT NULL REFERENCES entries(id),
    account_id TEXT NOT NULL REFERENCES accounts(id),
    amount REAL NOT NULL,
    side TEXT NOT NULL CHECK(side IN ('debit','credit')),
    tds_section TEXT,
    linked_transaction_id TEXT,
    meta_json TEXT
);

CREATE TABLE IF NOT EXISTS holdings (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    type TEXT NOT NULL CHECK(type IN ('stock','mf','fd','ppf','nps','bond','crypto','esop','chit','sgb')),
    symbol TEXT,
    name TEXT NOT NULL,
    quantity REAL,
    avg_price REAL,
    buy_date TEXT,
    broker TEXT,
    owner_entity_id TEXT REFERENCES entities(id),
    ownership_type TEXT DEFAULT 'sole' CHECK(ownership_type IN ('sole','joint','huf')),
    joint_owners_json TEXT,
    goal_id TEXT,
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS gold_holdings (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    form TEXT NOT NULL CHECK(form IN ('physical','sgb','etf','digital')),
    owner_entity_id TEXT REFERENCES entities(id),
    description TEXT,
    grams REAL NOT NULL,
    purity TEXT DEFAULT '22K' CHECK(purity IN ('24K','22K','18K','14K')),
    gold_rate_per_gram_on_date REAL,
    making_charges REAL DEFAULT 0,
    making_charges_percent REAL DEFAULT 0,
    gst_on_making REAL DEFAULT 0,
    total_paid REAL,
    buy_date TEXT,
    pledged INTEGER DEFAULT 0,
    location TEXT,
    streedhan INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS fno_positions (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    symbol TEXT NOT NULL,
    instrument TEXT NOT NULL CHECK(instrument IN ('fut','ce','pe')),
    strike REAL,
    expiry TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    buy_price REAL,
    buy_date TEXT,
    current_price REAL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','exited','expired')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS loans (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    type TEXT NOT NULL CHECK(type IN ('home','car','personal','business','gold','education')),
    lender TEXT NOT NULL,
    principal REAL NOT NULL,
    rate_pa REAL NOT NULL,
    tenure_months INTEGER NOT NULL,
    start_date TEXT NOT NULL,
    emi REAL,
    remaining_principal REAL,
    grace_days INTEGER DEFAULT 5,
    late_fee_fixed REAL DEFAULT 0,
    late_fee_percent REAL DEFAULT 0,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','closed','defaulted')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS policies (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    type TEXT NOT NULL CHECK(type IN ('life','health','vehicle','term','ulip','annuity')),
    provider TEXT NOT NULL,
    policy_no TEXT NOT NULL,
    sum_assured REAL,
    premium REAL NOT NULL,
    premium_frequency TEXT NOT NULL CHECK(premium_frequency IN ('monthly','quarterly','half-yearly','yearly','single')),
    start_date TEXT NOT NULL,
    maturity_date TEXT,
    premium_payer_entity_id TEXT REFERENCES entities(id),
    nominee_name TEXT,
    nominee_relation TEXT,
    nominee_entity_id TEXT REFERENCES entities(id),
    status TEXT DEFAULT 'active' CHECK(status IN ('active','matured','lapsed','surrendered','claimed')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS premium_payments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    policy_id TEXT NOT NULL REFERENCES policies(id),
    due_date TEXT NOT NULL,
    paid_date TEXT,
    amount REAL NOT NULL,
    status TEXT DEFAULT 'pending' CHECK(status IN ('pending','paid','missed','grace')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS properties (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK(type IN ('plot','flat','commercial','agricultural','shop','office')),
    address TEXT,
    buy_date TEXT,
    buy_price REAL,
    current_value REAL,
    area_sqft REAL,
    ownership_json TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS family_members (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    pan TEXT,
    dob TEXT,
    relation TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','deceased','moved_out')),
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS documents (
    id TEXT PRIMARY KEY,
    file_path TEXT NOT NULL,
    original_name TEXT,
    category TEXT NOT NULL CHECK(category IN ('identity','property','tax','insurance','loan','invoice','investment','other')),
    entity_id TEXT REFERENCES entities(id),
    added_date TEXT DEFAULT (datetime('now')),
    encrypted INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS document_tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    document_id TEXT NOT NULL REFERENCES documents(id),
    tag TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS document_reminders (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    document_id TEXT NOT NULL REFERENCES documents(id),
    reminder_type TEXT NOT NULL CHECK(reminder_type IN ('renewal','expiry','review')),
    due_date TEXT NOT NULL,
    notified INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS budgets (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    period_type TEXT NOT NULL CHECK(period_type IN ('monthly','yearly','event','festival','custom')),
    total_limit REAL NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    template TEXT,
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS budget_categories (
    id TEXT PRIMARY KEY,
    budget_id TEXT NOT NULL REFERENCES budgets(id),
    name TEXT NOT NULL,
    category_limit REAL NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS budget_actuals (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    budget_category_id TEXT NOT NULL REFERENCES budget_categories(id),
    month TEXT NOT NULL,
    amount REAL NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS invoices (
    id TEXT PRIMARY KEY,
    book_id TEXT REFERENCES books(id),
    invoice_no TEXT NOT NULL,
    customer_name TEXT NOT NULL,
    customer_gstin TEXT,
    invoice_date TEXT NOT NULL,
    due_date TEXT,
    total_amount REAL NOT NULL,
    status TEXT DEFAULT 'pending' CHECK(status IN ('pending','paid','overdue','cancelled')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS invoice_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    invoice_id TEXT NOT NULL REFERENCES invoices(id),
    description TEXT NOT NULL,
    hsn_code TEXT,
    quantity REAL DEFAULT 1,
    rate REAL NOT NULL,
    taxable_value REAL,
    cgst_percent REAL DEFAULT 0,
    sgst_percent REAL DEFAULT 0,
    igst_percent REAL DEFAULT 0,
    amount REAL NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS goals (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    target_amount REAL NOT NULL,
    current_amount REAL DEFAULT 0,
    target_date TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','achieved','cancelled')),
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS stock_transactions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    holding_id TEXT NOT NULL REFERENCES holdings(id),
    transaction_type TEXT NOT NULL CHECK(transaction_type IN ('buy','sell','bonus','split','dividend')),
    quantity REAL NOT NULL,
    price REAL,
    transaction_date TEXT NOT NULL,
    settlement_date TEXT,
    settlement_status TEXT DEFAULT 'settled' CHECK(settlement_status IN ('pending','settled','failed')),
    charges REAL DEFAULT 0,
    broker TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS ppf_accounts (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    account_no TEXT NOT NULL,
    bank_post_office TEXT NOT NULL,
    opened_date TEXT NOT NULL,
    maturity_date TEXT NOT NULL,
    extended_count INTEGER DEFAULT 0,
    extension_type TEXT CHECK(extension_type IN ('with_contribution','without_contribution','none')),
    current_balance REAL NOT NULL,
    annual_contribution REAL,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS corporate_actions (
    id TEXT PRIMARY KEY,
    holding_id TEXT REFERENCES holdings(id),
    action_type TEXT NOT NULL CHECK(action_type IN ('bonus','split','rights','dividend','buyback','merger')),
    ratio TEXT,
    ex_date TEXT NOT NULL,
    record_date TEXT,
    applied INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS entity_references (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    doc_id TEXT NOT NULL REFERENCES documents(id),
    field_name TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_entries_book_date ON entries(book_id, date);
CREATE INDEX IF NOT EXISTS idx_entry_lines_entry ON entry_lines(entry_id);
CREATE INDEX IF NOT EXISTS idx_entry_lines_account ON entry_lines(account_id);
CREATE INDEX IF NOT EXISTS idx_holdings_entity ON holdings(entity_id);
CREATE INDEX IF NOT EXISTS idx_gold_owner ON gold_holdings(owner_entity_id);
CREATE INDEX IF NOT EXISTS idx_policies_entity ON policies(entity_id);
CREATE INDEX IF NOT EXISTS idx_premium_due ON premium_payments(due_date, status);
CREATE INDEX IF NOT EXISTS idx_documents_category ON documents(category);
CREATE INDEX IF NOT EXISTS idx_doc_tags_tag ON document_tags(tag);

CREATE TABLE IF NOT EXISTS insurance_claims (
    id TEXT PRIMARY KEY,
    policy_id TEXT NOT NULL REFERENCES policies(id),
    claim_type TEXT NOT NULL CHECK(claim_type IN ('cashless','reimbursement','maturity','death')),
    hospital_name TEXT,
    admission_date TEXT,
    discharge_date TEXT,
    total_bill REAL,
    claimed_amount REAL,
    approved_amount REAL DEFAULT 0,
    cashless_amount REAL DEFAULT 0,
    reimbursement_amount REAL DEFAULT 0,
    out_of_pocket REAL DEFAULT 0,
    status TEXT DEFAULT 'filed' CHECK(status IN ('filed','approved','partially_approved','rejected','paid','pending')),
    filed_date TEXT,
    settled_date TEXT,
    narration TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS esop_grants (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    company_name TEXT NOT NULL,
    total_shares INTEGER NOT NULL,
    vested_shares INTEGER NOT NULL,
    exercised_shares INTEGER DEFAULT 0,
    strike_price REAL NOT NULL,
    fmv REAL NOT NULL,
    grant_date TEXT NOT NULL,
    vesting_start TEXT NOT NULL,
    vesting_schedule TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','fully_vested','exercised','expired')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS loan_repayments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    loan_id TEXT NOT NULL REFERENCES loans(id),
    date TEXT NOT NULL,
    amount REAL NOT NULL,
    principal_component REAL NOT NULL,
    interest_component REAL NOT NULL,
    is_prepayment INTEGER DEFAULT 0,
    late_fee REAL DEFAULT 0,
    status TEXT DEFAULT 'paid' CHECK(status IN ('paid','due','missed','late')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS rentals (
    id TEXT PRIMARY KEY,
    property_id TEXT NOT NULL REFERENCES properties(id),
    tenant_name TEXT NOT NULL,
    monthly_rent REAL NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    security_deposit REAL,
    rent_received_by_entity_id TEXT REFERENCES entities(id),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS net_worth_snapshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    taken_at TEXT NOT NULL DEFAULT (datetime('now')),
    label TEXT,
    total_assets REAL NOT NULL,
    total_liabilities REAL NOT NULL,
    net_worth REAL NOT NULL,
    breakdown TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS retirement_plans (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    monthly_expense REAL NOT NULL,
    current_age INTEGER NOT NULL,
    retire_age INTEGER NOT NULL,
    life_expectancy INTEGER NOT NULL,
    inflation REAL NOT NULL DEFAULT 6.0,
    expected_return REAL NOT NULL DEFAULT 8.0,
    corpus_needed REAL,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS sip_configs (
    id TEXT PRIMARY KEY,
    holding_id TEXT NOT NULL REFERENCES holdings(id),
    amount REAL NOT NULL,
    frequency TEXT NOT NULL CHECK(frequency IN ('monthly','quarterly')),
    sip_date INTEGER NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','paused','completed','cancelled')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS nav_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    holding_id TEXT NOT NULL REFERENCES holdings(id),
    date TEXT NOT NULL,
    nav REAL NOT NULL,
    UNIQUE(holding_id, date)
);

CREATE TABLE IF NOT EXISTS chit_funds (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    monthly_amount REAL NOT NULL,
    total_members INTEGER NOT NULL,
    total_months INTEGER NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    archived_at TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS chit_members (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chit_id TEXT NOT NULL REFERENCES chit_funds(id),
    member_name TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','won','defaulted')),
    monthly_contribution REAL NOT NULL,
    won_month INTEGER
);

CREATE TABLE IF NOT EXISTS chit_auctions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chit_id TEXT NOT NULL REFERENCES chit_funds(id),
    month INTEGER NOT NULL,
    winner_name TEXT NOT NULL,
    bid_amount REAL NOT NULL,
    dividend_per_member REAL
);

CREATE TABLE IF NOT EXISTS expense_splits (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    total_amount REAL NOT NULL,
    paid_by TEXT NOT NULL,
    date TEXT NOT NULL,
    status TEXT DEFAULT 'pending' CHECK(status IN ('pending','settled')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS expense_split_lines (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    split_id TEXT NOT NULL REFERENCES expense_splits(id),
    member_name TEXT NOT NULL,
    share_amount REAL NOT NULL,
    share_percent INTEGER,
    paid INTEGER DEFAULT 0
);

CREATE TABLE IF NOT EXISTS budget_contributions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    budget_id TEXT NOT NULL REFERENCES budgets(id),
    contributor TEXT NOT NULL,
    amount REAL NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS cross_book_refs (
    id TEXT PRIMARY KEY,
    from_book_id TEXT NOT NULL REFERENCES books(id),
    to_book_id TEXT NOT NULL REFERENCES books(id),
    from_entry_id INTEGER REFERENCES entries(id),
    to_entry_id INTEGER REFERENCES entries(id),
    amount REAL NOT NULL,
    narration TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS asset_pledges (
    id TEXT PRIMARY KEY,
    loan_id TEXT REFERENCES loans(id),
    asset_type TEXT NOT NULL,
    asset_id TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','released')),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT DEFAULT (datetime('now'))
);
