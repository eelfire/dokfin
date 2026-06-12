# Tax Computation Implementation Spec

## Goal
Full capital gains (FIFO), ITR estimation (old vs new regime), 80C/80D/24(b) deduction tracking, TDS listing, and wire TDS section into CLI ledger entries.

## Architecture
A `src/models/tax.rs` module contains the computation logic. `cli/tax.rs` is rewritten with real commands. No new tables — all data comes from existing tables (stock_transactions, holdings, loans, policies, ppf_accounts, entry_lines).

## CLI Surface
```
dokfin tax capital-gains --fy 2024-25 [--entity <ID>]
dokfin tax itr estimate --fy 2024-25 [--entity <ID>]
dokfin tax itr data --fy 2024-25 [--entity <ID>]
dokfin tax check80c --fy 2024-25 [--entity <ID>]
dokfin tax check80d --fy 2024-25 [--entity <ID>]
dokfin tax tds list --fy 2024-25 [--entity <ID>]
```

## Capital Gains (FIFO)
- Query sells for FY from stock_transactions table
- Match against buys using FIFO (earliest buys sold first)
- STCG < 1 year, LTCG >= 1 year
- STCG rate: 15% (equity) | slab rate (non-equity)
- LTCG rate: 10% above ₹1,25,000 exemption (equity) | 20% (non-equity)

## ITR Estimation
- Gross income from: salary ledger entries, business profits, capital gains, interest (FD), rental income, pension
- Deductions: 80C (PPF+LIC+ELSS+NPS+home_loan_principal+tuition), 80D (health insurance), 80CCD(1B) (NPS extra), 80TTA (savings interest), 24(b) (home loan interest)
- Old Regime: slab rates FY2024-25 (0-2.5L:0%, 2.5-5L:5%, 5-10L:20%, >10L:30%) + 4% cess
- New Regime: slab rates (0-3L:0%, 3-7L:5%, 7-10L:10%, 10-12L:15%, 12-15L:20%, >15L:30%) + 4% cess
- Compare and return recommended regime

## Out of Scope
- HRA deduction (no rent receipt tracking)
- Tax-loss harvesting
- GST return generation
- Indexation for debt funds
