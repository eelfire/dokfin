# Demo Stories — LLM Simulation Scenarios

Each story = a real-world Gujarati household financial event. LLM acts as the family's financial manager
using `dokfin` CLI to record, query, and report on these events.

Format:
1. Context (what happened)
2. DokFin commands to execute
3. Expected output(s) (test assertions)

---

## Story 1: Monthly Household Close — June 2025

**Context:** It's June 1, 2025. Kokila reviews May expenses. She has 3 receipts: grocery ₹18,700 (₹800 short from budget), milk ₹4,100 (₹100 over), vegetables ₹2,900 (saved ₹100). She wants the actual May budget vs plan report.

```bash
# Query May 2025 budget track
dokfin budget track budget-household-may2025 --format table

# Expected output: 9 rows showing category, budget, actual, variance
# Grocery: budget 20000, actual 19500, saved 500 (note: Kokila's count is 18700 but DB has 19500)
# Electricity: budget 4000, actual 4200, over 200
# Total: budget 50000, actual 47700, saved 2300
```

```bash
# Vipul asks: what's the family net worth as of today?
dokfin report networth --date 2025-06-01 --format json

# Expected: JSON with assets (bank balances, gold at market rate, property values,
# stock portfolio at current market) minus liabilities (home loan, car loan, CC loan)
```

```bash
# Kokila asks: which LIC premiums are due in the next 3 months?
dokfin insurance premium due --months 3 --format table

# Expected: 1 row — lic-kokila-own ₹5,200 due 2025-08-01 (pending)
```

---

## Story 2: Vipul's F&O Anxiety

**Context:** June 2, 2025. Market opens gap-down. Vipul's Nifty 27JUN 22600 PE jumps from ₹195 to ₹310. His BankNifty CE crashes from ₹620 to ₹480. He wants to check total F&O P&L and decide whether to exit the BankNifty position.

```bash
# Check active F&O positions with current P&L
dokfin portfolio fno list --entity vipul --format json

# Expected: 3 positions with calculated unrealized P&L
# Nifty PE: bought 248, current 310, qty 100 → +₹6,200
# BankNifty CE: bought 510, current 480, qty 30 → -₹900
# Reliance FUT: bought 2885, current 2890, qty 250 → +₹1,250
# Total F&O P&L: +₹6,550
```

```bash
# Vipul exits BankNifty CE at 480 (loss of ₹900)
dokfin portfolio fno exit fno-banknifty-12jun-ce --exit-price 480 --date 2025-06-02

# Check updated F&O P&L
dokfin portfolio fno pnl --entity vipul --format json
# Expected: Realized P&L for BankNifty CE = -₹900, Unrealized for others
```

---

## Story 3: Jay's ESOP Dilemma

**Context:** June 3, 2025. Jay's startup just raised Series D. FMV jumps from ₹2,400 to ₹3,800 per share. He has 4,800 vested shares unexercised. He logs into dokfin to check his net worth impact and tax implications.

```bash
# Update ESOP FMV
dokfin portfolio esop update esop-jay-startup --fmv 3800

# Check Jay's comprehensive net worth
dokfin report networth --entity jay --format json

# Expected: Paper net worth increases by (3800-2400) * 4800 = ₹67.2L
# Includes: US stocks (converted to INR), crypto, MFs, FDs, EPF, ESOPs
# Jay's total net worth now crosses ₹1Cr for the first time
```

```bash
# What would exercising 1000 shares cost + tax?
dokfin portfolio esop whatif-exercise esop-jay-startup --shares 1000 --format json

# Expected: exercise cost = 1000 * 800 = ₹8,00,000
# Perquisite tax = (3800 - 800) * 1000 = ₹30,00,000 taxable as salary → ~₹10L tax
```

---

## Story 4: Priya's GST Confusion

**Context:** June 5, 2025. Priya sold a wedding lehenga to a client: ₹55,000 + 5% GST = ₹57,750. She bought raw material worth ₹28,000 with GST ₹1,400. Her CA (Vipul) needs her to log everything properly. She's mixing SBI personal and business accounts.

