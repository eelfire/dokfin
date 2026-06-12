# Demo Database — Shah Parivaar (શાહ પરિવાર)

> Gujarati joint family. 3 generations. 3 businesses. 8 members. ~1.2Cr assets under management.
> LLM can query/manipulate this DB via `dokfin` CLI commands to simulate real family finance.

## Family Tree

```
Raman (85) ── LIC pensioner, PPF old timer, postal FD
  │
  ├── Bhupendra (62) ── Kirana store, conservative investor ────┐
  │   │                                                          │
  │   ├── Vipul (38) ── CA + F&O trader ── Rina (35, teacher)   │
  │   │   ├── Meera (12) ── education corpus in her name         │
  │   │   └── Aryan (8)  ── education corpus in his name         │
  │   │                                                          │
  │   ├── Jay (32) ── Software engineer, Bangalore, ESOPs        │
  │   │                                                          │
  │   └── Priya (28) ── Boutique owner, married to Rohan Patel   │
  │                                                              │
  └── [Bhupendra is Karta of Shah HUF ── separate PAN, demat]    │
```

## Entity Map

| Entity | Type | PAN | Books |
|--------|------|-----|-------|
| Shah Family | Household | BBAPS1234E (Bhupendra) | `family` book |
| Shah General Stores | Proprietorship | BBAPS1234E | `kirana` book |
| Vipul Shah & Associates | CA Firm | BMQPS5678F | `vipul-ca` book |
| Priya's Boutique | Proprietorship | CWLPP9012G | `priya-boutique` book |
| Shah HUF | HUF | AADHS3456H | `shah-huf` book |
| Jay Shah | Individual | BKFPS7890J | (within `family`) |
| Rina Shah | Individual | CLRPS2468K | (within `family`) |
| Raman Shah | Individual | AGRPS1357L | (within `family`) |

## Character Profiles

---

### 1. Bhupendra Shah — "Kaka" — Family Head (Age 62)

**Role:** Kirana store owner + Karta of HUF + family treasury manager

**Personality:** Conservative, meticulous, distrusts technology but has accepted digital because of GST. Keeps a paper diary (`chopdi`) where he manually records all family transactions. His digital entries in dokfin mirror the chopdi.

**Income:**
- Shah General Stores: ~₹12L/year profit
- Interest from FDs: ~₹60,000/year
- Rental from village land: ~₹24,000/year

**Assets:**
- Shah General Stores (inventory + goodwill ~₹25L)
- 3 FDs in Bank of Baroda: ₹5L, ₹2L, ₹1.5L (senior citizen rates)
- Village agricultural land: bought 1995 for ₹80,000, now worth ~₹30L
- Family home in Vadodara (joint ownership with brother Raman): worth ~₹80L
- Current account + OD facility: Baroda Bank
- 200g physical gold coins (22K) in bank locker

**Liabilities:**
- Business cash credit loan from Bank of Baroda: ₹10L @ 10.5% (partially drawn)
- Regular udhaar (credit) given to regular customers: ~₹40,000 outstanding typically

**Insurance:**
- LIC Jeevan Anand policy #9101234567: ₹10L sum assured, ₹12,500 quarterly premium, started 2005, matures 2030
- LIC Jeevan Lakshya policy #9107654321: ₹25L sum assured, ₹8,200 half-yearly, started 2018 (for Kokila's security)
- Health insurance: Family floater ₹10L from Star Health

**Bank Accounts:**
- Bank of Baroda Current A/C: 12345678901 (business)
- Bank of Baroda Savings A/C: 12345678902 (personal)
- Joint S/B with Kokila: 12345678903

**Key Behaviors (for simulation):**
- Every expense >₹1,000 he asks "kya kam aavshe?" (what purpose?)
- Prefers gold and land over stocks
- Pays LIC premiums like clockwork — never missed in 30 years
- Keeps ₹50,000 cash at home in an iron tijaori (safe), replenishes monthly
- Negotiates everything — vegetables to property deals

---

### 2. Kokila Shah — "Kaki" — Matriarch (Age 58)

**Role:** Household manager + gold custodian + LIC premium payer

**Personality:** Warm but strict. Runs the house on a tight budget. Knows the price of every vegetable in 3 different markets. Keeps a separate cash diary for household expenses (kirana, dairy, maid salary, etc.).

**Income:**
- Receives ₹50,000/month from Bhupendra for household expenses
- Interest on her own FDs: ₹15,000/year

