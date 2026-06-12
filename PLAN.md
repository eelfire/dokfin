# DokFin — દોક્ફીન — Everything Finance CLI for Gujarati Household

> **Design axiom:** CLI because AI agent can TDD against deterministic text I/O. GUI cannot.

## 1. Core Philosophy

| Principle | Why |
|-----------|-----|
| **CLI-first** | Every command = input → JSON/CSV/table output. AI agent verifies correctness. |
| **No interactive defaults** | `--interactive` / `--prompt` flags only. Default: flags + args only. |
| **Local-first** | `~/.dokfin/` — SQLite + plain files. Zero cloud dependency. |
| **Encrypted vault** | Sensitive docs (PAN, Aadhaar) encrypted at rest. `age` encryption. |
| **Journal immutability** | All financial entries append-only. Edits via reversal entries (accounting standard). |
| **Gujarati-aware** | Support Gujarati names, chit funds, LIC policies, F&O, kirana-style credit. |

## 2. Module Map

```
dokfin
├── ledger      — Double-entry accounting (business + personal)
├── portfolio   — Investments (stocks, MF, gold, FD, PPF, chit, F&O)
├── realestate  — Property inventory, loans, rent
├── loan        — EMI, amortization, prepayment
├── tax         — ITR data, capital gains, GST
├── insurance   — LIC, health, vehicle policies
├── family      — Multi-member, expense split
├── budget      — Monthly, festival, wedding budgets
├── docs        — Document catalog, tags, reminders
├── report      — Net worth, P&L, allocation, tax-ready
├── invoice     — Business invoices, GST billing
├── sync        — Import bank statements, broker trades, CAMS/KFin
└── config      — Profile, encryption keys, preferences
```

## 3. Ledger Module (`dokfin ledger`)

Double-entry accounting. Business + personal. Multiple books.

```
dokfin ledger book create <name> --currency INR
dokfin ledger book list
dokfin ledger account create <book> <name> --type asset|liability|income|expense|equity
dokfin ledger account list <book>
dokfin ledger entry create <book> --date YYYY-MM-DD --narration "..." \
  --debit <account>:<amount> --credit <account>:<amount> [--tags ...]
dokfin ledger entry list <book> [--from] [--to] [--account] [--tags]
dokfin ledger balance <book> [--date] [--format json|csv|table]
dokfin ledger pnl <book> [--from] [--to]
dokfin ledger trial-balance <book> [--date]
```

**Gujarati-specific features:**
- `--party <name>` flag for udhaar (credit) tracking — auto-creates receivable/payable accounts
- `--gst` flag for GST-compliant entries
- Hundi / angadiya tracking via tags

## 4. Portfolio Module (`dokfin portfolio`)

Track all investments. Import from brokers.

```
dokfin portfolio holding add --type stock|mf|gold|fd|ppf|nps|chit|bond|crypto \ 
  --symbol/name --quantity --buy-price --buy-date [--broker zerodha|groww|...]
dokfin portfolio holding list [--type] [--format json|csv|table]
dokfin portfolio holding sell <id> --quantity --price --date
dokfin portfolio value [--date] [--format json]
dokfin portfolio pnl [--from] [--to] [--format json]

# F&O specific
dokfin portfolio fno add --symbol --strike --expiry --type ce|pe|fut --buy-price --quantity
dokfin portfolio fno list [--active] [--format json]

# Chit fund specific  
dokfin portfolio chit create --name --total-months --monthly-amount --start-date
dokfin portfolio chit auction <name> --month --discount
dokfin portfolio chit status <name> [--format json]

# Gold specific (physical + SGB + digital)
dokfin portfolio gold add --form physical|sgb|etf|digital --grams --buy-price --purity
dokfin portfolio gold list

# Import
dokfin portfolio import zerodha-tradebook <file.csv>
dokfin portfolio import cams-statement <file.pdf>    # CAMS mutual fund
dokfin portfolio import kfin-statement <file.pdf>     # KFintech
dokfin portfolio import groww-report <file.csv>
```

## 5. Real Estate Module (`dokfin realestate`)

```
dokfin realestate property add --name --type plot|flat|commercial|agricultural \
  --address --buy-date --buy-price --current-value [--loan-id]
dokfin realestate property list [--format json]
dokfin realestate property update <id> --current-value <amount>
dokfin realestate property docs <id>    # link docs from docs module
dokfin realestate rent add --property <id> --tenant --amount --month --paid
dokfin realestate rent list [--property] [--format json]
dokfin realestate rent due           # tenants with unpaid rent
```

## 6. Loan Module (`dokfin loan`)

```
dokfin loan create --type home|car|personal|business|gold|education \
  --lender --principal --rate --tenure-months --start-date [--emi]
dokfin loan list [--format json]
dokfin loan schedule <id> [--format json|csv]    # full amortization
dokfin loan status <id>                           # remaining, paid, interest
dokfin loan emi pay <id> --date --amount [--prepayment]
dokfin loan whatif <id> --prepayment <amount>     # show savings from prepayment
```

## 7. Tax Module (`dokfin tax`)

```
dokfin tax itr data <fy> [--format json]    # collects all needed ITR data
dokfin tax itr capital-gains <fy> [--format json]  # LTCG, STCG
dokfin tax itr estimate <fy>                # estimated tax liability
dokfin tax gst report <period> [--format json]
dokfin tax tds list <fy>
dokfin tax harvest losses <fy>              # find tax-loss harvesting opportunities
dokfin tax 80c check <fy>                   # how much 80C limit left
```