```bash
# Create purchase invoice (raw material)
dokfin invoice create --book priya-boutique --customer "Priya's boutique (self)" \
  --date 2025-06-02 --due-date 2025-06-02 \
  --items '[{"desc":"Silk fabric 20m","hsn":"5007","qty":20,"rate":900,"gst_rate":5},
            {"desc":"Zari border 15m","hsn":"5808","qty":15,"rate":300,"gst_rate":5}]' \
  --status paid --format json

# Create sale invoice
dokfin invoice create --book priya-boutique --customer "Neha Shah" \
  --date 2025-06-05 --items '[{"desc":"Bridal Lehenga Custom","hsn":"6204","qty":1,"rate":55000,"gst_rate":5}]' \
  --format json

# Check pending ITC
dokfin invoice itc list --book priya-boutique --pending --format json

# Expected: ITC available ₹1,400 (from purchase), Output tax ₹2,750 (from sale)
# Net GST payable: ₹1,350
```

```bash
# Vipul suggests: separate bank account for boutique
dokfin family member update priya --note "Need separate SBI business acct. Current: personal+ biz mixed"
```

---

## Story 5: Raman Dada's PPF Maturity Crisis

**Context:** June 8, 2025. Raman gets a letter from SBI: his PPF matures on June 30, 2025 (already extended 3 times). He's torn: withdraw all ₹18.5L, extend without contribution, or take partial withdrawal. He asks Vipul to run scenarios.

```bash
# View PPF details
dokfin portfolio ppf show ppf-raman --format json

# Expected: account_no, opened 1985, matured initially 2010, extended 3x without contribution,
# current balance 18,50,000, no annual contribution since 2010
```

```bash
# Scenario 1: withdraw all → ₹18.5L in bank, but loses tax-free compounding
# Scenario 2: extend 5 years without contribution → at 7.1% becomes ₹26.1L
# Scenario 3: extend 5 years with ₹1.5L/year contribution → ₹36.4L
dokfin portfolio ppf whatif ppf-raman --scenarios all --format json

# Expected: JSON array with 3 scenarios showing projected values at 2030
```

```bash
# Raman decides: extend 5 years without contribution. Partial withdraw ₹5L for granddaughter Meera's education.
dokfin portfolio ppf extend ppf-raman --type without-contribution --years 5
dokfin portfolio ppf withdraw-partial ppf-raman --amount 500000 --date 2025-06-10 --narration "Meera's education corpus"
```

---

## Story 6: Kokila's Gold Audit

**Context:** June 10, 2025. Kokila checks her gold diary. She notices 60g Priya's streethan still in bank locker. Priya called saying she wants to take it to Ahmedabad. Also, gold prices hit ₹7,300/g (22K). She wants a full gold report with ownership breakdown.

```bash
# Full gold report
dokfin portfolio gold list --format table --sort-by value

# Expected: 10 gold entries, total ~720g, total melt value at current rate
# Priya's 60g → 60 * 7300 = ₹4,38,000
```

```bash
# Gold by owner
dokfin portfolio gold list --by-owner --format json

# Expected grouped by owner_entity_id:
# {kokila: 310g ~₹22.6L, rina: 150g ~₹10.95L, priya: 60g ~₹4.38L, shah-huf: 200g ~₹14.6L, raman: 50g ~₹3.65L, vipul: 50g SGB ~₹3.6L}
```

```bash
# Transfer Priya's gold ownership (formally, it was always hers but update record + location)
dokfin portfolio gold update gold-priya-left-at-home --location "with-priya-ahmedabad" --note "Transferred to Priya on 2025-06-10"
dokfin ledger entry create book-family --date 2025-06-10 \
  --narration "Priya streethan gold transferred to her custody" \
  --meta '{"event":"gold_transfer","from_location":"bank-locker","to_location":"priya-ahmedabad","grams":60}'
```

---

## Story 7: Bhupendra's Kirana Tax Planning

**Context:** June 12, 2025. Bhupendra realizes his kirana store has crossed ₹40L turnover this year (FY 2024-25). He needs to switch from composition scheme (5% on turnover, no ITC) to regular GST scheme. Vipul runs the numbers.

