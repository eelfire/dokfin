# Retirement Planning Implementation Spec

## Goal
Add retirement corpus calculator, withdrawal simulator, readiness scoring, retirement plans CRUD, and EPFO passbook import.

## Architecture
- `retirement_plans` table stores plan parameters
- `dokfin retirement` CLI: `corpus`, `withdraw`, `score`, `plan` subcommands
- EPFO CSV parser follows zerodha.rs pattern, wired through `dokfin sync epfo`

## Data Model
```sql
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
```

## CLI Surface
```
dokfin retirement corpus  --monthly-expense <N> --current-age <N> --retire-age <N> [--inflation <N>] [--life-expectancy <N>] [--expected-return <N>] [--safety-margin-pct <N>]
dokfin retirement withdraw --corpus <N> --rate <N> [--years <N>]
dokfin retirement score    [--monthly-expense <N>] [--current-age <N>] [--retire-age <N>]
dokfin retirement plan create --id <ID> [--entity-id <ID>] --monthly-expense <N> --current-age <N> --retire-age <N>
dokfin retirement plan list   [--entity-id <ID>]
dokfin retirement plan get <ID>
dokfin retirement plan delete <ID>
dokfin sync epfo <file.csv>
```

## Corpus Formula
`corpus = monthly_expense * inflation_factor * 12 * retirement_years * (1 + safety_margin_pct/100)`

## Out of Scope
- EPFO PDF import (CSV only)
- NPS lifecycle model (Tier 1/2 distinction)
- Auto-linking retirement corpus to goals table