## 8. Insurance Module (`dokfin insurance`)

```
dokfin insurance policy add --type life|health|vehicle|term|ulip \
  --provider "LIC"|"HDFC Ergo"|... --policy-no --sum-assured \
  --premium --premium-frequency monthly|quarterly|half-yearly|yearly \
  --start-date --maturity-date [--nominee]
dokfin insurance policy list [--type] [--format json]
dokfin insurance premium due [--months 3]   # upcoming premiums
dokfin insurance maturity upcoming [--years 2]  # policies maturing soon
dokfin insurance nominee report              # all nominees across policies
```

## 9. Family Module (`dokfin family`)

Multiple members. Joint family support.

```
dokfin family member add --name --pan --dob --relation head|spouse|child|parent|sibling
dokfin family member list [--format json]
dokfin family expense split --from-member <name> --amount --among <name1,amount1> <name2,amount2>
dokfin family settlement report [--format json]  # who owes whom
dokfin family member networth <name>
dokfin family joint-expense create --description --paid-by --date
```

## 10. Budget Module (`dokfin budget`)

```
dokfin budget create --name --period monthly|yearly|event --amount
dokfin budget category add <budget> --name --limit
dokfin budget track <budget> [--format json]     # actual vs budget
dokfin budget event wedding --families bride|groom --estimated-guests 500
dokfin budget event festival diwali --year 2025   # template with categories
```

**Pre-built templates:**
- `wedding-gujarati` — Categories: mandap, catering, mehendi, sangeet, pithi, barat, reception, jewellery, clothes, gifts, photographer, transportation, invitation cards
- `diwali`, `uttarayan`, `navratri` festival budgets
- `monthly-gujarati-household` — kirana, dairy, electricity, gas, maid, driver, emi, school fees, petrol

## 11. Docs Module (`dokfin docs`)

Document catalog. Encrypted storage for sensitive.

```
dokfin docs add <file> --tags pan,aadhaar,property --category identity|property|tax|insurance|loan|other
dokfin docs list [--tags] [--category] [--format json]
dokfin docs search <query>
dokfin docs view <id>              # decrypt and open
dokfin docs encrypt <id>
dokfin docs decrypt <id>
dokfin docs reminder add <doc-id> --type renewal|expiry --due-date
dokfin docs reminder upcoming [--days 30]
dokfin docs share <id> --password   # generate password-protected encrypted share
```

**Auto-tag suggestions via filename patterns:**
- PAN_*.pdf → identity, pan
- LIC_*.pdf → insurance, lic
- _7_12_*.pdf → property, satbara (7/12 utara — Gujarati land record)
- _invoice_*.pdf → invoice, business
- ITR_*.pdf → tax, itr

## 12. Report Module (`dokfin report`)

```
dokfin report networth [--date] [--format json|csv]
dokfin report pnl [--from] [--to] [--by category|account] [--format json]
dokfin report cashflow [--from] [--to] [--format json]
dokfin report tax-ready <fy> [--format json]        # everything needed for ITR filing
dokfin report allocation [--format json]             # asset allocation pie
dokfin report summary <fy> [--format json]           # one-page financial summary
dokfin report export <format> --output <file>        # csv, json, pdf
```

## 13. Invoice Module (`dokfin invoice`)

For business owners. GST-compliant.

```
dokfin invoice create --customer --items <json> --gstin --date
dokfin invoice list [--customer] [--from] [--to] [--format json]
dokfin invoice pending                     # unpaid invoices
dokfin invoice export <id> --format pdf|json
dokfin invoice gst-return <period> [--format json]
```

## 14. Sync Module (`dokfin sync`)

Pull data from external sources.

```
dokfin sync bank-statement <file.pdf|file.csv> --bank hdfc|icici|sbi|axis|...
dokfin sync cams-pdf <file.pdf>              # CAMS mutual fund statement
dokfin sync nsdl-cas <file.pdf>              # NSDL CAS (Consolidated Account Statement)
dokfin sync zerodha-taxpnl <file.csv>
dokfin sync epfo-passbook <file.pdf>
dokfin sync aadhaar-profile <file.xml>        # mAadhaar XML export
dokfin sync gst-2a <file.json>               # GST 2A data
```

Parsers for each format. Each parser = separate testable unit.

## 15. Data Model (SQLite)