```bash
# Kirana store P&L for FY 2024-25 (partial year)
dokfin ledger pnl book-kirana --from 2024-04-01 --to 2025-05-31 --format json

# Expected: Income (sales) ~₹42L, COGS ~₹36L, gross ~₹6L, expenses ~₹3L, net ~₹3L
```

```bash
# GST comparison: composition vs regular
dokfin tax gst compare-scheme --book kirana --fy 2024-25 --format json

# Expected: composition GST = 5% of 42L = 2.1L
# Regular GST: output 5% = 2.1L, ITC from purchases = 5% of 36L = 1.8L, net = 0.3L
# Savings if switching: ₹1.8L/year
```

```bash
# But regular scheme = more compliance. Vipul's recommendation
dokfin tax recommend-scheme --book kirana --format json
# Expected: { "recommendation": "regular", "savings": 180000, "additional_compliance_cost": 30000, "net_benefit": 150000 }
```

---

## Story 8: Family Medical Emergency

**Context:** June 15, 2025. Kokila slips in bathroom, fractures wrist. Rushed to Sterling Hospital. Surgery + 3 days stay. Bill: ₹2,60,000. Insurance claim filed. Vipul needs to track claim + out-of-pocket.

```bash
# File insurance claim
dokfin insurance claim file --policy health-family --type cashless \
  --hospital "Sterling Hospital, Vadodara" \
  --admission-date 2025-06-15 --discharge-date 2025-06-18 \
  --total-bill 260000 --claimed-amount 260000

# Expect: claim ID returned, initial status "filed"
```

```bash
# Record out-of-pocket payment (₹35,000 — non-medical items insurance won't cover)
dokfin ledger entry create book-family --date 2025-06-18 \
  --narration "Kokila wrist surgery — out of pocket payment" \
  --debit "Expense:Medical:35000" --credit "Bank:HDFC:Vipul:35000"
```

```bash
# Check medical expenses this year vs budget
dokfin report pnl book-family --from 2025-04-01 --to 2025-06-18 --by category --format json
# Expected: Medical category showing spike in June
```

```bash
# Update claim after settlement
dokfin insurance claim update <claim-id> --status approved --approved-amount 225000 \
  --cashless-amount 225000 --out-of-pocket 35000 --settled-date 2025-06-30
```

---

## Story 9: Jay's Remittance — Send Money or Invest?

**Context:** June 25, 2025. Jay's ₹50,000 monthly remittance to family. He's wondering: should he keep sending ₹50K or invest ₹30K in a family joint fund and send only ₹20K? Discusses with Vipul.

```bash
# Record remittance
dokfin ledger entry create book-family --date 2025-06-25 \
  --narration "Jay monthly remittance June" \
  --debit "Bank:HDFC:Vipul:50000" --credit "Income:Remittance:Jay:50000" \
  --tags remittance,jay
```

```bash
# Jay's investment performance vs remittance
dokfin portfolio pnl --entity jay --from 2024-06-01 --to 2025-06-25 --format json

# Expected: total investment return (MFs + stocks + crypto + US) 
# Compare: remittance (₹6L/year) vs potential investment growth
```

```bash
# Net worth evolution for Jay
dokfin report networth --entity jay --date 2025-01-01 --format json
dokfin report networth --entity jay --date 2025-06-25 --format json
# Expected: 6-month change in Jay's net worth
```

---

## Story 10: Vipul's Tax Loss Harvesting

**Context:** June 28, 2025. End of quarter. Vipul's F&O year-to-date P&L: -₹45,000. He has unrealized profit in Reliance (+₹66,000) and HDFC Bank (+₹32,000). Should he book losses in some stocks to offset gains?

```bash
# Check capital gains for FY 2024-25
dokfin tax itr capital-gains 2024-25 --entity vipul --format json

# Expected: 
# STCG: from F&O and delivery stocks held < 12 months
# LTCG: Reliance bought June 2023 (>12 months), HDFC Bank bought Aug 2023 (>12 months)
# LTCG threshold: ₹1.25L/year tax-free
```