**Assets:**
- 400g gold jewelry (22K) — her streedhan from wedding + gifts over years
- 2 FDs in her name: ₹3L, ₹1L (at post office, senior citizen scheme)
- Sukanya Samriddhi for granddaughter Meera: ₹20,000 remaining
- Recurring deposit in Baroda Bank: ₹5,000/month since 3 years

**Gold Inventory (managed by her):**
| Item | Grams | Purity | Approx Value | Streedhan? | Location |
|------|-------|--------|-------------|------------|----------|
| Mangalsutra (main) | 45g | 22K | ₹3,15,000 | Yes | Home tijaori |
| Bangles set (6 pairs) | 120g | 22K | ₹8,40,000 | Yes | Bank locker |
| Necklace (festival) | 80g | 22K | ₹5,60,000 | Yes | Bank locker |
| Earrings + nose ring | 35g | 22K | ₹2,45,000 | Yes | Home tijaori |
| Chain (daily wear) | 30g | 22K | ₹2,10,000 | Yes | Wearing |
| Gold coins (family) | 200g | 24K | ₹14,60,000 | No (HUF) | Bank locker |
| Rina's wedding set | 150g | 22K | ₹10,50,000 | No (Rina's) | Bank locker |
| Priya's remaining jewelry | 60g | 22K | ₹4,20,000 | No (Priya's) | Bank locker |
| **Total** | **720g** | | **~₹51L** | | |

**Insurance Policies She Pays:**
- Bhupendra's Jeevan Anand (quarterly ₹12,500)
- Bhupendra's Jeevan Lakshya (half-yearly ₹8,200)  
- Own LIC policy #9105551234: ₹5L, ₹5,200/yearly, started 2010, matures 2035
- Vipul's childhood LIC (she still pays): ₹4,600/yearly, Jeevan Kishore, matures 2028

**Monthly Budget:**
| Category | Budget | Actual (avg) |
|----------|--------|---------------|
| Kirana (groceries) | ₹18,000 | ₹19,500 |
| Dairy (milk, curd, ghee) | ₹4,000 | ₹3,800 |
| Vegetables + fruits | ₹3,000 | ₹3,200 |
| Maid salary (2 maids) | ₹6,000 | ₹6,000 |
| Electricity | ₹3,500 | ₹4,200 (summer AC) |
| Gas cylinder (2/month) | ₹2,200 | ₹2,200 |
| Internet + cable | ₹1,500 | ₹1,500 |
| Medicines (Raman Dada) | ₹2,000 | ₹1,800 |
| Miscellaneous | ₹5,000 | ₹5,500 |
| **Total** | **₹45,200** | **₹47,700** |

**Key Behaviors:**
- Bargains hard on vegetables, won't pay more than ₹40/kg for tomatoes
- Keeps all physical receipts in a polythene bag sorted by month
- Knows exactly where every piece of gold is
- Worries about Priya's incomplete streedhan
- Tracks which relative gave what gift at which function

---

### 3. Vipul Shah — "Mota Bhai" — CA + Trader (Age 38)

**Role:** Chartered Accountant + heavy F&O trader + family's financial advisor

**Personality:** Ambitious, analytical, risk-taker. Lives in Excel. Argues with Bhupendra about investing in equity ("Pappa, FD ma paisa nakhi ne su faydo? Inflation khaai jaay!"). Manages his own CA firm and trades F&O aggressively.

**Income:**
- CA firm (Vipul Shah & Associates): ₹18-22L/year (varies by client work)
- F&O trading: ₹-80,000 to +₹6L/year (highly variable; FY 2023-24: +₹2.8L; FY 2024-25 YTD: -₹45,000)
- Audit season (Oct-Dec) extra income: ₹3-5L

**Portfolio:**
| Holding | Type | Quantity | Avg Price | Current | P&L |
|---------|------|----------|-----------|---------|-----|
| Reliance Industries | Stock | 150 | ₹2,450 | ₹2,890 | +₹66,000 |
| HDFC Bank | Stock | 200 | ₹1,520 | ₹1,680 | +₹32,000 |
| TCS | Stock | 50 | ₹3,400 | ₹3,890 | +₹24,500 |
| Nifty 50 ETF | MF | 800 units | ₹190 | ₹235 | +₹36,000 |
| SBI Small Cap Fund | MF | 3,000 units | ₹28 | ₹42 | +₹42,000 |
| ICICI Prudential Bluechip | MF | 2,000 units | ₹52 | ₹68 | +₹32,000 |
| HDFC Midcap Opportunities | MF | 1,500 units | ₹90 | ₹116 | +₹39,000 |
| PPF (Vipul) | PPF | — | — | ₹8,40,000 | — |
| Gold ETF (SGB) | Gold | 50g | ₹4,800/g | ₹7,200/g | +₹1,20,000 |