```sql
-- Core: immutable journal entries
books(id, name, currency, created_at)
accounts(id, book_id, name, type, parent_id, created_at)
entries(id, book_id, date, narration, created_at, is_reversal, reverses_entry_id)
entry_lines(id, entry_id, account_id, amount, side)  -- side: debit/credit

-- Portfolio
holdings(id, type, symbol, name, quantity, avg_price, created_at)
transactions(id, holding_id, type, quantity, price, date, charges, broker)
chit_funds(id, name, total_months, monthly_amount, start_date, current_month)
chit_auctions(id, chit_id, month_number, discount_amount, winner)
gold_holdings(id, form, grams, purity, buy_price_per_gram, buy_date)

-- Real Estate
properties(id, name, type, address, buy_date, buy_price, current_value, area_sqft)
property_docs(id, property_id, doc_id)
rentals(id, property_id, tenant_name, monthly_rent, start_date, security_deposit)
rent_payments(id, rental_id, month, amount, paid_date, status)

-- Loans
loans(id, type, lender, principal, rate_pa, tenure_months, start_date, emi)
loan_repayments(id, loan_id, date, amount, principal_component, interest_component, is_prepayment)

-- Insurance
policies(id, type, provider, policy_no, sum_assured, premium, premium_freq, 
         start_date, maturity_date, nominee_name, nominee_relation)
premium_payments(id, policy_id, due_date, paid_date, amount)

-- Family
family_members(id, name, pan, dob, relation)
expense_splits(id, description, date, paid_by_id)
expense_split_lines(id, split_id, member_id, amount)

-- Budget
budgets(id, name, period_type, total_limit, start_date, end_date)
budget_categories(id, budget_id, name, limit)
budget_actuals(id, budget_category_id, month, amount)

-- Documents
documents(id, file_path, original_name, category, added_date, encrypted)
document_tags(id, document_id, tag)
document_reminders(id, document_id, reminder_type, due_date, notified)

-- Invoices
invoices(id, invoice_no, customer_name, customer_gstin, date, due_date, total, status)
invoice_items(id, invoice_id, description, hsn_code, quantity, rate, gst_rate, amount)
```

## 16. CLI Design Patterns

Every command follows:

```
dokfin <module> <entity> <action> [required-args] [--optional-flags]
```

### Output formats (global flag):
- `--format json` — machine-readable, default
- `--format csv` — spreadsheet import
- `--format table` — human-readable terminal table
- `--output <file>` — write to file instead of stdout

### Exit codes:
- `0` — success
- `1` — user error (bad input, missing required)
- `2` — data error (duplicate, constraint violation)
- `3` — system error (DB locked, disk full)
- `4` — encryption/decryption error

### Dry run:
- `--dry-run` on any mutating command — validates input, shows what would happen, exits 0

### Idempotency:
- `create` with same unique key → error code 2 + error message to stderr
- `import` with `--dedupe` flag skips already-imported records

### Verbosity:
- `-v` — show what's happening
- `-vv` — show debug info
- Default: silent on success

## 24. Dogfood Breakage Report — 25 Real-World Scenarios

### Scenario 1: Multiple Books + Cross-Book Net Worth

**Story:** Bhupendra runs kirana store (book: `kirana`). Family has personal book (`family`). HUF has separate book (`shah-huf`). Vipul's CA firm has its own book (`vipul-ca`). Net worth must aggregate across all books.

**Break:** Current design has `dokfin report networth` but it ties to one book. No cross-book aggregation.

**Fix:** Add `dokfin report aggregate --books family,kirana,shah-huf,vipul-ca --format json`. New entity table links books into a "group" (e.g., "shah-parivaar"). Report module can query across all books in the group.

### Scenario 2: HUF as Entity

**Story:** Shah HUF has its own PAN (AADHS3456H), own bank account, own demat, own gold. But HUF members (Bhupendra, Vipul, Jay) are same individuals as in `family` book.

**Break:** HUF is neither a family member nor just another book. It's a legal entity with coparceners. Need to model HUF separately.

**Fix:** Add `dokfin entity create --type huf|individual|company|trust --pan <pan> --name <name>`. Entities own books, own assets. Family members link to entities (one individual can be linked to multiple entities — e.g., Bhupendra is individual + HUF karta).

### Scenario 3: Chit Fund Member Default

