# Web UX Redesign Design

## Goal

Replace the generic "table + raw text form" pattern that drives all 18 CRUD pages in `web/` with a guided, icon-led, tap-not-type interface that non-technical family members can use confidently on their own — on a phone or a laptop, without knowing what a `book_id` or an `entity_id` is.

## Problem

`DomainPage.svelte` renders every domain (chit funds, budgets, expense splits, holdings...) as a raw HTML table plus a form of bare text inputs. Concretely:
- `budget contribute` requires *typing* `budget-priya-wedding` into a plain text box — the user must already know the ID exists and spell it exactly.
- `chit create` / `expense create` require the user to *invent their own ID* (`chit-vadodara-1`).
- `expense`'s "members" field is a comma-separated text hack.
- The only guidance the app offers is a flat 30-item sidebar grouped by database domain, not by task.

This assumes spreadsheet fluency the target users don't have.

## Primary user & constraints (from brainstorming)

- **Multiple family members** enter their own data — not one admin typing on everyone's behalf. Every flow must be usable by someone with no context.
- **Phone and laptop equally** — responsive is a baseline requirement, not a nice-to-have.
- **Pilot scope**, validated as the highest-frequency flows: record an expense, split a shared expense, check budget/net-worth status, contribute to a shared pot (chit fund / budget). These get the full guided treatment first; everything else gets a lighter systematic upgrade (see Rollout Tiers).

## Design principles

1. **Tap, don't type, for anything that already exists.** IDs are invented by the system (auto-slugged, same pattern `SetupPage.svelte` already uses for entity/book IDs), never typed by the user. Any reference to an existing record (a person, an account, a budget) is a picker, never a text box.
2. **Size and position carry meaning.** One dominant number per screen (net worth, an amount being entered). Everything else recedes. This was the concrete gap in the first round of mockups — uniform boxes, uniform text, nothing to look at first.
3. **Color is a wayfinding system, not decoration.** Each domain (expense, split, contribute, budget, ledger...) gets one accent color, used consistently everywhere that domain appears — an icon, a list row, an activity entry. Recognize by color+shape before reading the label. Amounts use green (money in) / red (money out) universally, independent of domain color.
4. **Borrow muscle memory that already exists.** The family already uses GPay/PhonePe/Paytm daily. The colorful icon-grid home screen and amount-first entry sheet are those apps' patterns, not invented ones — genuinely "natural flow" instead of a new paradigm to learn.
5. **Tables are for comparison, not for browsing.** A table is the right tool exactly when someone needs to compare many numeric columns at once (Holdings/Portfolio, tax reports). Everywhere else, a table is a worse list.

## Visual language

**Style direction:** Minimal & Focused — near-monochrome base (whites, grays, near-black), thin 1px borders instead of shadows for most surfaces, color spent only where it carries meaning. One deliberate exception: the net-worth "hero" card uses a solid dark fill (near-black) to make it unmistakably the one thing to look at first — everything else stays quiet by comparison.

**Design tokens** (`web/src/design-tokens.css`, new file):

| Token | Value | Use |
|---|---|---|
| `--neutral-900` | `#18181B` | primary text, hero card fill |
| `--neutral-500` | `#71717A` | secondary text |
| `--neutral-300` | `#A1A1AA` | tertiary text, muted labels |
| `--neutral-200` | `#E4E4E7` | borders |
| `--neutral-50` | `#FAFAFA` | page background, sidebar |
| `--positive` | `#16A34A` | money in, success |
| `--negative` | `#DC2626` | money out, error |
| `--radius-sm/md/lg` | `6px / 9px / 14px` | inputs / cards / hero & sheets |
| `--space-*` | 4px base scale (4/8/12/16/24/32) | all padding/gap |

**Category accent colors** (icon background tint + matching icon stroke), assigned once and reused everywhere that domain's icon appears:

| Domain | Accent |
|---|---|
| Expense / spending | Blue (`#2563EB` on `#DBEAFE`) |
| Split / people | Purple (`#7C3AED` on `#F3E8FF`) |
| Contribute (chit/budget pot) | Amber (`#D97706` on `#FEF3C7`) |
| Budget | Teal (`#0D9488` on `#CCFBF1`) |
| Ledger/Journal | Slate (`#475569` on `#F1F5F9`) |
| Investments/Holdings | Indigo (`#4F46E5` on `#E0E7FF`) |
| Loans | Rose (`#E11D48` on `#FFE4E6`) |
| Insurance | Cyan (`#0891B2` on `#CFFAFE`) |

Status badges (won/defaulted/settled/pending) reuse `--positive`/`--negative`/neutral tints, not new colors.

**Typography:** system font stack (unchanged), type scale 0.62rem → 0.68rem → 0.75rem → 0.95rem → 1.5–2.3rem (hero numbers only), `font-variant-numeric: tabular-nums` on every amount so columns of numbers align.

## App shell