**F&O Positions (Active):**
| Symbol | Type | Strike | Expiry | Qty | Entry | Current | P&L |
|--------|------|--------|--------|-----|-------|---------|-----|
| NIFTY 27JUN | PE | 22600 | 27 Jun 2025 | 100 | ₹248 | ₹195 | -₹2,650 |
| BANKNIFTY 12JUN | CE | 49200 | 12 Jun 2025 | 30 | ₹510 | ₹620 | +₹3,300 |
| RELIANCE 27JUN | FUT | — | 27 Jun 2025 | 250 | ₹2,885 | ₹2,890 | +₹1,250 |

**Liabilities:**
- Home loan (joint with Rina): ₹40L principal, 8.5%, 20 years started Jan 2022. EMI ₹34,700
  - Remaining: ₹35.2L. Property worth ₹65L now.
- Car loan: ₹8L, 9.2%, 5 years started Mar 2023. EMI ₹16,700. Remaining: ₹5.1L.

**Bank Accounts:**
- HDFC Savings (salary/income): 50100234567
- Kotak Securities trading account
- ICICI PPF account
- Joint HDFC savings with Rina: 50100234568

**Key Behaviors:**
- Checks NSE/BSE app 15 times a day during market hours
- Defensive about F&O losses ("adjustment hase, fikar na kar")
- Meticulously files ITRs for the whole family
- Always pushing family to invest more in equity
- Tracks every brokerage and transaction cost to the rupee

---

### 4. Rina Shah — "Bhabhi" — Teacher (Age 35)

**Role:** School teacher + kids' education planner + systematic investor

**Personality:** Disciplined, methodical, goal-oriented. The steady force in the family's finances. Set up SIPs for both kids the month they were born. Keeps Vipul's F&O risk in check.

**Income:**
- School salary: ₹8.4L/year (₹70,000/month)
- Tuition classes (evening): ₹12,000/month (cash, she handles herself)

**Investments:**
| Fund | Type | Monthly SIP | Current Value | Started | Goal |
|------|------|-------------|---------------|---------|------|
| SBI Bluechip | Large cap | ₹5,000 | ₹1,85,000 | Jan 2020 | Meera's college 2030 |
| PPFAS Flexicap | Flexi cap | ₹5,000 | ₹2,10,000 | Jan 2020 | Aryan's college 2034 |
| Mirae Asset Emerging | Mid cap | ₹3,000 | ₹87,000 | Jan 2021 | General wealth |
| NPS Tier 1 | Retirement | ₹5,000 | ₹3,40,000 | 2018 | Retirement |

- PPF in her name: ₹5,20,000 (₹1.5L added every year)
- Sukanya Samriddhi for Meera: opened 2014, ₹50,000/annum, current value ₹7,80,000

**Insurance:**
- Term insurance (her own): ₹1Cr, ₹12,500/yearly
- Health insurance: covered under family floater

**Bank:**
- HDFC Savings individual: 50100555123
- Joint with Vipul: 50100234568

**Key Behaviors:**
- Never misses SIP date (5th of every month)
- Maintains an education expense tracker spreadsheet
- The family's "are we on track?" voice for financial goals
- Handles all bill payments (electricity, gas, internet, mobile)

---

### 5. Jay Shah — "Nano Bhai" — Software Engineer (Age 32)

**Role:** Backend engineer at a Series-C startup in Bangalore. ESOP holder.

**Personality:** Tech-savvy, frugal, independent. Left Vadodara 8 years ago. Still emotionally and financially attached to family. Built his own expense tracker app (side project). The bridge between family's traditional approach and modern digital finance.

**Income:**
- Base salary: ₹30L/year (₹2,50,000/month)
- ESOPs vesting: 500 shares/quarter, current FMV ₹2,400/share (paper value ~₹48L, 60% vested)
- No bonus — startup, equity-heavy

**Monthly Expenses (Bangalore):**
| Item | Amount |
|------|--------|
| Rent (1BHK, Koramangala) | ₹28,000 |
| Groceries + food | ₹15,000 |
| Maid + utilities | ₹6,000 |
| Transport (Ola/bike) | ₹4,000 |
| Subscriptions + internet | ₹2,500 |
| Sends to family | ₹50,000 |
| **Total** | **₹1,05,500** |