**Story:** Bhupendra participates in a chit fund. Month 8, foreman announces Vijaybhai (member #3) defaulted. Bhupendra's chit now has a ₹6,000 loss booked.

**Break:** Chit module has no default/member-loss tracking.

**Fix:** Add `members` table to chit_funds. `chit_members(id, chit_id, member_name, monthly_contribution, status: active|defaulted|paid_out)`. When foreman defaults, `dokfin portfolio chit auction-loss <chit> --month --amount --reason default_by_member`.

### Scenario 4: Gold Pledged for Loan

**Story:** Kokila pledged 120g gold bangles as collateral for Bhupendra's business loan. Gold still tracked in portfolio gold. Loan tracked in loan module. No link between them.

**Break:** Asset backing a liability — no way to express this relationship.

**Fix:** Add `asset_pledges(id, asset_type, asset_id, loan_id, pledged_date, released_date)`. Commands: `dokfin loan collateral link --asset-type gold --asset-id <id> --loan-id <id>` and `dokfin loan collateral release <pledge-id>`.

### Scenario 5: Cross-Book Reimbursement

**Story:** Bhupendra's kirana store paid ₹15,000 for a family wedding tent supplier on the business account (used GST input credit). Later, family reimburses the business. This is a cross-book transfer.

**Break:** No cross-book entry mechanism.

**Fix:** Add `dokfin ledger xfer --from-book kirana --from-account "Bank:BOB:Current" --to-book family --to-account "Bank:BOB:Savings" --amount 15000 --narration "Reimburse wedding tent payment"`. Internally, this creates an entry in each book linked by a `cross_book_ref` UUID.

### Scenario 6: Inheritance / Succession

**Story:** If Raman Dada passes away. His LIC policies mature to nominees. His PPF transfers to nominee. His post office accounts need closure. His gold coins distributed to grandchildren per his verbal will.

**Break:** No inheritance workflow. No way to mark entity as deceased and trigger transfer.

**Fix:** Add `dokfin family succession start --member raman --date-of-death 2025-12-01`. This creates a "succession event" that freezes the member's asset changes. Then: `dokfin family succession transfer --from-member raman --asset-type ppf --to-member vipul --basis nominee`. Reports: `dokfin family succession report --member raman`.

### Scenario 7: Wedding Budget with Multiple Contributors

**Story:** Priya's wedding (already happened, ₹15L+). Expenses shared by Bhupendra (₹10L), Vipul (₹3L), Jay (₹2L). Some expenses paid by groom's side (barat expenses). Budget tracked total but not who-contributed-what.

**Break:** Budget module has no contributor/payer tracking. `dokfin budget` only shows actual vs budget — not who paid.

**Fix:** Add `budget_contributions(id, budget_id, contributor_type: member|entity|external, contributor_id, amount, date)`. Commands: `dokfin budget contribute <budget> --by bhupendra --amount 1000000` and `dokfin budget summary <budget> --by contributor`.

### Scenario 8: Stock Corporate Actions

**Story:** Vipul holds 150 Reliance shares. Reliance announces 1:1 bonus. Now he has 300 shares. Cost basis per share halves. Later, a stock split 10:1. TCS announces ₹28/share dividend.

**Break:** Portfolio module has buy/sell only. No corporate action handling. Bonus shares don't appear. Dividends not tracked.

**Fix:** Add `dokfin portfolio corporate-action apply --holding <id> --type bonus|split|rights|dividend --ratio "1:1" --date`. Bonus adjusts quantity and average price. Split adjusts quantity. Dividend creates income entry in ledger. Rights creates a new holding opportunity.

### Scenario 9: TDS Tracking Per Transaction

**Story:** Bhupendra's FDs earn ₹60,000 interest. Bank deducts 10% TDS = ₹6,000. Rent from village land ₹24,000 — tenant deducts 10% TDS. Vipul gets ₹3L consulting fee from client — client deducts 10% TDS. Each TDS entry must link to its source transaction for ITR filing.

**Break:** Tax module has `dokfin tax tds list <fy>` but no mechanism to link TDS to its source income entry.

**Fix:** TDS entries are regular journal entries with `tds_section` and `linked_entry_id` fields. When recording interest income: `dokfin ledger entry create --debit "TDS Receivable:6000" --debit "Bank:5000" --credit "Interest Income:11000" --tds-section 194A --linked-transaction <entry-id>`. Tax report aggregates by section.

### Scenario 10: Bank Reconciliation

**Story:** Bhupendra imports bank statement CSV. Kirana book has entries for May 2024. Bank statement shows 3 entries not in the book: bank charges ₹236, interest credited ₹89, a cheque deposited by customer ₹12,500.

**Break:** Sync module imports but doesn't reconcile. Can't identify unmatched entries.

**Fix:** `dokfin sync bank-statement <file> --bank bob --book kirana --reconcile`. This imports statement entries and flags: `matched`, `unmatched_in_book`, `unmatched_in_statement`. Then: `dokfin sync bank-reconcile <book> <account> --month 2025-05` shows reconciliation report. User adds missing entries via ledger.

### Scenario 11: EMI Late Fee and Grace Period

**Story:** Vipul's home loan EMI due on 5th June. Auto-debit failed (weekend + insufficient balance — trading margin blocked funds). Manual payment made on 9th with ₹590 late fee + next EMI's pro-rata interest.

**Break:** Loan module assumes perfect payments on exact dates. No late fee, no grace period.

**Fix:** Add `dokfin loan emi pay <loan-id> --date 2025-06-09 --amount 35290` (₹34,700 EMI + ₹590 late fee). Loan model has `grace_days` (default 5), `late_fee_fixed`, `late_fee_percent`. Whatif command: `dokfin loan whatif late <loan-id> --days 3`.

### Scenario 12: Configurable Fiscal Year (Vikram Samvat)

**Story:** Bhupendra's kirana store closes books on Kartak Sud 1 (Gujarati New Year, ~Oct/Nov). Not April-March. All reports, P&L, balance sheet must work on this fiscal calendar.

**Break:** Fiscal year assumed April-March implicitly. Vikram Samvat year 2081 runs Nov 2024 to Oct 2025.

**Fix:** `dokfin config set --fiscal-year-start "kartak-sud-1"` or `--fiscal-year-start "2024-11-01"`. All date-range commands accept `--fy` flag with custom start. Report module uses configured fiscal year for aggregation.

### Scenario 13: Gold Making Charges and GST

**Story:** Kokila buys a new gold necklace: 50g × ₹7,200/g = ₹3,60,000 gold value. Making charges: 12% = ₹43,200. GST on making: 3% = ₹1,296. Total paid: ₹4,04,496. Investment value vs. actual cost differ.

**Break:** Gold tracking has only `grams` and `buy_price_per_gram`. Making charges and GST lost.

**Fix:** Gold holdings schema extended: `gold_holdings(..., grams, gold_rate_on_date, making_charges, making_charges_percent, gst_on_making, total_paid)`. Commands: `dokfin portfolio gold add --form physical --grams 50 --gold-rate 7200 --making-charges 43200 --gst 1296`. Reports can show "gold melt value" vs "acquisition cost".

### Scenario 14: F&O Rollover Operation

**Story:** Vipul holds Nifty 27JUN futures. Expiry is June 27. On June 25, he rolls to 25JUL futures. This is not simply sell-JUN + buy-JUL — the spread matters, and the roll cost is a single transaction.

**Break:** Only `sell` and `buy` operations for F&O. Rollover = 2 transactions, hard to track as one operation.

**Fix:** `dokfin portfolio fno rollover --from-holding <id> --to-symbol NIFTY --to-expiry 2025-07-25 --quantity 100 --roll-spread 85`. Auto-closes old holding, creates new, records roll cost.

### Scenario 15: Streedhan Ownership

**Story:** Kokila's gold (400g) is her streedhan — legally hers alone. Rina's wedding set (150g) is hers. Priya's remaining 60g at parents' home is Priya's. Bhupendra's 200g coins are HUF property. Family report should show total but also per-individual gold.

**Break:** Gold holdings have no `owner_id` field.

**Fix:** Add `owner_entity_id` to `gold_holdings`, `holdings`, `properties`. Reports support `--by-owner` flag. `dokfin family member networth <name>` includes all assets owned by that member. Gold report: `dokfin portfolio gold list --owner rina`.

### Scenario 16: Loan Prepayment — EMI vs Tenure

**Story:** Vipul gets ₹2L bonus. Wants to prepay home loan. Bank asks: reduce EMI or reduce tenure? Reduces tenure from 18 years remaining to 14 years → saves ₹7.2L interest. Or reduces EMI by ₹1,200/month → saves ₹3.8L interest.

**Break:** `dokfin loan whatif --prepayment` only shows one outcome.

**Fix:** `dokfin loan whatif compare <loan-id> --prepayment 200000` — outputs both options as JSON: `{ "reduce_emi": { "new_emi": ..., "interest_saved": ... }, "reduce_tenure": { "new_tenure_months": ..., "interest_saved": ... } }`.

### Scenario 17: GST Input Tax Credit Chain

**Story:** Priya's boutique buys fabric (₹50,000 + 5% GST = ₹52,500, ITC = ₹2,500 pending), thread (₹2,000 + 12% GST = ₹2,240, ITC = ₹240), buttons (₹5,000 + 5% GST = ₹5,250, ITC = ₹250). She stitches a lehenga, sells for ₹30,000 + 5% GST = ₹31,500. Output tax: ₹1,500. Input credit: ₹2,990. Net: ₹1,490 refundable.

**Break:** `dokfin invoice gst-return` is per-period aggregate. ITC is not tracked per-invoice, so can't match purchase ITC to sale.

**Fix:** Add `invoice_itc` table linking purchase invoices to their ITC amounts. `dokfin invoice itc list [--pending] [--period]`. Each purchase invoice records `hsn_code`, `taxable_value`, `cgst`, `sgst`, `igst`. GST return report automatically matches ITC.

### Scenario 18: Document Reference Chain

**Story:** Bhupendra's PAN card expires. It is referenced by: 3 bank accounts, 1 demat account, 5 insurance policies (as nominee document), 2 loan applications, 4 FD accounts. When PAN updates, which entities need the new PAN?

**Break:** Documents are tagged but no "where is this document referenced" reverse query.

**Fix:** Add `entity_references(id, entity_type, entity_id, doc_id, field_name)`. Whenever a document ID is used in creating another entity, auto-record the reference. `dokfin docs referenced-by <doc-id>` returns all entities that reference it. `dokfin docs replace <old-doc-id> <new-doc-id>` updates all references.

### Scenario 19: Joint Demat and Ownership Split

**Story:** Vipul and Rina have joint demat. Rina contributes 60% of capital, Vipul 40%. Net worth report: who "owns" these holdings?

**Break:** `holdings` table has no ownership split.

**Fix:** `holdings` gets `ownership_type: sole|joint|huf` and a `joint_owners` JSON: `[{"owner_id": "vipul", "share_percent": 40}, {"owner_id": "rina", "share_percent": 60}]`. Net worth report splits joint holdings by share. Default 50-50 if unspecified.

### Scenario 20: Property Rent Tax Attribution ≠ Ownership

**Story:** Property owned 50-50 by Bhupendra and Raman (village land). But rent ₹24,000/year goes entirely to Bhupendra's account for tax efficiency (lower slab). Tax report must attribute rental income to Bhupendra alone.

**Break:** Rent linked to property, property linked to owners. But rent income recipient ≠ owner.

**Fix:** `rentals` gets `rent_received_by_entity_id` — the entity that receives rent for tax purposes. Default to property owners (split by ownership). Can override. Tax report uses `rent_received_by` for income attribution, not property ownership.

### Scenario 21: Multi-Currency (NRI Transfers)

**Story:** Cousin Nilesh in London sends £5,000 for Dada's medical expenses. Received as ₹5,20,000 (after forex conversion). How to record? Not income (it's a gift). Should credit Dada's bank account and debit... what?