```bash
# Which stocks can be harvested for tax loss?
dokfin tax harvest losses --entity vipul --fy 2024-25 --format json

# Expected: any stocks with loss since purchase (none in current demo, but F&O loss of ₹45K can offset)
# Note: F&O is business income, not capital gains — different treatment
```

```bash
# Vipul's estimated tax liability
dokfin tax itr estimate --entity vipul --fy 2024-25 --format json
# Expected: break down by income head (CA profession, F&O, capital gains, interest)
```

---

## Story 11: Priya Wants Boutique Expansion Loan

**Context:** July 1, 2025. Priya wants to expand her boutique. Needs ₹5L for new shop deposit, 2 more sewing machines, and initial inventory. She's scared of loans but Vipul suggests a Mudra loan (government scheme for women entrepreneurs, low interest, no collateral).

```bash
# Check Priya's current financial health
dokfin report networth --entity priya --format json

# Expected: current net worth ~₹8.3L (boutique + FD + PPF + gold)
# Debt: zero
```

```bash
# Calculate loan affordability
dokfin loan whatif new --principal 500000 --rate 8.5 --tenure 36 --format json

# Expected: EMI ₹15,800/month. Priya's boutique profit ~₹28K/month → EMI is 56% of profit → risky
# Suggestion: ₹3L loan → EMI ₹9,500/month → 34% of profit → comfortable
```

```bash
# Create the loan application
dokfin loan create --entity priya-boutique --type business \
  --lender "SBI Mudra" --principal 300000 --rate 8.5 --tenure 36 \
  --start-date 2025-07-15 --emi 9500 \
  --purpose "Boutique expansion: 2 sewing machines, fabric inventory, shop renovation"
```

---

## Story 12: Rina's Kids' Education Goal Review

**Context:** July 5, 2025. Rina's quarterly review of education goals. SIP auto-debits went through. She checks if both kids' education corpus is on track.

```bash
# Check Meera's education goal progress
dokfin goal progress goal-meera-edu --format json

# Expected: target ₹15L, current ₹9.65L, age 12, years remaining: 7 (2030 - 2023)
# On track: needs ~₹5.35L more in 7 years = ₹4,500/month @ 10% CAGR → current SIP ₹5K → ON TRACK
```

```bash
# Check Aryan's education goal progress
dokfin goal progress goal-aryan-edu --format json

# Expected: target ₹12L, current ₹2.1L, age 8, years remaining: 11 (2034 - 2023)
# Gap: needs ₹9.9L more = ₹5,200/month @ 10% CAGR → current SIP ₹5K, need ₹200 more
# RECOMMEND: increase PPFAS SIP to ₹5,200/month
```

```bash
# Update SIPs if needed
dokfin portfolio holding update hold-ppfas-sip --sip-amount 5200 --note "Increased for Aryan's education goal"
```

---

## Story 13: Diwali Budget Planning (October 2025)

**Context:** July 15, 2025. Kokila starts planning Diwali budget (Oct 20, 2025). Last year they spent ₹85,000. This year Raman Dada wants to give ₹5,000 to each grandchild (4 grandkids + 2 nieces). Kokila expects 15% inflation.

```bash
# Create Diwali 2025 budget
dokfin budget create --name "Diwali 2025" --period festival --type diwali \
  --total 100000 --start-date 2025-10-01 --end-date 2025-10-25 --entity entity-kokila

# Add categories
dokfin budget category add budget-diwali-2025 --name "Sweets + Dry fruits" --limit 12000
dokfin budget category add budget-diwali-2025 --name "New Clothes" --limit 25000
dokfin budget category add budget-diwali-2025 --name "Decoration + Lights" --limit 8000
dokfin budget category add budget-diwali-2025 --name "Firecrackers" --limit 5000
dokfin budget category add budget-diwali-2025 --name "Gifts for relatives" --limit 15000
dokfin budget category add budget-diwali-2025 --name "Gifts for kids (cash)" --limit 30000
dokfin budget category add budget-diwali-2025 --name "Puja samagri" --limit 5000
```

