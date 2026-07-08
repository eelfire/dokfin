-- DokFin Demo Database: Shah Parivaar
-- Simulated current date: 2025-06-01
-- SQLite schema + Initial data

PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

-- ============================================================================
-- ENTITIES
-- ============================================================================
CREATE TABLE entities (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK(type IN ('individual','huf','company','trust')),
    pan TEXT,
    aadhaar TEXT,
    dob TEXT,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','deceased','dissolved','dormant')),
    dod TEXT,
    parent_entity_id TEXT REFERENCES entities(id),
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO entities VALUES
('entity-bhupendra',  'Bhupendra Shah',      'individual', 'BBAPS1234E', '1234-5678-9012', '1963-03-15', 'active', NULL, NULL, '2024-01-01'),
('entity-kokila',     'Kokila Shah',          'individual', NULL,          '2345-6789-0123', '1967-08-22', 'active', NULL, NULL, '2024-01-01'),
('entity-vipul',      'Vipul Shah',           'individual', 'BMQPS5678F', '3456-7890-1234', '1988-11-05', 'active', NULL, NULL, '2024-01-01'),
('entity-rina',       'Rina Shah',            'individual', 'CLRPS2468K', '4567-8901-2345', '1991-02-14', 'active', NULL, NULL, '2024-01-01'),
('entity-jay',        'Jay Shah',             'individual', 'BKFPS7890J', '5678-9012-3456', '1993-07-28', 'active', NULL, NULL, '2024-01-01'),
('entity-priya',      'Priya Patel',          'individual', 'CWLPP9012G', '6789-0123-4567', '1997-04-10', 'active', NULL, NULL, '2024-01-01'),
('entity-raman',      'Raman Shah',           'individual', 'AGRPS1357L', '7890-1234-5678', '1940-01-01', 'active', NULL, NULL, '2024-01-01'),
('entity-meera',      'Meera Shah',           'individual', NULL,          NULL,             '2013-09-12', 'active', NULL, NULL, '2024-01-01'),
('entity-aryan',      'Aryan Shah',           'individual', NULL,          NULL,             '2017-03-04', 'active', NULL, NULL, '2024-01-01'),
('entity-shah-huf',   'Shah HUF',             'huf',       'AADHS3456H', NULL,             NULL,          'active', NULL, NULL, '2024-01-01'),
('entity-vipul-ca',   'Vipul Shah & Associates', 'company', NULL,         NULL,             NULL,          'active', NULL, NULL, '2024-01-01'),
('entity-kirana',     'Shah General Stores',  'company',  NULL,           NULL,             NULL,          'active', NULL, NULL, '2024-01-01'),
('entity-priya-boutique', 'Priya''s Boutique', 'company', NULL,           NULL,             NULL,          'active', NULL, NULL, '2024-01-01');

-- Entity membership (family relations + HUF coparceners)
CREATE TABLE entity_members (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_id TEXT NOT NULL REFERENCES entities(id),
    member_entity_id TEXT NOT NULL REFERENCES entities(id),
    role TEXT NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO entity_members (entity_id, member_entity_id, role) VALUES
-- Family
('entity-bhupendra', 'entity-kokila',  'spouse'),
('entity-bhupendra', 'entity-vipul',   'son'),
('entity-bhupendra', 'entity-jay',     'son'),
('entity-bhupendra', 'entity-priya',   'daughter'),
('entity-bhupendra', 'entity-raman',   'father'),
('entity-vipul',     'entity-rina',    'spouse'),
('entity-vipul',     'entity-meera',   'daughter'),
('entity-vipul',     'entity-aryan',   'son'),
-- HUF
('entity-shah-huf',  'entity-bhupendra', 'karta'),
('entity-shah-huf',  'entity-vipul',     'coparcener'),
('entity-shah-huf',  'entity-jay',       'coparcener');

-- ============================================================================
-- BOOKS (one per entity/economic unit)
-- ============================================================================
CREATE TABLE books (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    currency TEXT DEFAULT 'INR',
    fiscal_year_start TEXT DEFAULT '04-01', -- 'MM-DD' format
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO books VALUES
('book-family',        NULL,                'Shah Family',     'INR', '04-01', '2024-01-01'),
('book-kirana',        'entity-kirana',     'General Stores',  'INR', '11-01', '2024-01-01'), -- Kartak Sud 1 ~Nov 1
('book-vipul-ca',      'entity-vipul-ca',   'CA Firm',         'INR', '04-01', '2024-01-01'),
('book-priya-boutique','entity-priya-boutique','Boutique',     'INR', '04-01', '2024-01-01'),
('book-shah-huf',      'entity-shah-huf',   'Shah HUF',        'INR', '04-01', '2024-01-01'),
('book-vipul-personal', NULL,               'Vipul Personal',  'INR', '04-01', '2024-01-01'),
('book-jay',           'entity-jay',        'Jay Personal',    'INR', '04-01', '2024-01-01');

-- ============================================================================
-- ACCOUNTS (shared schema: any account can belong to any book)
-- ============================================================================
CREATE TABLE accounts (
    id TEXT PRIMARY KEY,
    book_id TEXT NOT NULL REFERENCES books(id),
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK(type IN ('asset','liability','income','expense','equity')),
    parent_id TEXT REFERENCES accounts(id),
    meta_json TEXT, -- bank name, account number, branch, IFSC etc.
    created_at TEXT DEFAULT (datetime('now'))
);

-- Family book accounts
INSERT INTO accounts VALUES
('acct-family-bank-bob-sav',        'book-family', 'Bank:BoB:Savings',            'asset', NULL, '{"bank":"Bank of Baroda","acct_no":"12345678902","holder":"Bhupendra"}', '2024-01-01'),
('acct-family-bank-bob-joint',      'book-family', 'Bank:BoB:Joint',              'asset', NULL, '{"bank":"Bank of Baroda","acct_no":"12345678903","holder":"Bhupendra+Kokila"}', '2024-01-01'),
('acct-family-bank-hdfc-vipul',     'book-family', 'Bank:HDFC:Vipul',             'asset', NULL, '{"bank":"HDFC","acct_no":"50100234567","holder":"Vipul"}', '2024-01-01'),
('acct-family-bank-hdfc-joint-vr',  'book-family', 'Bank:HDFC:VipulRina',        'asset', NULL, '{"bank":"HDFC","acct_no":"50100234568","holder":"Vipul+Rina"}', '2024-01-01'),
('acct-family-bank-hdfc-rina',      'book-family', 'Bank:HDFC:Rina',             'asset', NULL, '{"bank":"HDFC","acct_no":"50100555123","holder":"Rina"}', '2024-01-01'),
('acct-family-bank-sbi-priya',      'book-family', 'Bank:SBI:Priya',             'asset', NULL, '{"bank":"SBI","acct_no":"30012345678","holder":"Priya"}', '2024-01-01'),
('acct-family-bank-jay',            'book-family', 'Bank:Jay:Primary',          'asset', NULL, '{"bank":"HDFC","acct_no":"60100987654","holder":"Jay"}', '2024-01-01'),
('acct-family-cash-home',           'book-family', 'Cash:Home:Tijaori',          'asset', NULL, '{"description":"Cash in iron safe at home"}', '2024-01-01'),
('acct-family-receivable-udhaar',   'book-family', 'Receivable:Udhaar',          'asset', NULL, NULL, '2024-01-01'),
('acct-family-tds-receivable',      'book-family', 'TDS:Receivable',             'asset', NULL, NULL, '2024-01-01'),
('acct-family-home-loan',           'book-family', 'Loan:Home:VipulRina',       'liability', NULL, '{"lender":"HDFC","principal":4000000,"rate":8.5,"tenure":240,"start":"2022-01-15","emi":34700}', '2024-01-01'),
('acct-family-car-loan',            'book-family', 'Loan:Car:Vipul',            'liability', NULL, '{"lender":"HDFC","principal":800000,"rate":9.2,"tenure":60,"start":"2023-03-10","emi":16700}', '2024-01-01'),
('acct-family-income-salary-rina',  'book-family', 'Income:Salary:Rina',        'income',  NULL, NULL, '2024-01-01'),
('acct-family-income-tuition',      'book-family', 'Income:Tuition:Rina',       'income',  NULL, NULL, '2024-01-01'),
('acct-family-income-remittance',   'book-family', 'Income:Remittance:Jay',     'income',  NULL, NULL, '2024-01-01'),
('acct-family-income-interest',     'book-family', 'Income:Interest',           'income',  NULL, NULL, '2024-01-01'),
('acct-family-income-rent-village', 'book-family', 'Income:Rent:Village',       'income',  NULL, NULL, '2024-01-01'),
('acct-family-income-pension-raman','book-family', 'Income:Pension:Raman',      'income',  NULL, NULL, '2024-01-01'),
('acct-family-expense-household',   'book-family', 'Expense:Household',         'expense', NULL, NULL, '2024-01-01'),
('acct-family-expense-grocery',     'book-family', 'Expense:Household:Grocery','expense', 'acct-family-expense-household', NULL, '2024-01-01'),
('acct-family-expense-utilities',   'book-family', 'Expense:Household:Utilities','expense','acct-family-expense-household', NULL, '2024-01-01'),
('acct-family-expense-maid',        'book-family', 'Expense:Household:Maid',    'expense', 'acct-family-expense-household', NULL, '2024-01-01'),
('acct-family-expense-medical',     'book-family', 'Expense:Medical:Raman',     'expense', NULL, NULL, '2024-01-01'),
('acct-family-expense-emi-home',    'book-family', 'Expense:EMI:Home',          'expense', NULL, NULL, '2024-01-01'),
('acct-family-expense-emi-car',     'book-family', 'Expense:EMI:Car',           'expense', NULL, NULL, '2024-01-01'),
('acct-family-expense-insurance',   'book-family', 'Expense:Insurance',         'expense', NULL, NULL, '2024-01-01'),
('acct-family-expense-education',   'book-family', 'Expense:Education',         'expense', NULL, NULL, '2024-01-01'),
('acct-family-equity',              'book-family', 'Equity:Capital',            'equity',  NULL, NULL, '2024-01-01'),
('acct-family-income-boutique',     'book-family', 'Income:Boutique:Priya',     'income',  NULL, NULL, '2024-01-01'),
('acct-family-income-ca',           'book-family', 'Income:CA:Vipul',           'income',  NULL, NULL, '2024-01-01'),
('acct-family-income-kirana',       'book-family', 'Income:Kirana:Bhupendra',   'income',  NULL, NULL, '2024-01-01');

-- Kirana store book accounts
INSERT INTO accounts VALUES
('acct-kirana-bank-current',       'book-kirana', 'Bank:BoB:Current',           'asset',  NULL, '{"bank":"Bank of Baroda","acct_no":"12345678901"}', '2024-01-01'),
('acct-kirana-inventory',          'book-kirana', 'Inventory:Stock',            'asset',  NULL, '{"est_value":300000}', '2024-01-01'),
('acct-kirana-furniture',          'book-kirana', 'FixedAsset:Furniture',       'asset',  NULL, '{"est_value":75000}', '2024-01-01'),
('acct-kirana-receivable',         'book-kirana', 'Receivable:Customers',       'asset',  NULL, NULL, '2024-01-01'),
('acct-kirana-cash-credit',        'book-kirana', 'Loan:CashCredit:BoB',        'liability', NULL, '{"limit":1000000,"drawn":650000,"rate":10.5}', '2024-01-01'),
('acct-kirana-payable-suppliers',  'book-kirana', 'Payable:Suppliers',          'liability', NULL, NULL, '2024-01-01'),
('acct-kirana-sales',              'book-kirana', 'Income:Sales',               'income',  NULL, NULL, '2024-01-01'),
('acct-kirana-cogs',               'book-kirana', 'Expense:COGS',               'expense', NULL, NULL, '2024-01-01'),
('acct-kirana-salary',             'book-kirana', 'Expense:Salary',             'expense', NULL, NULL, '2024-01-01'),
('acct-kirana-rent-shop',          'book-kirana', 'Expense:Rent:Shop',          'expense', NULL, NULL, '2024-01-01'),
('acct-kirana-electricity-shop',   'book-kirana', 'Expense:Electricity',        'expense', NULL, NULL, '2024-01-01'),
('acct-kirana-equity',             'book-kirana', 'Equity:Bhupendra',           'equity',  NULL, NULL, '2024-01-01');

-- Vipul CA firm accounts
INSERT INTO accounts VALUES
('acct-vipul-ca-bank',            'book-vipul-ca', 'Bank:HDFC:CA',              'asset',    NULL, '{"acct_no":"50100999000"}', '2024-01-01'),
('acct-vipul-ca-receivable',      'book-vipul-ca', 'Receivable:Clients',        'asset',    NULL, NULL, '2024-01-01'),
('acct-vipul-ca-fees',            'book-vipul-ca', 'Income:ProfessionalFees',   'income',   NULL, NULL, '2024-01-01'),
('acct-vipul-ca-rent-office',     'book-vipul-ca', 'Expense:Rent:Office',       'expense',   NULL, NULL, '2024-01-01'),
('acct-vipul-ca-salary',          'book-vipul-ca', 'Expense:Salary',            'expense',   NULL, NULL, '2024-01-01'),
('acct-vipul-ca-software',        'book-vipul-ca', 'Expense:Software',          'expense',   NULL, NULL, '2024-01-01'),
('acct-vipul-ca-misc',            'book-vipul-ca', 'Expense:Misc',              'expense',   NULL, NULL, '2024-01-01'),
('acct-vipul-ca-equity',          'book-vipul-ca', 'Equity:Vipul',              'equity',    NULL, NULL, '2024-01-01');

-- Priya Boutique accounts
INSERT INTO accounts VALUES
('acct-boutique-bank',            'book-priya-boutique', 'Bank:SBI:Boutique',   'asset',    NULL, '{"acct_no":"30555666000"}', '2024-01-01'),
('acct-boutique-inventory',       'book-priya-boutique', 'Inventory:RawMaterial','asset',   NULL, '{"est_value":250000}', '2024-01-01'),
('acct-boutique-receivable',      'book-priya-boutique', 'Receivable:Clients',  'asset',    NULL, NULL, '2024-01-01'),
('acct-boutique-sales',           'book-priya-boutique', 'Income:Sales',        'income',   NULL, NULL, '2024-01-01'),
('acct-boutique-material-purchase','book-priya-boutique', 'Expense:Materials',  'expense',   NULL, NULL, '2024-01-01'),
('acct-boutique-salary',          'book-priya-boutique', 'Expense:Salary:Tailor','expense',  NULL, NULL, '2024-01-01'),
('acct-boutique-shop-rent',       'book-priya-boutique', 'Expense:Rent:Shop',   'expense',   NULL, NULL, '2024-01-01'),
('acct-boutique-marketing',       'book-priya-boutique', 'Expense:Marketing',   'expense',   NULL, NULL, '2024-01-01'),
('acct-boutique-equity',          'book-priya-boutique', 'Equity:Priya',        'equity',    NULL, NULL, '2024-01-01');

-- Shah HUF accounts
INSERT INTO accounts VALUES
('acct-huf-bank',                 'book-shah-huf', 'Bank:SBI:HUF',              'asset',    NULL, '{"acct_no":"40012345000"}', '2024-01-01'),
('acct-huf-fd',                   'book-shah-huf', 'FixedDeposit:SBI',          'asset',    NULL, NULL, '2024-01-01'),
('acct-huf-gold',                 'book-shah-huf', 'Gold:Physical:200g',        'asset',    NULL, NULL, '2024-01-01'),
('acct-huf-demat-value',          'book-shah-huf', 'Demat:Holdings',            'asset',    NULL, NULL, '2024-01-01'),
('acct-huf-income-interest',      'book-shah-huf', 'Income:Interest',           'income',   NULL, NULL, '2024-01-01'),
('acct-huf-income-dividend',      'book-shah-huf', 'Income:Dividend',           'income',   NULL, NULL, '2024-01-01'),
('acct-huf-equity',               'book-shah-huf', 'Equity:HUF:Corpus',         'equity',    NULL, NULL, '2024-01-01');

-- Vipul Personal book (trading)
INSERT INTO accounts VALUES
('acct-vipul-bank-kotak',         'book-vipul-personal', 'Bank:Kotak:Trading',  'asset',    NULL, '{"acct_no":"KOTAK-12345"}', '2024-01-01'),
('acct-vipul-ppf',                'book-vipul-personal', 'PPF:ICICI',            'asset',    NULL, NULL, '2024-01-01'),
('acct-vipul-mf',                 'book-vipul-personal', 'MutualFunds:Value',    'asset',    NULL, NULL, '2024-01-01'),
('acct-vipul-stocks',             'book-vipul-personal', 'Stocks:Value',         'asset',    NULL, NULL, '2024-01-01'),
('acct-vipul-fno',                'book-vipul-personal', 'FNO:Value',            'asset',    NULL, NULL, '2024-01-01'),
('acct-vipul-income-salary-ca',   'book-vipul-personal', 'Income:CA:Drawings',   'income',   NULL, NULL, '2024-01-01'),
('acct-vipul-income-fno',         'book-vipul-personal', 'Income:FNO:PnL',       'income',   NULL, NULL, '2024-01-01'),
('acct-vipul-expense-fno',        'book-vipul-personal', 'Expense:FNO:Loss',     'expense',   NULL, NULL, '2024-01-01'),
('acct-vipul-expense-brokerage',  'book-vipul-personal', 'Expense:Brokerage',    'expense',   NULL, NULL, '2024-01-01'),
('acct-vipul-equity',             'book-vipul-personal', 'Equity:Vipul',         'equity',    NULL, NULL, '2024-01-01');

-- ============================================================================
-- JOURNAL ENTRIES (immutable, append-only)
-- ============================================================================
CREATE TABLE entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    book_id TEXT NOT NULL REFERENCES books(id),
    date TEXT NOT NULL,
    narration TEXT,
    is_reversal INTEGER DEFAULT 0,
    reverses_entry_id INTEGER REFERENCES entries(id),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE entry_lines (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entry_id INTEGER NOT NULL REFERENCES entries(id),
    account_id TEXT NOT NULL REFERENCES accounts(id),
    amount REAL NOT NULL,
    side TEXT NOT NULL CHECK(side IN ('debit','credit')),
    tds_section TEXT,
    linked_transaction_id TEXT,
    meta_json TEXT
);

-- Some sample entries for family book (this is deliberately a subset — full data simulated)
-- Monthly household run (May 2025)

INSERT INTO entries (book_id, date, narration) VALUES
('book-family', '2025-05-01', 'Rina salary credited'),
('book-family', '2025-05-01', 'Jay monthly remittance'),
('book-family', '2025-05-02', 'Bhupendra kirana income transferred to family'),
('book-family', '2025-05-05', 'SIP auto-debit Rina (SBI Bluechip 5K + PPFAS 5K + Mirae 3K)'),
('book-family', '2025-05-05', 'Vipul home loan EMI auto-debit'),
('book-family', '2025-05-05', 'Vipul car loan EMI auto-debit'),
('book-family', '2025-05-07', 'Monthly household cash to Kokila'),
('book-family', '2025-05-10', 'Electricity bill paid'),
('book-family', '2025-05-15', 'LIC premium - Bhupendra Jeevan Anand quarterly'),
('book-family', '2025-05-20', 'Vipul CA firm drawings to family'),
('book-family', '2025-05-22', 'Priya boutique profit transfer'),
('book-family', '2025-04-01', 'Opening balance carry forward'),
('book-family', '2025-04-01', 'Rina salary credited'),
('book-family', '2025-04-01', 'Jay monthly remittance'),
('book-family', '2025-04-02', 'Bhupendra kirana income'),
('book-family', '2025-04-05', 'Home loan EMI'),
('book-family', '2025-04-05', 'Car loan EMI'),
('book-family', '2025-04-05', 'SIP auto-debit Rina'),
('book-family', '2025-04-07', 'Monthly household cash to Kokila'),
('book-family', '2025-04-10', 'Electricity bill paid'),
('book-family', '2025-04-15', 'LIC premium - Kokila yearly'),
('book-family', '2025-04-20', 'Vipul CA drawings'),
('book-family', '2025-04-22', 'Priya boutique profit'),
('book-family', '2025-04-25', 'Village rent received'),
('book-family', '2025-04-28', 'Raman Dada medical expense'),
('book-family', '2025-04-30', 'Maid salary paid'),
('book-family', '2025-03-01', 'Rina salary credited'),
('book-family', '2025-03-01', 'Jay remittance'),
('book-family', '2025-03-02', 'Kirana income'),
('book-family', '2025-03-05', 'SIP + EMIs'),
('book-family', '2025-03-07', 'Household cash'),
('book-family', '2025-03-15', 'LIC quarterly Bhupendra'),
('book-family', '2025-03-20', 'Vipul CA drawings'),
('book-family', '2025-03-22', 'Priya boutique'),
('book-family', '2025-03-25', 'Village rent'),
('book-family', '2025-03-28', 'Electricity bill'),
('book-family', '2025-03-30', 'Maid salary');

-- Entry lines for May entries (sample — full DB would have all)
-- Entry: Rina salary
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(1, 'acct-family-bank-hdfc-rina',    70000, 'debit'),
(1, 'acct-family-income-salary-rina', 70000, 'credit');
-- Entry: Jay remittance
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(2, 'acct-family-bank-hdfc-vipul',        50000, 'debit'),
(2, 'acct-family-income-remittance',      50000, 'credit');
-- Entry: Kirana income transfer
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(3, 'acct-family-bank-bob-sav',          100000, 'debit'),
(3, 'acct-family-income-kirana',         100000, 'credit');
-- Entry: SIP
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(4, 'acct-family-bank-hdfc-rina',        -13000, 'debit'), -- negative = outflow, simplified
(4, 'acct-family-expense-household',      13000, 'debit');
-- Entry: Home loan EMI
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(5, 'acct-family-home-loan',              -34700, 'credit'), -- liability reduced
(5, 'acct-family-expense-emi-home',       34700, 'debit');
-- Continue pattern for brevity... (full entries in actual DB)
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(5, 'acct-family-bank-hdfc-joint-vr',    -34700, 'credit');
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(6, 'acct-family-car-loan',              -16700, 'credit'),
(6, 'acct-family-expense-emi-car',       16700, 'debit'),
(6, 'acct-family-bank-hdfc-vipul',       -16700, 'credit');
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(7, 'acct-family-cash-home',             50000, 'debit'),
(7, 'acct-family-expense-household',     50000, 'credit');
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(8, 'acct-family-expense-utilities',     4200, 'debit'),
(8, 'acct-family-bank-hdfc-rina',        -4200, 'credit');
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(9, 'acct-family-expense-insurance',      12500, 'debit'),
(9, 'acct-family-bank-bob-joint',        -12500, 'credit');
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(10, 'acct-family-bank-hdfc-vipul',      85000, 'debit'),
(10, 'acct-family-income-ca',            85000, 'credit');
INSERT INTO entry_lines (entry_id, account_id, amount, side) VALUES
(11, 'acct-family-bank-sbi-priya',       28000, 'debit'),
(11, 'acct-family-income-boutique',      28000, 'credit');

-- ============================================================================
-- PORTFOLIO HOLDINGS
-- ============================================================================
CREATE TABLE holdings (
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
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO holdings VALUES
-- Vipul's stocks
('hold-reliance',   'entity-vipul', 'stock', 'RELIANCE', 'Reliance Industries', 150, 2450.00, '2023-06-15', 'zerodha', 'entity-vipul', 'sole', NULL, NULL, '2024-01-01'),
('hold-hdfcbank',   'entity-vipul', 'stock', 'HDFCBANK', 'HDFC Bank',           200, 1520.00, '2023-08-20', 'zerodha', 'entity-vipul', 'sole', NULL, NULL, '2024-01-01'),
('hold-tcs',        'entity-vipul', 'stock', 'TCS',      'Tata Consultancy',     50, 3400.00, '2024-01-10', 'zerodha', 'entity-vipul', 'sole', NULL, NULL, '2024-01-01'),
-- Vipul's MFs
('hold-nifty50etf', 'entity-vipul', 'mf',    'NIFTYBEES', 'Nifty 50 ETF',       800,  190.00, '2023-01-01', 'zerodha', 'entity-vipul', 'sole', NULL, NULL, '2024-01-01'),
('hold-sbismall',   'entity-vipul', 'mf',    'SBISMALL',  'SBI Small Cap Fund',  3000,  28.00, '2022-03-01', 'cams',    'entity-vipul', 'sole', NULL, NULL, '2024-01-01'),
('hold-iciciblue',  'entity-vipul', 'mf',    'ICICIBLUE', 'ICICI Bluechip',      2000,  52.00, '2022-06-01', 'cams',    'entity-vipul', 'sole', NULL, NULL, '2024-01-01'),
('hold-hdfcmid',    'entity-vipul', 'mf',    'HDFCMID',   'HDFC Midcap Opp',     1500,  90.00, '2023-01-01', 'cams',    'entity-vipul', 'sole', NULL, NULL, '2024-01-01'),
-- Rina's SIP MFs
('hold-sbiblue-sip','entity-rina', 'mf',     'SBIBLUESIP','SBI Bluechip SIP',    2800,  66.07, '2020-01-05', 'kuvera',  'entity-rina', 'sole', NULL, 'goal-meera-edu', '2024-01-01'),
('hold-ppfas-sip',  'entity-rina', 'mf',     'PPFASFLEXI','PPFAS Flexicap',     3000,  70.00, '2020-01-05', 'kuvera',  'entity-rina', 'sole', NULL, 'goal-aryan-edu', '2024-01-01'),
('hold-mirae-sip',  'entity-rina', 'mf',     'MIRAEMERGE','Mirae Emerging',      1800,  48.33, '2021-01-05', 'kuvera',  'entity-rina', 'sole', NULL, NULL, '2024-01-01'),
-- Jay's holdings
('hold-infosys',    'entity-jay',  'stock',  'INFY',     'Infosys',             80,  1420.00, '2023-11-10', 'zerodha', 'entity-jay', 'sole',  NULL, NULL, '2024-01-01'),
('hold-zomato',     'entity-jay',  'stock',  'ZOMATO',   'Zomato',             300,   145.00, '2023-12-01', 'zerodha', 'entity-jay', 'sole',  NULL, NULL, '2024-01-01'),
('hold-nykaa',      'entity-jay',  'stock',  'NYKAA',    'Nykaa',              200,   185.00, '2024-02-15', 'zerodha', 'entity-jay', 'sole',  NULL, NULL, '2024-01-01'),
('hold-us-appl',    'entity-jay',  'stock',  'AAPL',     'Apple Inc (US)',       10,   180.00, '2023-09-01', 'indmoney','entity-jay', 'sole', NULL, NULL, '2024-01-01'),
('hold-us-msft',    'entity-jay',  'stock',  'MSFT',     'Microsoft (US)',        8,   380.00, '2023-09-01', 'indmoney','entity-jay', 'sole', NULL, NULL, '2024-01-01'),
('hold-jay-uti-mf', 'entity-jay',  'mf',     'UTINFITY', 'UTI Nifty 50',        2200,  131.82, '2023-06-01', 'kuvera',  'entity-jay', 'sole',  NULL, NULL, '2024-01-01'),
('hold-jay-btc',    'entity-jay',  'crypto', 'BTC',      'Bitcoin',            0.015, 5200000, '2024-01-15', 'coindcx', 'entity-jay', 'sole',  NULL, NULL, '2024-01-01'),
('hold-jay-eth',    'entity-jay',  'crypto', 'ETH',      'Ethereum',             0.2,  210000, '2024-01-15', 'coindcx', 'entity-jay', 'sole',  NULL, NULL, '2024-01-01'),
-- Priya
('hold-priya-fd',   'entity-priya','fd',     NULL,       'Priya Emergency FD',   1.0,  250000, '2024-06-01', 'sbi',      'entity-priya','sole', NULL, NULL, '2024-01-01'),
-- HUF holdings
('hold-huf-fd',     'entity-shah-huf','fd',  NULL,       'HUF Fixed Deposit',    1.0,  800000, '2023-04-01', 'sbi',      'entity-shah-huf','huf',NULL, NULL, '2024-01-01'),
('hold-huf-itc',    'entity-shah-huf','stock','ITC',     'ITC Ltd',            300,   260.00, '2020-01-01', 'zerodha', 'entity-shah-huf','huf',NULL, NULL, '2024-01-01');

-- F&O positions
CREATE TABLE fno_positions (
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

INSERT INTO fno_positions VALUES
('fno-nifty-27jun-pe',  'entity-vipul', 'NIFTY',     'pe',  22600, '2025-06-27', 100, 248.00, '2025-06-02', 195.00, 'active', '2025-06-02'),
('fno-banknifty-12jun-ce','entity-vipul','BANKNIFTY','ce',  49200, '2025-06-12',  30, 510.00, '2025-05-28', 620.00, 'active', '2025-05-28'),
('fno-reliance-27jun-fut','entity-vipul','RELIANCE', 'fut', NULL,  '2025-06-27', 250, 2885.00,'2025-05-20',2890.00,'active', '2025-05-20');

-- Gold holdings
CREATE TABLE gold_holdings (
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

INSERT INTO gold_holdings VALUES
('gold-kokila-mangalsutra',  'entity-kokila','physical','entity-kokila','Mangalsutra',         45,  '22K', 4500, 5400, 12, 162,  315000, '1984-02-15', 0, 'home-tijaori',     1, '2024-01-01'),
('gold-kokila-bangles',      'entity-kokila','physical','entity-kokila','Bangles set (6 pair)',120, '22K', 4600, 9200,  8, 276,  840000, '1985-06-01', 0, 'bank-locker',       1, '2024-01-01'),
('gold-kokila-necklace',     'entity-kokila','physical','entity-kokila','Festival necklace',    80, '22K', 4800, 7200,  9, 216,  560000, '1990-10-20', 0, 'bank-locker',       1, '2024-01-01'),
('gold-kokila-earrings',     'entity-kokila','physical','entity-kokila','Earrings + nose ring', 35, '22K', 5000, 3500,  7, 105,  245000, '1992-05-10', 0, 'home-tijaori',      1, '2024-01-01'),
('gold-kokila-chain',        'entity-kokila','physical','entity-kokila','Daily wear chain',     30, '22K', 5100, 3000,  6,  90,  210000, '1995-01-01', 0, 'wearing',           1, '2024-01-01'),
('gold-rina-wedding',        'entity-rina',  'physical','entity-rina',   'Wedding jewelry set',150, '22K', 5300, 11250, 7.5,338, 1050000, '2011-12-10', 0, 'bank-locker',       0, '2024-01-01'),
('gold-priya-left-at-home',  'entity-priya', 'physical','entity-priya',  'Remaining at parents', 60, '22K', 5600, 4200,  7,  126,  420000, '2023-02-14', 0, 'bank-locker',       1, '2024-01-01'),
('gold-huf-coins',           'entity-shah-huf','physical','entity-shah-huf','Gold coins (200g)',200,  '24K', 4800, 0,     0,  0,    1460000, '2010-01-01', 0, 'bank-locker',       0, '2024-01-01'),
('gold-vipul-sgb',           'entity-vipul', 'sgb',      'entity-vipul',  'SGB 2023 Series',    50, '24K', 4800, 0,     0,  0,     240000, '2023-06-19', 0, 'demat',             0, '2024-01-01'),
('gold-raman-coins',         'entity-raman', 'physical', 'entity-raman',  'Sovereign coins',     50, '24K', 4100, 0,     0,  0,     360000, '2005-01-01', 0, 'home-cupboard',     0, '2024-01-01');

-- ============================================================================
-- GOALS
-- ============================================================================
CREATE TABLE goals (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    target_amount REAL NOT NULL,
    current_amount REAL DEFAULT 0,
    target_date TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','achieved','cancelled')),
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO goals VALUES
('goal-meera-edu',    'entity-rina',  'Meera College 2030',        1500000, 965000,  '2030-06-01', 'active', '2024-01-01'),
('goal-aryan-edu',    'entity-rina',  'Aryan College 2034',        1200000, 210000,  '2034-06-01', 'active', '2024-01-01'),
('goal-priya-boutique','entity-priya','Boutique Expansion 2027',    500000, 65000,  '2027-01-01', 'active', '2024-01-01'),
('goal-vipul-fno-capital','entity-vipul','Trading Capital Buffer',   500000, 350000,'2025-12-31', 'active', '2024-01-01');

-- ============================================================================
-- LOANS (detailed tracking)
-- ============================================================================
CREATE TABLE loans (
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

INSERT INTO loans VALUES
('loan-home-vipul', 'entity-vipul', 'home',   'HDFC Bank',  4000000, 8.5,  240, '2022-01-15', 34700, 3520000, 5, 590, 0, 'active', '2024-01-01'),
('loan-car-vipul',  'entity-vipul', 'car',    'HDFC Bank',   800000, 9.2,   60, '2023-03-10', 16700,  510000, 3, 350, 0, 'active', '2024-01-01'),
('loan-business-cc','entity-kirana','business','Bank of Baroda',1000000,10.5, 36,  '2023-07-01', 32500,  650000, 7, 1000, 0, 'active', '2024-01-01');

CREATE TABLE loan_repayments (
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

-- Sample repayments for home loan (last 3 months)
INSERT INTO loan_repayments (loan_id, date, amount, principal_component, interest_component, is_prepayment, late_fee, status) VALUES
('loan-home-vipul', '2025-03-05', 34700, 10200, 24500, 0, 0, 'paid'),
('loan-home-vipul', '2025-04-05', 34700, 10280, 24420, 0, 0, 'paid'),
('loan-home-vipul', '2025-05-05', 34700, 10360, 24340, 0, 0, 'paid');
INSERT INTO loan_repayments (loan_id, date, amount, principal_component, interest_component, is_prepayment, late_fee, status) VALUES
('loan-car-vipul',  '2025-03-05', 16700,  11800,  4900,  0, 0, 'paid'),
('loan-car-vipul',  '2025-04-05', 16700,  11900,  4800,  0, 0, 'paid'),
('loan-car-vipul',  '2025-05-05', 16700,  12000,  4700,  0, 0, 'paid');

-- Asset pledges (loan collateral)
CREATE TABLE asset_pledges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    asset_type TEXT NOT NULL CHECK(asset_type IN ('gold','property','fd','holding')),
    asset_id TEXT NOT NULL,
    loan_id TEXT REFERENCES loans(id),
    pledged_date TEXT NOT NULL,
    released_date TEXT,
    pledged_value REAL,
    created_at TEXT DEFAULT (datetime('now'))
);
-- No active pledges in demo (gold-coins were pledged earlier but released)

-- ============================================================================
-- REAL ESTATE
-- ============================================================================
CREATE TABLE properties (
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

INSERT INTO properties VALUES
('prop-family-home',  'entity-bhupendra','Family Home Vadodara', 'flat', 'Fatehpura, Vadodara 390002', '1998-01-01', 1200000, 8000000, 1800, '{"entity-bhupendra":50,"entity-raman":50}', '2024-01-01'),
('prop-village-land', 'entity-bhupendra','Village Agricultural Land', 'agricultural', 'Near Karjan, Vadodara Dist', '1995-01-01', 80000, 3000000, 43560, '{"entity-bhupendra":50,"entity-raman":50}', '2024-01-01'),
('prop-vipul-home',   'entity-vipul',    'Vipul+Rina Flat', 'flat', 'Alkapuri, Vadodara 390007', '2022-01-15', 4500000, 6500000, 1350, '{"entity-vipul":50,"entity-rina":50}', '2024-01-01');

CREATE TABLE rentals (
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

INSERT INTO rentals VALUES
('rent-village-land', 'prop-village-land', 'Kanubhai Patel (farmer)', 24000, '2020-01-01', NULL, 50000, 'entity-bhupendra', '2024-01-01');

-- ============================================================================
-- INSURANCE
-- ============================================================================
CREATE TABLE policies (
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

INSERT INTO policies VALUES
('lic-bhupendra-anand',  'entity-bhupendra','life',    'LIC',     '9101234567', 1000000, 12500, 'quarterly',    '2005-04-01', '2030-04-01', 'entity-kokila', 'Kokila Shah', 'spouse', 'entity-kokila', 'active', '2024-01-01'),
('lic-bhupendra-lakshya','entity-bhupendra','life',    'LIC',     '9107654321', 2500000,  8200, 'half-yearly',  '2018-06-01', '2043-06-01', 'entity-kokila', 'Kokila Shah', 'spouse', 'entity-kokila', 'active', '2024-01-01'),
('lic-kokila-own',       'entity-kokila',   'life',    'LIC',     '9105551234',  500000,  5200, 'yearly',       '2010-08-01', '2035-08-01', 'entity-kokila', 'Bhupendra Shah', 'spouse', 'entity-bhupendra','active','2024-01-01'),
('lic-vipul-childhood',  'entity-vipul',    'life',    'LIC',     '9101112222',  200000,  4600, 'yearly',       '1998-05-01', '2028-05-01', 'entity-kokila', 'Vipul Shah', 'insured', 'entity-vipul', 'active', '2024-01-01'),
('term-rina',            'entity-rina',     'term',    'Max Life','TL98765432',  10000000,12500, 'yearly',       '2022-01-01', '2062-01-01', 'entity-rina', 'Vipul Shah', 'spouse', 'entity-vipul', 'active', '2024-01-01'),
('term-jay',             'entity-jay',      'term',    'HDFC Life','TL55512345',  20000000,18000, 'yearly',       '2023-01-01', '2063-01-01', 'entity-jay', 'Bhupendra Shah','father','entity-bhupendra','active','2024-01-01'),
('health-family',        'entity-bhupendra','health',  'Star Health','SH12345678',1000000, 18200, 'yearly',       '2020-01-01', NULL,        'entity-vipul',  NULL, NULL, NULL, 'active', '2024-01-01'),
('annuity-raman',        'entity-raman',    'annuity', 'LIC',     'JeevanDhara-123',NULL,  0, 'monthly',      '1998-01-01', NULL,        'entity-raman', 'Bhupendra Shah','son','entity-bhupendra','active','2024-01-01'),
('health-raman',         'entity-raman',    'health',  'Star Health','SH87654321', 200000,  8200, 'yearly',       '2020-01-01', NULL,        'entity-vipul',  NULL, NULL, NULL, 'active', '2024-01-01');

CREATE TABLE premium_payments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    policy_id TEXT NOT NULL REFERENCES policies(id),
    due_date TEXT NOT NULL,
    paid_date TEXT,
    amount REAL NOT NULL,
    status TEXT DEFAULT 'pending' CHECK(status IN ('pending','paid','missed','grace')),
    created_at TEXT DEFAULT (datetime('now'))
);

-- Recent premiums paid
INSERT INTO premium_payments VALUES
(1,'lic-bhupendra-anand',   '2025-05-15', '2025-05-15', 12500, 'paid', '2025-05-15'),
(2,'lic-bhupendra-lakshya', '2025-06-01', '2025-05-28',  8200, 'paid', '2025-05-28'),
(3,'lic-kokila-own',        '2025-08-01', NULL,           5200, 'pending', datetime('now')),
(4,'lic-vipul-childhood',   '2025-05-01', '2025-04-28',  4600, 'paid', '2025-04-28'),
(5,'term-rina',             '2025-01-01', '2025-01-02', 12500, 'paid', '2025-01-02'),
(6,'term-jay',              '2025-01-01', '2025-01-10', 18000, 'paid', '2025-01-10'),
(7,'health-family',         '2025-01-01', '2025-01-15', 18200, 'paid', '2025-01-15'),
(8,'health-raman',          '2025-01-01', '2025-01-15',  8200, 'paid', '2025-01-15'),
(9,'lic-bhupendra-anand',   '2025-08-15', NULL,          12500, 'pending', datetime('now')),
(10,'lic-bhupendra-lakshya','2025-12-01', NULL,           8200, 'pending', datetime('now'));

-- Insurance claims
CREATE TABLE insurance_claims (
    id TEXT PRIMARY KEY,
    policy_id TEXT NOT NULL REFERENCES policies(id),
    claim_type TEXT NOT NULL CHECK(claim_type IN ('cashless','reimbursement','maturity','death')),
    hospital_name TEXT,
    admission_date TEXT,
    discharge_date TEXT,
    total_bill REAL,
    claimed_amount REAL,
    approved_amount REAL,
    cashless_amount REAL DEFAULT 0,
    reimbursement_amount REAL DEFAULT 0,
    out_of_pocket REAL DEFAULT 0,
    status TEXT DEFAULT 'filed' CHECK(status IN ('filed','approved','partially_approved','rejected','paid','pending')),
    filed_date TEXT,
    settled_date TEXT,
    narration TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

-- Sample: Raman had a minor claim in March 2025
INSERT INTO insurance_claims VALUES
('claim-raman-2025', 'health-raman', 'cashless', 'Bhailal Amin Hospital, Vadodara', '2025-03-10', '2025-03-13', 45000, 45000, 42000, 42000, 0, 3000, 'paid', '2025-03-10', '2025-03-25', 'Routine checkup + 3 days observation for BP', '2025-03-10');

-- ============================================================================
-- FAMILY MEMBERS
-- ============================================================================
CREATE TABLE family_members (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    pan TEXT,
    dob TEXT,
    relation TEXT NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','deceased','moved_out')),
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO family_members VALUES
('member-bhupendra','entity-bhupendra','Bhupendra Shah','BBAPS1234E','1963-03-15','head','active','2024-01-01'),
('member-kokila',   'entity-kokila',   'Kokila Shah',   NULL,        '1967-08-22','spouse','active','2024-01-01'),
('member-vipul',    'entity-vipul',    'Vipul Shah',     'BMQPS5678F','1988-11-05','son','active','2024-01-01'),
('member-rina',     'entity-rina',     'Rina Shah',      'CLRPS2468K','1991-02-14','daughter-in-law','active','2024-01-01'),
('member-jay',      'entity-jay',      'Jay Shah',       'BKFPS7890J','1993-07-28','son','active','2024-01-01'),
('member-priya',    'entity-priya',    'Priya Patel',    'CWLPP9012G','1997-04-10','daughter','active','2024-01-01'),
('member-raman',    'entity-raman',    'Raman Shah',     'AGRPS1357L','1940-01-01','grandfather','active','2024-01-01'),
('member-meera',    'entity-meera',    'Meera Shah',     NULL,        '2013-09-12','granddaughter','active','2024-01-01'),
('member-aryan',    'entity-aryan',    'Aryan Shah',     NULL,        '2017-03-04','grandson','active','2024-01-01');

-- Expense splits
CREATE TABLE expense_splits (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    description TEXT NOT NULL,
    date TEXT NOT NULL,
    total_amount REAL NOT NULL,
    paid_by_member_id TEXT NOT NULL REFERENCES family_members(id),
    created_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE expense_split_lines (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    split_id INTEGER NOT NULL REFERENCES expense_splits(id),
    member_id TEXT NOT NULL REFERENCES family_members(id),
    amount REAL NOT NULL,
    settled INTEGER DEFAULT 0
);

-- ============================================================================
-- DOCUMENTS
-- ============================================================================
CREATE TABLE documents (
    id TEXT PRIMARY KEY,
    file_path TEXT NOT NULL,
    original_name TEXT,
    category TEXT NOT NULL CHECK(category IN ('identity','property','tax','insurance','loan','invoice','investment','other')),
    entity_id TEXT REFERENCES entities(id),
    added_date TEXT DEFAULT (datetime('now')),
    encrypted INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO documents VALUES
('doc-bhupendra-pan',     '~/.dokfin/vault/bhupendra_pan.pdf',       'PAN_Bhupendra.pdf',       'identity',   'entity-bhupendra','2024-01-15', 1, '2024-01-15'),
('doc-bhupendra-aadhaar', '~/.dokfin/vault/bhupendra_aadhaar.pdf',   'Aadhaar_Bhupendra.pdf',    'identity',   'entity-bhupendra','2024-01-15', 1, '2024-01-15'),
('doc-vipul-pan',         '~/.dokfin/vault/vipul_pan.pdf',           'PAN_Vipul.pdf',            'identity',   'entity-vipul',     '2024-01-15', 1, '2024-01-15'),
('doc-rina-pan',          '~/.dokfin/vault/rina_pan.pdf',            'PAN_Rina.pdf',             'identity',   'entity-rina',      '2024-01-15', 1, '2024-01-15'),
('doc-jay-pan',           '~/.dokfin/vault/jay_pan.pdf',             'PAN_Jay.pdf',              'identity',   'entity-jay',       '2024-01-15', 1, '2024-01-15'),
('doc-priya-pan',         '~/.dokfin/vault/priya_pan.pdf',           'PAN_Priya.pdf',            'identity',   'entity-priya',     '2024-01-15', 1, '2024-01-15'),
('doc-raman-pan',         '~/.dokfin/vault/raman_pan.pdf',           'PAN_Raman.pdf',            'identity',   'entity-raman',     '2024-01-15', 1, '2024-01-15'),
('doc-family-home-deed',  '~/.dokfin/vault/home_deed.pdf',           'SaleDeed_Fatehpura_1998.pdf','property', 'entity-bhupendra','2024-01-20', 1, '2024-01-20'),
('doc-village-7-12',      '~/.dokfin/vault/village_712.pdf',         '7_12_Utara_Karjan.pdf',    'property',   'entity-bhupendra','2024-01-20', 1, '2024-01-20'),
('doc-home-loan-agreement','~/.dokfin/vault/home_loan_agreement.pdf','HomeLoan_HDFC_2022.pdf',   'loan',       'entity-vipul',     '2024-01-20', 1, '2024-01-20'),
('doc-lic-bhupendra',     '~/.dokfin/vault/lic_9101234567.pdf',      'LIC_JeevanAnand_Bhupendra.pdf','insurance','entity-bhupendra','2024-02-01', 1, '2024-02-01'),
('doc-lic-kokila',        '~/.dokfin/vault/lic_9105551234.pdf',      'LIC_Kokila.pdf',           'insurance',   'entity-kokila',    '2024-02-01', 1, '2024-02-01'),
('doc-itr-2024-bhupendra','~/.dokfin/vault/itr_2024_bhupendra.pdf',  'ITR_Bhupendra_FY2023-24.pdf','tax',      'entity-bhupendra','2024-07-30', 1, '2024-07-30'),
('doc-itr-2024-vipul',    '~/.dokfin/vault/itr_2024_vipul.pdf',      'ITR_Vipul_FY2023-24.pdf',  'tax',        'entity-vipul',     '2024-07-30', 1, '2024-07-30'),
('doc-itr-2024-rina',     '~/.dokfin/vault/itr_2024_rina.pdf',       'ITR_Rina_FY2023-24.pdf',   'tax',        'entity-rina',      '2024-07-30', 1, '2024-07-30'),
('doc-marriage-priya',    '~/.dokfin/vault/priya_marriage_cert.pdf', 'MarriageCert_Priya_Rohan.pdf','other',  'entity-priya',     '2024-02-14', 1, '2024-02-14');

CREATE TABLE document_tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    document_id TEXT NOT NULL REFERENCES documents(id),
    tag TEXT NOT NULL
);
INSERT INTO document_tags (document_id, tag) VALUES
('doc-bhupendra-pan', 'pan'), ('doc-bhupendra-pan', 'bhupendra'), ('doc-bhupendra-pan', 'expiry-2028'),
('doc-bhupendra-aadhaar', 'aadhaar'), ('doc-bhupendra-aadhaar', 'bhupendra'),
('doc-vipul-pan', 'pan'), ('doc-vipul-pan', 'vipul'), ('doc-vipul-pan', 'expiry-2026'),
('doc-rina-pan', 'pan'), ('doc-rina-pan', 'rina'),
('doc-jay-pan', 'pan'), ('doc-jay-pan', 'jay'),
('doc-priya-pan', 'pan'), ('doc-priya-pan', 'priya'),
('doc-raman-pan', 'pan'), ('doc-raman-pan', 'raman'),
('doc-family-home-deed', 'property'), ('doc-family-home-deed', 'fatehpura'), ('doc-family-home-deed', 'deed'),
('doc-village-7-12', 'property'), ('doc-village-7-12', 'agricultural'), ('doc-village-7-12', 'satbara'),
('doc-home-loan-agreement', 'loan'), ('doc-home-loan-agreement', 'hdfc'), ('doc-home-loan-agreement', 'home-loan'),
('doc-lic-bhupendra', 'insurance'), ('doc-lic-bhupendra', 'lic'),
('doc-lic-kokila', 'insurance'), ('doc-lic-kokila', 'lic'),
('doc-itr-2024-bhupendra', 'tax'), ('doc-itr-2024-bhupendra', 'itr'),
('doc-itr-2024-vipul', 'tax'), ('doc-itr-2024-vipul', 'itr'),
('doc-itr-2024-rina', 'tax'), ('doc-itr-2024-rina', 'itr');

CREATE TABLE document_reminders (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    document_id TEXT NOT NULL REFERENCES documents(id),
    reminder_type TEXT NOT NULL CHECK(reminder_type IN ('renewal','expiry','review')),
    due_date TEXT NOT NULL,
    notified INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now'))
);
INSERT INTO document_reminders (document_id, reminder_type, due_date) VALUES
('doc-bhupendra-pan', 'renewal', '2028-03-15');

-- ============================================================================
-- BUDGETS
-- ============================================================================
CREATE TABLE budgets (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    period_type TEXT NOT NULL CHECK(period_type IN ('monthly','yearly','event','festival','custom')),
    total_limit REAL NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT,
    template TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO budgets VALUES
('budget-household-may2025','entity-kokila', 'Household May 2025',  'monthly',  50000, '2025-05-01', '2025-05-31', NULL, '2025-05-01'),
('budget-priya-wedding',    'entity-bhupendra','Priya Wedding 2023','event',  1500000, '2023-01-01', '2023-12-31', 'wedding-gujarati', '2023-01-01');

CREATE TABLE budget_categories (
    id TEXT PRIMARY KEY,
    budget_id TEXT NOT NULL REFERENCES budgets(id),
    name TEXT NOT NULL,
    category_limit REAL NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO budget_categories (id, budget_id, name, category_limit) VALUES
('bcat-hh-grocery',    'budget-household-may2025', 'Grocery',     20000),
('bcat-hh-dairy',      'budget-household-may2025', 'Dairy',        4000),
('bcat-hh-vegetables', 'budget-household-may2025', 'Vegetables',   3000),
('bcat-hh-maid',       'budget-household-may2025', 'Maid',         6000),
('bcat-hh-electricity','budget-household-may2025', 'Electricity',  4000),
('bcat-hh-gas',        'budget-household-may2025', 'Gas',          2200),
('bcat-hh-internet',   'budget-household-may2025', 'Internet',     1500),
('bcat-hh-medicine',   'budget-household-may2025', 'Medicine',     2000),
('bcat-hh-misc',       'budget-household-may2025', 'Misc',         7300);

CREATE TABLE budget_actuals (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    budget_category_id TEXT NOT NULL REFERENCES budget_categories(id),
    month TEXT NOT NULL,
    amount REAL NOT NULL,
    created_at TEXT DEFAULT (datetime('now'))
);
INSERT INTO budget_actuals VALUES
(1,'bcat-hh-grocery',    '2025-05', 19500, '2025-05-31'),
(2,'bcat-hh-dairy',      '2025-05',  3800, '2025-05-31'),
(3,'bcat-hh-vegetables', '2025-05',  3200, '2025-05-31'),
(4,'bcat-hh-maid',       '2025-05',  6000, '2025-05-31'),
(5,'bcat-hh-electricity','2025-05',  4200, '2025-05-31'),
(6,'bcat-hh-gas',        '2025-05',  2200, '2025-05-31'),
(7,'bcat-hh-internet',   '2025-05',  1500, '2025-05-31'),
(8,'bcat-hh-medicine',   '2025-05',  1800, '2025-05-31'),
(9,'bcat-hh-misc',       '2025-05',  5500, '2025-05-31');

-- Budget contributors (who paid for what)
CREATE TABLE budget_contributions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    budget_id TEXT NOT NULL REFERENCES budgets(id),
    contributor_entity_id TEXT REFERENCES entities(id),
    amount REAL NOT NULL,
    date TEXT,
    narration TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
INSERT INTO budget_contributions (id, budget_id, contributor_entity_id, amount, date, narration) VALUES
(1,'budget-priya-wedding', 'entity-bhupendra', 1000000, '2023-02-01', 'Main wedding expenses'),
(2,'budget-priya-wedding', 'entity-vipul',      350000, '2023-02-10', 'Jewellery contribution'),
(3,'budget-priya-wedding', 'entity-jay',        200000, '2023-03-01', 'Mandap decoration + catering'),
(4,'budget-priya-wedding', 'entity-vipul',        50000, '2023-03-15', 'Photographer additional');

-- ============================================================================
-- ESOP TRACKING
-- ============================================================================
CREATE TABLE esop_grants (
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
    vesting_schedule TEXT NOT NULL, -- JSON: {"frequency":"quarterly","shares_per_period":500}
    status TEXT DEFAULT 'active' CHECK(status IN ('active','fully_vested','exercised','expired')),
    created_at TEXT DEFAULT (datetime('now'))
);

INSERT INTO esop_grants VALUES
('esop-jay-startup',  'entity-jay', 'QuickShip Technologies Pvt Ltd', 8000, 4800, 0, 800, 2400, '2022-07-01', '2023-07-01', '{"frequency":"quarterly","shares_per_period":500}', 'active', '2024-01-01');

-- ============================================================================
-- PPF ACCOUNTS
-- ============================================================================
CREATE TABLE ppf_accounts (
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

INSERT INTO ppf_accounts VALUES
('ppf-raman',  'entity-raman', 'PPF-1985-001', 'SBI Main Branch Vadodara', '1985-04-01', '2010-03-31', 3, 'without_contribution', 1850000, 0, '2024-01-01'),
('ppf-vipul',  'entity-vipul', 'PPF-2015-ICICI001', 'ICICI Bank',        '2015-01-10', '2030-01-09', 0, 'none',                  840000, 150000, '2024-01-01'),
('ppf-rina',   'entity-rina',  'PPF-2016-HDFC002', 'HDFC Bank',          '2016-03-15', '2031-03-14', 0, 'none',                  520000, 150000, '2024-01-01'),
('ppf-priya',  'entity-priya', 'PPF-2021-SBI003',  'SBI Satellite, Ahmedabad', '2021-06-01', '2036-05-31', 0, 'none',             82000,  50000, '2024-01-01');

-- ============================================================================
-- CHIT FUNDS
-- ============================================================================
CREATE TABLE chit_funds (
    id TEXT PRIMARY KEY,
    entity_id TEXT REFERENCES entities(id),
    name TEXT NOT NULL,
    total_months INTEGER NOT NULL,
    monthly_amount REAL NOT NULL,
    start_date TEXT NOT NULL,
    current_month INTEGER DEFAULT 1,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','completed','defaulted')),
    created_at TEXT DEFAULT (datetime('now'))
);
-- Bhupendra participates in a chit. Let's say it's Month 14 of 30.
INSERT INTO chit_funds VALUES
('chit-vadodara-1', 'entity-bhupendra', 'Vadodara Vyapari Chit Fund Group A', 30, 10000, '2024-04-01', 14, 'active', '2024-04-01');

CREATE TABLE chit_members (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chit_id TEXT NOT NULL REFERENCES chit_funds(id),
    member_name TEXT NOT NULL,
    monthly_contribution REAL NOT NULL,
    status TEXT DEFAULT 'active' CHECK(status IN ('active','defaulted','paid_out','won')),
    created_at TEXT DEFAULT (datetime('now'))
);
INSERT INTO chit_members (chit_id, member_name, monthly_contribution, status) VALUES
('chit-vadodara-1', 'Bhupendra Shah',    10000, 'active'),
('chit-vadodara-1', 'Dineshbhai Patel',  10000, 'active'),
('chit-vadodara-1', 'Vijaybhai Mehta',   10000, 'defaulted'),
('chit-vadodara-1', 'Rameshbhai Soni',   10000, 'won');

CREATE TABLE chit_auctions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chit_id TEXT NOT NULL REFERENCES chit_funds(id),
    month_number INTEGER NOT NULL,
    discount_amount REAL NOT NULL,
    winner TEXT NOT NULL,
    net_amount REAL NOT NULL,
    auction_date TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

-- ============================================================================
-- INVOICES (for businesses)
-- ============================================================================
CREATE TABLE invoices (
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

CREATE TABLE invoice_items (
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

INSERT INTO invoices VALUES
('inv-boutique-001', 'book-priya-boutique', 'PB-2025-001', 'Meghna Patel',       NULL,          '2025-05-10', '2025-05-25', 31500, 'paid', '2025-05-10'),
('inv-boutique-002', 'book-priya-boutique', 'PB-2025-002', 'Sonal Desai',         NULL,          '2025-05-20', '2025-06-04', 18000, 'pending', '2025-05-20'),
('inv-vipul-ca-001', 'book-vipul-ca',       'VSA-2025-045', 'Apex Traders Ltd',  '24AAACA1234E1Z5', '2025-05-15', '2025-06-14', 25000, 'pending', '2025-05-15');

INSERT INTO invoice_items VALUES
(1,'inv-boutique-001', 'Hand-embroidered Lehenga', '6204', 1, 30000, 30000, 2.5, 2.5, 0, 31500, '2025-05-10'),
(2,'inv-boutique-002', 'Designer Blouse (3 pcs)', '6206', 3, 6000, 17143, 2.5, 2.5, 0, 18000, '2025-05-20'),
(3,'inv-vipul-ca-001', 'Statutory Audit FY 2024-25','9983', 1, 23600, 23600, 0, 0, 0, 25000, '2025-05-15');

-- ============================================================================
-- SETTLEMENT TRACKING (for stock transactions)
-- ============================================================================
CREATE TABLE stock_transactions (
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
INSERT INTO stock_transactions VALUES
(1,'hold-reliance','buy',  50, 2450,'2023-06-15','2023-06-17','settled', 25,'zerodha','2023-06-15'),
(2,'hold-reliance','buy', 100, 2450,'2023-09-10','2023-09-12','settled', 45,'zerodha','2023-09-10'),
(3,'hold-hdfcbank','buy', 200, 1520,'2023-08-20','2023-08-22','settled', 38,'zerodha','2023-08-20'),
(4,'hold-tcs',     'buy',  50, 3400,'2024-01-10','2024-01-12','settled', 32,'zerodha','2024-01-10'),
(5,'hold-infosys',  'buy', 80, 1420,'2023-11-10','2023-11-12','settled', 28,'zerodha','2023-11-10'),
(6,'hold-zomato',   'buy',300,  145,'2023-12-01','2023-12-03','settled', 18,'zerodha','2023-12-01'),
(7,'hold-nykaa',    'buy',200,  185,'2024-02-15','2024-02-17','settled', 15,'zerodha','2024-02-15');

-- ============================================================================
-- CROSS-BOOK REFERENCES (future transfers)
-- ============================================================================
CREATE TABLE cross_book_refs (
    id TEXT PRIMARY KEY,
    from_book_id TEXT NOT NULL REFERENCES books(id),
    to_book_id TEXT NOT NULL REFERENCES books(id),
    from_entry_id INTEGER REFERENCES entries(id),
    to_entry_id INTEGER REFERENCES entries(id),
    uuid TEXT NOT NULL UNIQUE,
    amount REAL NOT NULL,
    narration TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
-- No cross-book transfers in demo yet — created when first xfer occurs

-- ============================================================================
-- COPORATE ACTIONS
-- ============================================================================
CREATE TABLE corporate_actions (
    id TEXT PRIMARY KEY,
    holding_id TEXT REFERENCES holdings(id),
    action_type TEXT NOT NULL CHECK(action_type IN ('bonus','split','rights','dividend','buyback','merger')),
    ratio TEXT,
    ex_date TEXT NOT NULL,
    record_date TEXT,
    applied INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now'))
);
-- TCS announced ₹28/sh dividend
INSERT INTO corporate_actions VALUES
('corp-tcs-div-may2025', 'hold-tcs', 'dividend', NULL, '2025-05-20', '2025-05-22', 0, '2025-05-15'),
('corp-reliance-div-jun2025', 'hold-reliance', 'dividend', NULL, '2025-06-10', '2025-06-12', 0, '2025-06-06');

-- ============================================================================
-- ENTITY-DOCUMENT REFERENCES (where is a document referenced?)
-- ============================================================================
CREATE TABLE entity_references (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    doc_id TEXT NOT NULL REFERENCES documents(id),
    field_name TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);
INSERT INTO entity_references (id, entity_type, entity_id, doc_id, field_name) VALUES
(1,'loan','loan-home-vipul','doc-home-loan-agreement','agreement_doc'),
(2,'policy','lic-bhupendra-anand','doc-lic-bhupendra','policy_doc'),
(3,'property','prop-family-home','doc-family-home-deed','sale_deed'),
(4,'property','prop-village-land','doc-village-7-12','land_record');

-- ============================================================================
-- FLAG: create all indexes for common queries
-- ============================================================================
CREATE INDEX idx_entries_book_date ON entries(book_id, date);
CREATE INDEX idx_entry_lines_entry ON entry_lines(entry_id);
CREATE INDEX idx_entry_lines_account ON entry_lines(account_id);
CREATE INDEX idx_holdings_entity ON holdings(entity_id);
CREATE INDEX idx_holdings_type ON holdings(type);
CREATE INDEX idx_gold_owner ON gold_holdings(owner_entity_id);
CREATE INDEX idx_policies_entity ON policies(entity_id);
CREATE INDEX idx_premium_due ON premium_payments(due_date, status);
CREATE INDEX idx_loans_status ON loans(status);
CREATE INDEX idx_loan_repayments_loan ON loan_repayments(loan_id, date);
CREATE INDEX idx_documents_category ON documents(category);
CREATE INDEX idx_doc_tags_tag ON document_tags(tag);
CREATE INDEX idx_fno_expiry ON fno_positions(expiry, status);
CREATE INDEX idx_budget_actuals_month ON budget_actuals(month);
CREATE INDEX idx_invoices_status ON invoices(status);
CREATE INDEX idx_goals_entity ON goals(entity_id);
CREATE INDEX idx_corp_actions_ex_date ON corporate_actions(ex_date, applied);
CREATE INDEX idx_ppf_entity ON ppf_accounts(entity_id);