**Mobile (primary constraint):**
- Home leads with the dark hero net-worth card, then a 4-icon quick-action grid (Add Expense / Split a Bill / Contribute / View Budget), then a Recent Activity feed using the universal list-row pattern.
- Bottom tab bar: Home / Budget / More. "More" is the full grouped domain list (same grouping as today's sidebar), for the long tail of infrequent pages.
- Quick actions open as a bottom sheet (native-feeling slide-up), not a full page navigation — matches how every payment app already behaves.

**Desktop:**
- Persistent left sidebar (screen width isn't scarce here): compact quick-action buttons at top, then the grouped domain nav below, unchanged grouping.
- Main content can go 2-column (e.g., activity feed + a second panel) since there's width to use.
- Bottom sheets become centered modals; everything else about the component behavior is identical to mobile.

## Core components (new, shared)

- **`HeroStat.svelte`** — the dark net-worth card. Label, big number, two-up sub-stats (assets/liabilities) with positive/negative coloring.
- **`QuickActionGrid.svelte`** — icon-grid of tappable actions; each item is an icon (colored per its domain accent) + label. Opens a bottom sheet / modal.
- **`ListRow.svelte`** — replaces `DomainPage`'s `<table>`. Icon (domain-colored) + title + muted subtext + right-aligned value or status badge. One row = one record, for every domain except Holdings/Portfolio and tax reports (which keep a real, cleanly-styled `<table>`).
- **`BottomSheet.svelte`** — slide-up on mobile, centered modal on desktop (same component, CSS media query switches presentation). Houses the guided add-flows.
- **`AmountInput.svelte`** — large, dominant numeric entry, currency-prefixed, matching the payment-app "type the number, everything else is secondary" pattern.
- **`ChipPicker.svelte`** — generic tap-to-select chip row, used for category, "paid by"/person, and any other existing-record reference. Replaces free-text ID fields and the current `EntitySelect`/`BookSelect` dropdowns with something more visual (icon+label chips instead of a `<select>`), while calling the same underlying data (`references.js`'s entity/book loaders already fetch this).

`DomainPage.svelte` is not deleted — it remains the pattern for Tier 3 (see Rollout Tiers), but its table output is swapped for `ListRow` and its raw entity/book `<select>` fields for `ChipPicker`.

## The four pilot flows

**1. Add Expense** (quick action → `BottomSheet` → `AmountInput`)
- Amount (dominant), Category (`ChipPicker` over the book's expense-type accounts, fetched live via `ledger account list --book <id>`, not hardcoded — a family sees exactly the categories it has), Paid by (`ChipPicker` over the book's asset accounts, labeled by owner), When (date pill, defaults to today), Note (optional).
- On submit: builds `ledger entry create --book <id> --date <date> --narration <note or auto> --lines "<expense_acct>:d:<amt>,<paid_by_acct>:c:<amt>"` — the existing `EntryCreateArgs.lines` format (`account_id:d|c:amount`), verified against `src/cli/ledger.rs`. **No backend changes required.**
- Setup gets extended to create a small default set of expense sub-accounts (Grocery, Utilities, Medical, Other) as children of the existing generic "Expenses" account, using the schema's existing `parent_id` column — so a freshly-onboarded family has categories to pick from, not just one generic bucket. Families can still add more via the existing Ledger Accounts page; new accounts of type `expense` automatically show up as chips.

**2. Split a Bill** (quick action → `BottomSheet`)
- Amount, description, Paid by (`ChipPicker` over family members), Split among (`ChipPicker`, multi-select, over family members) with equal/custom split toggle.
- Maps to the existing `expense create` (id auto-generated via the same slug pattern `SetupPage.svelte` already uses, not typed by the user) + one `expense contribute`-equivalent line per selected member. **No backend changes required.**

**3. Contribute** (quick action → `BottomSheet`)
- Which pot (`ChipPicker` over the family's budgets, via `budget list`), Amount, When.
- Maps to existing `budget contribute --budget-id <id> --contributor <name> --amount <amt>`. **No backend changes required.**
- Scoped to budget pots only. Chit funds were in the original brainstorm but don't map to anything today: `chit` only has `create`/`add-member`/`auction` — there's no "record this month's installment" command, and the schema doesn't track per-month payment history (`chit_members.status` is just active/won/defaulted). Adding that is a real feature, not a UI change, so it's out of scope here — chit funds stay on the Tier 2 systematic-upgrade path (`ListRow` instead of a table, same as today's create/add-member/auction forms) rather than getting a guided Contribute flow.

**4. Check Budget / Home status**
- Not a form — the Home dashboard itself (hero stat + activity feed) plus a dedicated Budget page using `ListRow` for budget-vs-actual per category, replacing today's raw table.

## Rollout tiers

Redesigning all ~35 pages bespoke is out of scope for one project. Three tiers:

- **Tier 1 — full guided treatment** (this spec): Home, Add Expense, Split a Bill, Contribute, Budget status. New components listed above get built here.
- **Tier 2 — systematic upgrade**: the remaining `DomainPage`-driven CRUD pages (entity, family, goal, holding, sip, ledger-book, ledger-account, loan, insurance, realestate, invoice, retirement, snapshot, backup). No bespoke bottom-sheet flow per domain — instead, `DomainPage.svelte` itself gets updated to use `ListRow` instead of `<table>` and `ChipPicker` instead of raw `<select>`/text for any entity/book-typed field. One change, ~14 pages inherit it.
- **Tier 3 — light touch**: calculators (tax, retirement, loan) and import/admin pages. Apply the new design tokens (spacing, color, typography) only — these are occasional, more expert-oriented tools where the existing form-in/output-out shape is already appropriate.

## Accessibility

- Icons are always paired with a text label — color/shape is never the only signal.
- Chip and quick-action tap targets stay ≥44px (iOS/Android minimum), matching the 46px used in the validated mockups.
- Text-on-background pairs are explicit, not inherited — the mockup review caught two instances of hardcoded dark text landing on a background that flipped in dark mode; the real implementation uses the token table above everywhere, no ad hoc colors.

## Out of scope

- A native mobile app — this is still the responsive web app served by `dokfin serve`.
- Backend/CLI changes — every pilot flow above is verified buildable against existing commands.
- Search/command-bar navigation (considered, not chosen).
- Redesigning Tier 3 pages beyond token/spacing updates.