**Break:** No multi-currency handling. No "gift received" account type.

**Fix:** Add `dokfin ledger entry create --debit "Bank:BOB:520000" --credit "Capital:Gift:Received:520000" --original-currency GBP --original-amount 5000 --fx-rate 104.0 --narration "Gift from Nilesh for medical"`. Books can have optional `base_currency`. Cross-currency entries auto-calculate. Report can show `--original-currency` breakdown.

### Scenario 22: Settlement Timeline (T+2)

**Story:** Vipul sells 50 Reliance shares at ₹2,890 on June 2 (Monday). Funds appear in trading account June 4 (Wednesday). On June 2, his net worth shows ₹1,44,500 more but cash hasn't arrived. Real net worth should distinguish settled vs unsettled.

**Break:** Portfolio sell marks holding sold immediately. Cash appears instantly.

**Fix:** `transactions` get `settlement_date` and `settlement_status: pending|settled|failed`. `dokfin portfolio value --date 2025-06-02` shows both "adjusted value" (including unsettled) and "settled value" (only settled). `dokfin report networth --settled-only`.

### Scenario 23: PPF Maturity Options

**Story:** Raman's PPF matures after 25 years (extended 3 times). Options: withdraw fully (₹18.5L), extend 5 more years with contributions, extend without contributions, or partial withdrawal. Dada is conflicted.