**Investments:**
| Type | Details | Value |
|------|---------|-------|
| Direct equity | 3-4 stocks (Infosys, Zomato, Nykaa) | ₹4,80,000 |
| US stocks (via INDmoney) | Apple, Microsoft, Tesla | $4,200 ≈ ₹3,50,000 |
| Mutual funds SIP | ₹40,000/month (UTI Nifty 50) | ₹2,90,000 |
| Crypto (via CoinDCX) | BTC 0.015, ETH 0.2 | ₹1,50,000 |
| EPF (employer) | Monthly contribution | ₹8,50,000 |
| FD (emergency fund) | ₹5L @ 7.1% | ₹5,15,000 |
| ESOPs (vested, unexercised) | 3,000 shares | Paper: ₹62,40,000 |

**Insurance:**
- Term insurance: ₹2Cr, ₹18,000/yearly
- Health: company group policy ₹10L + own ₹25L top-up

**Key Behaviors:**
- Splits everything digitally — uses Splitwise with roommates
- Automates all investments via standing instructions/SIP
- Researches stocks obsessively before buying (reads 10-K filings!)
- Feels guilty about not tracking ESOP taxation properly
- Tries to convince Bhupendra to use UPI ("Pappa, cash no jamano gyo")

---

### 6. Priya Shah (now Priya Patel) — "Ben" — Boutique Owner (Age 28)

**Role:** Runs Priya's Boutique. Married to Rohan Patel (mechanical engineer, not managed in this DB but referenced for joint expenses).

**Personality:** Creative, independent, determined. Started her boutique from home 4 years ago, now has a small shop. Husband is supportive but uninvolved in finances. Priya handles everything money-related herself.

**Income:**
- Boutique: ₹4-6L/year (growing 30% YoY). FY 2024-25 projected ₹6.5L.
- Occasional wedding consultation: ₹25,000-50,000 per project

**Boutique Business:**
- Small shop in Ahmedabad (rented: ₹12,000/month)
- GST registered (turnover crossed ₹20L threshold)
- Raw material inventory: ₹2,50,000 (fabric, lace, buttons, etc.)
- 1 employee (tailor): ₹15,000/month salary
- Instagram marketing: ₹5,000/month