```bash
# Who's contributing?
dokfin budget contribute budget-diwali-2025 --by entity-bhupendra --amount 60000
dokfin budget contribute budget-diwali-2025 --by entity-vipul --amount 25000
dokfin budget contribute budget-diwali-2025 --by entity-jay --amount 15000
```

---

## Story 14: Document Expiry Scare

**Context:** July 20, 2025. Bhupendra gets SMS from bank: "Your PAN card expires in 2028. Update Aadhaar-PAN linking before deadline." He panics slightly. Checks all family documents for upcoming expiries.

```bash
# Upcoming document renewals/expiries
dokfin docs reminder upcoming --days 365 --format table

# Expected: PAN renewals (bhupendra-2028, vipul-2026), policy renewals
```

```bash
# Check: which entities reference Bhupendra's PAN?
dokfin docs referenced-by doc-bhupendra-pan --format json

# Expected: banks (3 accounts), insurance policies (nominee), loan agreements, demat account
```

```bash
# Generate a family document checklist
dokfin docs checklist --entity all --format table

# Expected: list of all docs, expiry dates, linked entities, last review date
```

---

## Story 15: Annual Family Financial Summit

**Context:** August 1, 2025. Annual "family finance meeting" where Bhupendra, Vipul, Jay (on video call), and Rina discuss the year ahead. They need a comprehensive report.

```bash
# Full family net worth
dokfin report aggregate --books book-family,book-kirana,book-vipul-ca,book-priya-boutique,book-shah-huf,book-vipul-personal,book-jay --format json

# Expected: Consolidated assets, liabilities, net worth across all entities
```

```bash
# Asset allocation (what % in what?)
dokfin report allocation --books all --format json

# Expected: gold %, equity %, FD %, real estate %, crypto %, cash %
```

```bash
# Cash flow for last 12 months
dokfin report cashflow --from 2024-08-01 --to 2025-07-31 --format json

# Expected: monthly inflows (salaries, business profits, remittance, rent, pension, interest)
# vs outflows (EMIs, insurance, household, education, medical)
```

```bash
# Insurance adequacy check
dokfin insurance adequacy-check --format json

# Expected: each member's insurance gap
# Bhupendra: life cover ₹35L (sum assured across policies) vs income replacement needed = ₹60L → GAP ₹25L
# Vipul: term insurance missing → GAP ₹2Cr
# Rina: term ✓ ₹1Cr, health ✓
# Jay: term ✓ ₹2Cr
# Priya: NO insurance → GAP ₹50L term recommended
# Raman: adequate (pension covers expenses)
```

```bash
# Export annual report
dokfin report export family-annual-2025 --format pdf --output ~/Documents/Shah_Parivaar_Finance_Report_2025.pdf \
  --include networth,allocation,cashflow,tax-summary,insurance-gaps,goal-progress
```

---

## How to Use These Stories for TDD

Each story translates to integration tests:

```rust
#[test]
fn story1_monthly_household_close() {
    let mut cmd = Command::cargo_bin("dokfin").unwrap();
    
    // Query budget
    cmd.args(["budget", "track", "budget-household-may2025", "--format", "json"]);
    let output = cmd.output().unwrap();
    assert!(output.status.success());
    
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["total"]["budget"].as_f64().unwrap(), 50000.0);
    assert_eq!(report["total"]["actual"].as_f64().unwrap(), 47700.0);
    assert_eq!(report["total"]["variance"].as_f64().unwrap(), -2300.0);
}

#[test]
fn story2_fno_pnl() {
    let mut cmd = Command::cargo_bin("dokfin").unwrap();
    cmd.args(["portfolio", "fno", "list", "--entity", "vipul", "--format", "json"]);
    let output = cmd.output().unwrap();
    
    let positions: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let nifty_pe = positions.iter().find(|p| p["symbol"] == "NIFTY").unwrap();
    assert_eq!(nifty_pe["instrument"], "pe");
    
    let total_pnl: f64 = positions.iter()
        .map(|p| p["unrealized_pnl"].as_f64().unwrap())
        .sum();
    // PnL within expected range
}
```

Each story file can serve as both documentation and test specification.