**Break:** PPF treated as generic holding. No maturity, extension, or partial withdrawal tracking.

**Fix:** PPF holding type gets: `ppf_accounts(id, account_no, opened_date, maturity_date, extended_count, extension_type: with_contribution|without_contribution|none, partial_withdrawals_allowed_from)`. Commands: `dokfin portfolio ppf list`, `dokfin portfolio ppf mature <id>`, `dokfin portfolio ppf extend <id> --type with-contributions --years 5`, `dokfin portfolio ppf withdraw-partial <id> --amount`.

### Scenario 24: Insurance Claim Tracking

**Story:** Kokila hospitalized for 4 days. Hospital bill: ₹1,80,000. Insurance (Star Health) approval: ₹1,50,000 cashless. Balance ₹30,000 paid by Vipul from pocket. ₹30,000 claimed as reimbursement later. Insurance pays ₹27,000 (deducted ₹3,000 as non-medical).

**Break:** Insurance module only tracks premiums and maturity. No claim lifecycle.

**Fix:** `insurance_claims(id, policy_id, claim_type: cashless|reimbursement, hospital_name, admission_date, discharge_date, total_bill, claimed_amount, approved_amount, cashless_amount, reimbursement_amount, out_of_pocket, status: filed|approved|partially_approved|rejected|paid)`. Commands: `dokfin insurance claim file --policy <id> --type cashless --bill 180000 --claimed 180000`, `dokfin insurance claim status <id>`, `dokfin insurance claim list [--year]`.

### Scenario 25: Earmarked / Goal-Tagged Assets

**Story:** FD of ₹2L in Priya's name is actually earmarked for Meera's MBA 2030. PPF of ₹18.5L — Raman thinks ₹10L is for his own final expenses, ₹8.5L for distribution. Rina's SBI Bluechip SIP (₹1.85L) is tagged "Meera Education 2030".

**Break:** All assets are in one pool. No way to say "this ₹2L FD is for Priya's boutique expansion" vs "this ₹2L FD is for emergency".

**Fix:** `holdings`, `fd_holdings`, `ppf_accounts`, etc. all get `goal_tag` (optional FK to goals table). `goals(id, name, target_amount, target_date, entity_id)`. Commands: `dokfin goal create --name "Meera MBA 2030" --target 1500000 --date 2030-06-01`, `dokfin goal assign --goal <id> --holding <id>`. Reports: `dokfin report networth --by-goal`, `dokfin goal progress`.

## 25. Refined Module Map (v2)

```
dokfin
├── entity      — Individuals, HUF, companies, trusts (NEW)
├── goal        — Financial goals with asset earmarking (NEW)
├── ledger      — Double-entry accounting, cross-book transfers
├── portfolio   — Investments + corporate actions + PPF lifecycle
├── realestate  — Properties, ownership, rent attribution
├── loan        — EMI, amortization, prepayment comparison, late fees, collateral
├── tax         — ITR data, capital gains, GST, TDS with source linking
├── insurance   — Policies, premiums, claims lifecycle
├── family      — Multi-member, succession/inheritance
├── budget      — Budgets with contributor tracking, multi-source
├── docs        — Document catalog, reference chains, encryption
├── report      — Cross-book aggregation, goal-aware net worth, tax-ready
├── invoice     — Business invoices, GST ITC chain
├── sync        — Bank reconciliation, broker/cams/nsdl/epfo importers
└── config      — Profile, fiscal year settings, encryption keys
```

---

## 26. Revised Data Model (Key Additions)

```sql
-- New: Entities (individuals, HUF, companies)
entities(id, name, type, pan, aadhaar, dob, status, dod, parent_entity_id)
entity_members(id, entity_id, member_entity_id, role)
  -- e.g.: entity=ShahHUF, member=Bhupendra, role=karta

-- Modified: Books link to entity
books(id, entity_id, name, currency, fiscal_year_start, created_at)

-- Modified: Holdings get ownership
-- + owner_entity_id, ownership_type, joint_owners JSON, goal_id
-- + settlement_date, settlement_status (for stock transactions)

-- New: Cross-book transfers
cross_book_refs(id, from_book_id, to_book_id, from_entry_id, to_entry_id, uuid)

-- New: Asset pledges (gold→loan, property→loan)
asset_pledges(id, asset_type, asset_id, loan_id, pledged_date, released_date, pledged_value)

-- New: Goals
goals(id, entity_id, name, target_amount, target_date, current_amount, status)

-- New: Budget contributors
budget_contributions(id, budget_id, contributor_type, contributor_id, amount, date, narration)

-- New: Insurance claims
insurance_claims(id, policy_id, claim_type, hospital_name, admission_date, discharge_date,
  total_bill, claimed_amount, approved_amount, cashless_amount, reimbursement_amount,
  out_of_pocket, status, filed_date, settled_date)

-- New: TDS entries linked to source transactions
-- (extend entry_lines with tds_section, linked_transaction_id)

-- New: Entity-document references
entity_references(id, entity_type, entity_id, doc_id, field_name)

-- New: PPF accounts (separate from generic holdings)
ppf_accounts(id, entity_id, account_no, opened_date, maturity_date, extended_count,
  extension_type, current_balance, annual_contribution, max_contribution)

-- New: Gold specific
gold_holdings(id, entity_id, form, owner_entity_id, grams, purity,
  gold_rate_per_gram_on_date, making_charges, making_charges_percent, gst_on_making,
  total_paid, buy_date, pledged, location, streedhan)

-- New: Chit fund members
chit_members(id, chit_id, member_name, monthly_contribution, status)
chit_defaults(id, chit_id, month_number, defaulting_member_id, loss_amount, booked)

-- New: Corporate actions
corporate_actions(id, holding_id, type, ratio, ex_date, record_date, applied)
dividends_received(id, holding_id, corporate_action_id, amount, tax_deducted, date)

-- New: ESOP tracking
esop_grants(id, entity_id, company_name, total_shares, vested_shares, strike_price,
  fmv, grant_date, vesting_start, vesting_schedule, exercised_shares)
```