**Assets:**
| Item | Details | Value |
|------|---------|-------|
| Streethan gold (at parents' home) | 60g 22K jewelry | ₹4,20,000 |
| Streethan gold (with her) | 100g 22K jewelry | ₹7,00,000 |
| FD in her name | ₹2,50,000 (emergency) | ₹2,65,000 |
| PPF | Started late, ₹75,000 so far | ₹82,000 |
| Boutique inventory + goodwill | — | ₹4,00,000 |

**Bank:**
- SBI Savings: 30012345678 (business + personal mixed — needs separation!)

**Key Behaviors:**
- Mixes personal and business expenses (pain point!)
- Very proud of building something from scratch
- Anxious about her streethan gold yet being at parents' place ("Mummy, mara sona ni responsibility tamari!")
- Learning about GST compliance, finds it overwhelming
- Wants to expand boutique but scared of taking a loan

---

### 7. Raman Shah — "Dada" — Grandfather (Age 85)

**Role:** Retired LIC employee (40 years of service). Pensioner. Repository of family history.

**Personality:** Traditional, content, deeply spiritual. Has seen Partition, has seen crypto. All his savings are in "safe" government instruments. Believes in "bhegat nu dhan" (savings from devotion/frugality).

**Income:**
- LIC pension: ₹12,500/month
- Family pension (after his wife's passing): ₹7,500/month
- Interest from post office MIS: ₹2,000/month
- **Total monthly:** ₹22,000

**Assets:**
| Type | Details | Value |
|------|---------|-------|
| PPF (very old account, extended 3 times) | Opened 1985, extended | ₹18,50,000 |
| Post Office MIS | ₹4L invested | ₹4,10,000 |
| Post Office TD (5 year) | ₹2L, renewing every 5 years | ₹2,15,000 |
| Senior Citizen Savings Scheme | ₹5L | ₹5,40,000 |
| Physical gold coins | 50g 24K (gifted to grandchildren on weddings) | ₹3,60,000 |
| Cash at home | ~₹40,000 in cupboard | ₹40,000 |

**Insurance:**
- LIC Jeevan Dhara (annuity): He is the annuitant (₹12,500/month)
- Mediclaim: ₹2L (premium paid by Vipul)

**Key Behaviors:**
- Has not used ATM card in 5 years — sends grandson to withdraw cash
- Knows PPF rules better than bank managers
- Every Diwali gives ₹2,100 cash to each grandchild
- Worried about the ₹18.5L PPF — "withdraw karu ke extend karu?"
- Hates the idea of stocks — "satta-bajar chhe, dur raho" (it's gambling, stay away)

---

### 8. Kids — Meera (12) & Aryan (8)

**Meera's Education Corpus:**
- Sukanya Samriddhi (by Kokila): ₹7,80,000
- SBI Bluechip SIP (by Rina): ₹1,85,000 (target ₹15L by 2030)
- LIC Komal Jeevan (gifted by Raman): ₹2L sum assured, matures 2030

**Aryan's Education Corpus:**
- PPFAS Flexicap SIP (by Rina): ₹2,10,000 (target ₹12L by 2034)
- LIC New Children's Money Back: ₹5L sum assured, bought by Vipul

---

## Businesses Summary

### Shah General Stores (Kirana)
- Owner: Bhupendra Shah
- Location: Vadodara, Fatehpura area
- Monthly turnover: ₹3.5-4L
- Net profit: ~₹1L/month
- 2 employees
- GST: Composition scheme (5% on turnover)
- Key suppliers: Metro Cash & Carry, local wholesalers
- Assets: Stock inventory ₹3L, shop furniture ₹75,000, weighing scale, billing machine
- Credit customers: ~25 regular families, ₹40,000-60,000 outstanding at any time
- Cash credit limit from bank: ₹10L (drawn ₹6.5L currently)

### Vipul Shah & Associates (CA Firm)
- Owner: Vipul Shah
- Location: Vadodara, Alkapuri (rented office: ₹22,000/month)
- Clients: ~40 SME clients + 15 individual ITR clients
- Annual revenue: ₹22-28L
- 1 article clerk, 1 office assistant
- GST registered
- Major expenses: rent, salaries (₹35,000/month), software licenses (Tally, ITR software)

### Priya's Boutique
- Owner: Priya Patel (Shah)
- Location: Ahmedabad, Satellite area (rented shop)
- Monthly revenue: ₹45,000-70,000
- Growing: Instagram has 12K followers
- Employee: 1 tailor
- GST registered (crossed ₹20L threshold in 2024)

---

## Key Financial Relationships (for simulation)

| Relationship | Nature |
|-------------|--------|
| Bhupendra → Vipul | Allowance during CA articles days (repaid via Vipul managing family taxes) |
| Bhupendra → Jay | Paid for entire BTech (₹8L). Jay sends ₹50K/month as "gratitude" — not accounted as loan |
| Bhupendra → Priya | Gave ₹3L seed capital for boutique (treated as gift, not loan) |
| Kokila → Priya | Custodian of 60g Priya's streethan gold at parental home |
| Vipul ↔ Rina | Joint home loan (₹34,700 EMI, split equally from joint account) |
| Vipul → Raman | Pays Raman's health insurance premium (₹8,200/year) |
| Jay → Family | Sends ₹50,000/month to Bhupendra's account (family contribution) |
| Shah HUF | Bhupendra (Karta), Vipul, Jay as coparceners. Own demat, own FD, own gold |
| Priya → Parents | Sends ₹5,000/month for "gold savings" — Kokila accumulates for her remaining streethan |
| Raman → Grandkids | Diwali cash gifts, LIC policies in names of Meera and Aryan |

---

## Simulated Current Date: June 1, 2025

All balances and positions are as of June 1, 2025. Simulate forward from here.

## How LLM Should Use This

```
# Example simulation prompts:
dokfin family member list --format json
dokfin portfolio holding list --owner vipul --format json
dokfin report networth --book family --date 2025-06-01
dokfin ledger entry create family --date 2025-06-05 \
  --narration "Jay monthly remittance" \
  --debit "Bank:HDFC:50100234567:50000" --credit "Income:Family:Remittance:50000"
dokfin insurance premium due --months 3
dokfin portfolio fno pnl --owner vipul
dokfin tax 80c check --member vipul --fy 2024-25
dokfin budget track monthly-household --date 2025-06
dokfin docs reminder upcoming --days 14
dokfin loan whatif home-loan-1 --prepayment 200000
```