## 27. Project Structure (Revised)

```
dokfin/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── cli/                    # clap derive per module
│   │   ├── mod.rs
│   │   ├── entity.rs           # NEW
│   │   ├── goal.rs             # NEW
│   │   ├── ledger.rs
│   │   ├── portfolio.rs
│   │   ├── realestate.rs
│   │   ├── loan.rs
│   │   ├── tax.rs
│   │   ├── insurance.rs
│   │   ├── family.rs
│   │   ├── budget.rs
│   │   ├── docs.rs
│   │   ├── report.rs
│   │   ├── invoice.rs
│   │   ├── sync.rs
│   │   └── config.rs
│   ├── core/
│   │   ├── mod.rs
│   │   ├── db.rs
│   │   ├── crypto.rs
│   │   ├── journal.rs         # Immutable append-only
│   │   ├── errors.rs
│   │   └── output.rs          # json/csv/table
│   ├── models/
│   │   ├── mod.rs
│   │   ├── entity.rs          # NEW
│   │   ├── goal.rs            # NEW
│   │   ├── book.rs
│   │   ├── account.rs
│   │   ├── entry.rs
│   │   ├── holding.rs
│   │   ├── gold.rs
│   │   ├── ppf.rs
│   │   ├── chit.rs
│   │   ├── fno.rs
│   │   ├── corporate_action.rs  # NEW
│   │   ├── property.rs
│   │   ├── rental.rs
│   │   ├── loan.rs
│   │   ├── insurance.rs
│   │   ├── claim.rs            # NEW
│   │   ├── family.rs
│   │   ├── succession.rs       # NEW
│   │   ├── budget.rs
│   │   ├── document.rs
│   │   ├── invoice.rs
│   │   ├── esop.rs             # NEW
│   │   └── cross_book.rs       # NEW
│   ├── parsers/
│   │   ├── mod.rs
│   │   ├── zerodha.rs
│   │   ├── cams.rs
│   │   ├── kfin.rs
│   │   ├── nsdl_cas.rs
│   │   ├── bank_statement.rs
│   │   ├── epfo.rs
│   │   ├── groww.rs
│   │   └── upstox.rs
│   └── reports/
│       ├── mod.rs
│       ├── networth.rs
│       ├── pnl.rs
│       ├── cashflow.rs
│       ├── allocation.rs
│       ├── tax_ready.rs
│       └── aggregate.rs        # NEW: cross-book
├── tests/
│   ├── integration/
│   │   ├── ledger_test.rs
│   │   ├── portfolio_test.rs
│   │   ├── cross_book_test.rs  # NEW
│   │   └── ...
│   └── common/
│       └── mod.rs
├── demo/                       # Demo database + characters
│   ├── characters.md
│   ├── seed.sql
│   └── stories/
├── migrations/
├── fixtures/
└── PLAN.md
```

## 28. Revised MVP Scope (Phase 1)

1. `dokfin entity` — core entity management (individual, HUF)
2. `dokfin ledger` — double-entry engine with cross-book transfer
3. `dokfin config` — init, profile, fiscal year
4. `dokfin report networth` — single book; aggregate deferred to Phase 2
5. `dokfin portfolio holding` — buy/sell/value with owner field
6. `dokfin docs add/list` — catalog, no encryption yet
7. `dokfin sync zerodha-tradebook` — first parser with reconciliation flag
8. `dokfin family member` — basic member CRUD linked to entities

## 29. Revised Phase 2

1. `dokfin loan` — EMI, schedule, late fee, prepayment comparison, collateral
2. `dokfin insurance` — policies, premiums, claims
3. `dokfin tax itr data` — capital gains, 80C, TDS sourcing
4. `dokfin portfolio` — corporate actions, PPF lifecycle, gold details
5. `dokfin report aggregate` — cross-book net worth
6. `dokfin goal` — goals + asset earmarking
7. `dokfin docs` encryption + reference chain tracking
8. `dokfin realestate` — properties, ownership, rent attribution
9. `dokfin family succession` — inheritance workflow

## 30. Revised Phase 3

1. `dokfin budget` — Gujarati templates, contributor tracking
2. `dokfin invoice` — GST ITC chain
3. `dokfin portfolio fno` + `chit` — rollover, defaults
4. `dokfin sync` — all parsers + reconciliation
5. `dokfin portfolio esop` — vesting, exercise tracking
6. `dokfin insurance claim` — full claim lifecycle
7. `dokfin report tax-ready` — comprehensive ITR data dump
8. Web dashboard (`dokfin serve`)

```
dokfin/
├── Cargo.toml              # Rust binary + library
├── src/
│   ├── main.rs             # CLI entry: clap derive
│   ├── lib.rs
│   ├── cli/
│   │   ├── mod.rs
│   │   ├── ledger.rs
│   │   ├── portfolio.rs
│   │   ├── realestate.rs
│   │   ├── loan.rs
│   │   ├── tax.rs
│   │   ├── insurance.rs
│   │   ├── family.rs
│   │   ├── budget.rs
│   │   ├── docs.rs
│   │   ├── report.rs
│   │   ├── invoice.rs
│   │   ├── sync.rs
│   │   └── config.rs
│   ├── core/
│   │   ├── mod.rs
│   │   ├── db.rs            # SQLite connection pool, migrations
│   │   ├── crypto.rs        # age encryption for docs
│   │   ├── journal.rs       # append-only journal engine
│   │   ├── errors.rs        # error types, exit code mapping
│   │   └── output.rs        # JSON, CSV, Table formatters
│   ├── models/              # SQLite ORM (rusqlite + structs)
│   ├── parsers/             # Bank statements, broker reports, CAMS, etc.
│   └── reports/             # Report generation logic
├── tests/                   # Integration tests (CLI-level)
│   ├── ledger_test.rs
│   ├── portfolio_test.rs
│   └── ...
├── migrations/              # SQL migration files
├── fixtures/                # Sample CSV/PDF for parser tests
└── PLAN.md
```

## 18. Testing Strategy (TDD)

### Unit tests (Rust `#[cfg(test)]`):
- Every parser function
- Every model CRUD operation
- Every report calculation
- Journal engine: entries → trial balance → P&L → balance sheet

### Integration tests (`tests/`):
- Spawn `dokfin` binary, assert stdout/stderr/exit code
- Each module gets integration test file
- Use temp SQLite DB for each test
- Use `--format json` and parse with serde for assertions

```
#[test]
fn test_ledger_create_book_and_account_and_entry() {
    let mut cmd = Command::cargo_bin("dokfin").unwrap();
    cmd.arg("ledger").arg("book").arg("create").arg("family");
    cmd.assert().success().stdout(predicate::str::contains("created"));

    // ... add accounts, create entry, check balance
}
```

### Test data:
- `fixtures/` directory with sample CSVs, PDFs
- `tests/common/mod.rs` with test helpers

### CI-friendly:
- `cargo test` runs everything
- `cargo test -- --nocapture` for verbose
- `cargo test ledger_` runs ledger tests only
- Code coverage via `cargo tarpaulin`

## 19. Tech Stack

| Component | Choice | Why |
|-----------|--------|-----|
| Language | **Rust** | Single binary, fast startup, no runtime deps, great CLI ecosystem |
| CLI framework | **clap** (derive) | Best Rust CLI, shell completions built-in |
| Database | **SQLite** (rusqlite) | Embedded, no server, ACID, perfect for local tool |
| Encryption | **age** (rage crate) | Modern, simple, file-level encryption |
| Terminal output | **tabled** + **comfy-table** | Pretty tables |
| Serialization | **serde + serde_json** | JSON output |
| CSV | **csv crate** | CSV parsing and generation |
| PDF parsing | **lopdf** or **pdf-extract** | Parse bank statements, CAMS PDFs |
| Async | **tokio** | Only if needed for network imports |
| Testing | **assert_cmd** + **predicates** | CLI integration testing |
| Shell completions | clap built-in | bash, zsh, fish completions auto-generated |

## 20. Comparison: CLI vs GUI for AI Agents

| Aspect | CLI (`dokfin`) | GUI (web/desktop) |
|--------|---------------|-------------------|
| Testability | `assert_cmd` + stdout parse | Selenium/Playwright, flaky |
| AI agent TDD | Agent writes test → runs → sees pass/fail | Agent can't see visual output |
| Pipelines | Pipe to jq, csv, grep | None |
| Scriptability | `dokfin report networth && dokfin report pnl` | Can't script |
| Headless server | Native | Need Xvfb or headless browser |
| Offline | Works | Works but harder test |
| Speed | Sub-millisecond startup | Browser/Electron startup 2-5s |

## 21. MVP Scope (Phase 1)

1. `dokfin ledger` — core double-entry engine
2. `dokfin config` — init, profile setup
3. `dokfin report networth` — needs ledger + portfolio basics
4. `dokfin portfolio holding` — basic buy/sell, value
5. `dokfin docs add/list` — document catalog (no encryption yet)
6. `dokfin sync zerodha-tradebook` — first parser

## 22. Phase 2

1. `dokfin loan` — EMI, schedule
2. `dokfin insurance` — policies, premium reminders
3. `dokfin tax itr data` — capital gains, 80C
4. `dokfin family` — multi-member
5. `dokfin portfolio import cams/pdf`
6. `dokfin docs` encryption
7. `dokfin realestate`

## 23. Phase 3

1. `dokfin budget` with Gujarati templates
2. `dokfin invoice` with GST
3. `dokfin portfolio fno` + `chit`
4. `dokfin sync` all remaining parsers
5. Web dashboard (read-only, served by same binary via `dokfin serve`)
6. `dokfin report export pdf`
