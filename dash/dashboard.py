import sqlite3
import os
import json
from datetime import datetime, date
from flask import Flask, render_template, request, jsonify

app = Flask(__name__)

DB_PATH = os.path.expanduser("~/.dokfin/dokfin.db")
GOLD_RATE = 7300.0

def dict_factory(cursor, row):
    columns = [col[0] for col in cursor.description]
    return {col: row[idx] for idx, col in enumerate(columns)}

def get_db():
    conn = sqlite3.connect(DB_PATH)
    conn.row_factory = dict_factory
    return conn

def _scalar(db, query, params=()):
    row = db.execute(query, params).fetchone()
    if row:
        return next(iter(row.values()))
    return None

def fmt_inr(amount):
    if amount is None:
        return "₹0"
    abs_amt = abs(amount)
    if abs_amt >= 10000000:
        return f"₹{amount/10000000:.2f} Cr"
    elif abs_amt >= 100000:
        return f"₹{amount/100000:.2f} L"
    else:
        return f"₹{amount:,.0f}"

@app.template_filter("inr")
def inr_filter(amount):
    return fmt_inr(amount)

@app.template_filter("pct")
def pct_filter(value):
    if value is None:
        return "0%"
    return f"{value:.1f}%"


# ============================================================
# PAGES
# ============================================================

@app.route("/")
def index():
    db = get_db()
    networth = _calc_networth(db)

    entities = _scalar(db, "SELECT COUNT(*) FROM entities WHERE status='active'")
    books = _scalar(db, "SELECT COUNT(*) FROM books")
    policies = _scalar(db, "SELECT COUNT(*) FROM policies WHERE status='active'")
    active_loans = _scalar(db, "SELECT COUNT(*) FROM loans WHERE status='active'")
    goals_active = _scalar(db, "SELECT COUNT(*) FROM goals WHERE status='active'")
    total_gold_grams = _scalar(db, "SELECT COALESCE(SUM(grams),0) FROM gold_holdings WHERE pledged=0")
    pending_invoices = _scalar(db, "SELECT COUNT(*) FROM invoices WHERE status='pending'")
    upcoming_premiums = _scalar(db, "SELECT COUNT(*) FROM premium_payments WHERE status='pending' AND due_date >= date('now')")
    active_fno = _scalar(db, "SELECT COUNT(*) FROM fno_positions WHERE status='active'")

    recent = db.execute("""
        SELECT e.date, e.narration, b.name as book,
               COALESCE(SUM(CASE WHEN el.side='debit' THEN el.amount ELSE -el.amount END),0) as amt
        FROM entries e
        LEFT JOIN books b ON b.id = e.book_id
        LEFT JOIN entry_lines el ON el.entry_id = e.id
        GROUP BY e.id
        ORDER BY e.date DESC LIMIT 10
    """).fetchall()

    monthly = db.execute("""
        SELECT substr(e.date,1,7) as month,
               SUM(CASE WHEN a.type='income' AND el.side='credit' THEN el.amount
                        WHEN a.type='income' AND el.side='debit' THEN -el.amount ELSE 0 END) as income,
               SUM(CASE WHEN a.type='expense' AND el.side='debit' THEN el.amount
                        WHEN a.type='expense' AND el.side='credit' THEN -el.amount ELSE 0 END) as expense
        FROM entries e
        JOIN entry_lines el ON el.entry_id = e.id
        JOIN accounts a ON a.id = el.account_id
        GROUP BY month ORDER BY month LIMIT 6
    """).fetchall()

    allocation = _asset_allocation(db)
    db.close()
    return render_template("index.html",
        networth=networth,
        entities=entities, books=books, policies=policies,
        active_loans=active_loans, goals_active=goals_active,
        total_gold_grams=total_gold_grams,
        pending_invoices=pending_invoices, upcoming_premiums=upcoming_premiums,
        active_fno=active_fno,
        recent=recent, monthly=monthly,
        allocation=allocation)


@app.route("/networth")
def networth_page():
    db = get_db()
    nw = _calc_networth(db)

    book_breakdown = db.execute("""
        SELECT b.id, b.name,
               SUM(CASE WHEN a.type='asset'
                   THEN COALESCE((SELECT SUM(CASE WHEN el2.side='debit' THEN el2.amount ELSE -el2.amount END)
                        FROM entry_lines el2 JOIN entries e2 ON e2.id=el2.entry_id
                        WHERE el2.account_id=a.id AND e2.book_id=b.id), 0)
                   ELSE 0 END) as assets,
               SUM(CASE WHEN a.type='liability'
                   THEN -COALESCE((SELECT SUM(CASE WHEN el2.side='debit' THEN el2.amount ELSE -el2.amount END)
                        FROM entry_lines el2 JOIN entries e2 ON e2.id=el2.entry_id
                        WHERE el2.account_id=a.id AND e2.book_id=b.id), 0)
                   ELSE 0 END) as liabilities
        FROM books b
        JOIN accounts a ON a.book_id = b.id
        WHERE a.type IN ('asset','liability')
        GROUP BY b.id, b.name
    """).fetchall()

    gold = db.execute("""
        SELECT g.description, g.grams, g.purity, g.form, g.owner_entity_id,
               e.name as owner_name, g.streedhan, g.location,
               g.making_charges, g.gst_on_making,
               CASE WHEN g.purity='24K' THEN g.grams * ? * 24.0 / 22.0
                    ELSE g.grams * ? END as value
        FROM gold_holdings g
        LEFT JOIN entities e ON e.id = g.owner_entity_id
        WHERE g.pledged = 0
        ORDER BY g.grams DESC
    """, (GOLD_RATE, GOLD_RATE)).fetchall()

    props = db.execute("""
        SELECT p.name, p.type, p.address, p.current_value, p.area_sqft,
               p.ownership_json
        FROM properties p ORDER BY p.current_value DESC
    """).fetchall()

    rentals = db.execute("""
        SELECT r.tenant_name, r.monthly_rent, p.name as property_name,
               re.name as received_by, r.start_date
        FROM rentals r
        JOIN properties p ON p.id = r.property_id
        LEFT JOIN entities re ON re.id = r.rent_received_by_entity_id
    """).fetchall()

    fds = db.execute("SELECT name, type, quantity, avg_price FROM holdings WHERE type IN ('fd','ppf')").fetchall()
    ppfs = db.execute("SELECT account_no, bank_post_office, current_balance, maturity_date, opened_date, extension_type FROM ppf_accounts").fetchall()

    liabilities = db.execute("""
        SELECT a.name, a.type, a.book_id, b.name as book_name,
               -COALESCE(SUM(CASE WHEN el.side='debit' THEN el.amount ELSE -el.amount END),0) as balance
        FROM accounts a
        JOIN books b ON b.id = a.book_id
        LEFT JOIN entry_lines el ON el.account_id = a.id
        LEFT JOIN entries e ON el.entry_id = e.id AND e.book_id = a.book_id
        WHERE a.type = 'liability'
        GROUP BY a.id
    """).fetchall()

    db.close()
    return render_template("networth.html",
        nw=nw, book_breakdown=book_breakdown,
        gold=gold, props=props, rentals=rentals, fds=fds, ppfs=ppfs, liabilities=liabilities)


@app.route("/aggregate")
def aggregate_page():
    db = get_db()
    nw = _calc_networth(db)

    book_wealth = db.execute("""
        SELECT b.id, b.name,
               SUM(CASE WHEN a.type='asset'
                   THEN COALESCE((SELECT SUM(CASE WHEN el2.side='debit' THEN el2.amount ELSE -el2.amount END)
                        FROM entry_lines el2 JOIN entries e2 ON e2.id=el2.entry_id
                        WHERE el2.account_id=a.id AND e2.book_id=b.id), 0)
                   ELSE 0 END) as assets,
               SUM(CASE WHEN a.type='liability'
                   THEN -COALESCE((SELECT SUM(CASE WHEN el2.side='debit' THEN el2.amount ELSE -el2.amount END)
                        FROM entry_lines el2 JOIN entries e2 ON e2.id=el2.entry_id
                        WHERE el2.account_id=a.id AND e2.book_id=b.id), 0)
                   ELSE 0 END) as liabilities
        FROM books b
        JOIN accounts a ON a.book_id = b.id
        WHERE a.type IN ('asset','liability')
        GROUP BY b.id, b.name
    """).fetchall()

    cross_book = db.execute("""
        SELECT cbr.from_book_id, cbr.to_book_id, cbr.amount, cbr.narration,
               cbr.created_at
        FROM cross_book_refs cbr
        ORDER BY cbr.created_at DESC LIMIT 20
    """).fetchall()

    db.close()
    return render_template("aggregate.html", nw=nw, book_wealth=book_wealth, cross_book=cross_book)


@app.route("/portfolio")
def portfolio_page():
    db = get_db()
    allocation = _asset_allocation(db)

    stocks = db.execute("""
        SELECT h.name, h.symbol, h.quantity, h.avg_price, h.type, h.broker,
               e.name as owner_name, h.goal_id,
               COALESCE(g.name, '') as goal_name
        FROM holdings h
        LEFT JOIN entities e ON e.id = COALESCE(h.owner_entity_id, h.entity_id)
        LEFT JOIN goals g ON g.id = h.goal_id
        WHERE h.type IN ('stock','mf','crypto','etf')
        ORDER BY h.type, h.quantity DESC
    """).fetchall()

    fds_ppf = db.execute("""
        SELECT name, type, quantity, avg_price, owner_entity_id,
               COALESCE((SELECT name FROM entities WHERE id=owner_entity_id), '') as owner_name
        FROM holdings WHERE type IN ('fd','ppf','bond','sgb')
    """).fetchall()

    gold = db.execute("""
        SELECT g.description, g.grams, g.purity, g.form, g.streedhan, g.making_charges,
               e.name as owner_name,
               CASE WHEN g.purity='24K' THEN g.grams * ? * 24.0/22.0 ELSE g.grams * ? END as value
        FROM gold_holdings g
        LEFT JOIN entities e ON e.id = g.owner_entity_id
        WHERE g.pledged = 0 ORDER BY g.grams DESC
    """, (GOLD_RATE, GOLD_RATE)).fetchall()

    props = db.execute("SELECT name, type, current_value, address FROM properties").fetchall()

    db.close()
    return render_template("portfolio.html",
        allocation=allocation, stocks=stocks,
        fds_ppf=fds_ppf, gold=gold, props=props)


@app.route("/goals")
def goals_page():
    db = get_db()
    goals = db.execute("""
        SELECT g.*, e.name as entity_name,
               ROUND(g.current_amount * 100.0 / g.target_amount, 1) as progress_pct,
               CAST(julianday(g.target_date) - julianday('now') AS INTEGER) as days_left,
               g.target_amount - g.current_amount as remaining
        FROM goals g
        LEFT JOIN entities e ON e.id = g.entity_id
        ORDER BY g.status, ROUND(g.current_amount * 100.0 / g.target_amount, 1) DESC
    """).fetchall()

    goal_assets = {}
    for g in goals:
        assets = db.execute("""
            SELECT h.name, h.type, h.quantity, h.avg_price, (h.quantity * h.avg_price) as value
            FROM holdings h WHERE h.goal_id = ?
        """, (g["id"],)).fetchall()
        if assets:
            goal_assets[g["id"]] = [dict(a) for a in assets]

    db.close()
    return render_template("goals.html", goals=goals, goal_assets=goal_assets)


@app.route("/loans")
def loans_page():
    db = get_db()
    loans = db.execute("""
        SELECT l.*, e.name as entity_name,
               ROUND((l.principal - l.remaining_principal) * 100.0 / l.principal, 1) as paid_pct,
               l.tenure_months - CAST((julianday('now') - julianday(l.start_date)) / 30.44 AS INTEGER) as months_left
        FROM loans l
        LEFT JOIN entities e ON e.id = l.entity_id
        ORDER BY l.status, l.remaining_principal DESC
    """).fetchall()

    loan_ids = [l["id"] for l in loans]
    repayments = {}
    if loan_ids:
        placeholders = ",".join(["?"] * len(loan_ids))
        rows = db.execute(f"""
            SELECT loan_id, date, amount, principal_component, interest_component, status
            FROM loan_repayments
            WHERE loan_id IN ({placeholders})
            ORDER BY date DESC LIMIT 50
        """, loan_ids).fetchall()
        for r in rows:
            lid = r["loan_id"]
            repayments.setdefault(lid, []).append(dict(r))

    pledges = {}
    all_pledges = db.execute("""
        SELECT ap.loan_id, ap.asset_type, ap.asset_id, ap.pledged_value
        FROM asset_pledges ap
    """).fetchall()
    for p in all_pledges:
        lid = p["loan_id"]
        pledges.setdefault(lid, []).append(dict(p))

    amort = {}
    for l in loans:
        if l["status"] != "active":
            continue
        schedule = []
        rp = l["remaining_principal"]
        rate = l["rate_pa"] / 100
        emi = l["emi"] or 0
        monthly_rate = rate / 12
        for m in range(min(12, l["tenure_months"])):
            if rp <= 0:
                break
            interest = rp * monthly_rate
            principal = min(emi - interest, rp)
            rp -= principal
            schedule.append({"month": m+1, "interest": int(interest), "principal": int(principal), "remaining": int(max(rp, 0))})
        amort[l["id"]] = schedule

    db.close()
    return render_template("loans.html",
        loans=loans, repayments=repayments, amort=amort, pledges=pledges)


@app.route("/cashflow")
def cashflow_page():
    db = get_db()

    monthly = db.execute("""
        SELECT substr(e.date,1,7) as month,
               SUM(CASE WHEN a.type='income' AND el.side='credit' THEN el.amount
                        WHEN a.type='income' AND el.side='debit' THEN -el.amount ELSE 0 END) as income,
               SUM(CASE WHEN a.type='expense' AND el.side='debit' THEN el.amount
                        WHEN a.type='expense' AND el.side='credit' THEN -el.amount ELSE 0 END) as expense
        FROM entries e
        JOIN entry_lines el ON el.entry_id = e.id
        JOIN accounts a ON a.id = el.account_id
        GROUP BY month ORDER BY month
    """).fetchall()

    income_sources = db.execute("""
        SELECT a.name, SUM(CASE WHEN el.side='credit' THEN el.amount ELSE -el.amount END) as total
        FROM accounts a
        JOIN entry_lines el ON el.account_id = a.id
        JOIN entries e ON e.id = el.entry_id
        WHERE a.type = 'income'
        GROUP BY a.id, a.name ORDER BY total DESC LIMIT 10
    """).fetchall()

    expense_cats = db.execute("""
        SELECT a.name, SUM(CASE WHEN el.side='debit' THEN el.amount ELSE -el.amount END) as total
        FROM accounts a
        JOIN entry_lines el ON el.account_id = a.id
        JOIN entries e ON e.id = el.entry_id
        WHERE a.type = 'expense'
        GROUP BY a.id, a.name ORDER BY total DESC LIMIT 10
    """).fetchall()

    tds = db.execute("""
        SELECT el.tds_section, SUM(el.amount) as total
        FROM entry_lines el
        WHERE el.tds_section IS NOT NULL AND el.tds_section != ''
        GROUP BY el.tds_section ORDER BY total DESC
    """).fetchall()

    db.close()
    return render_template("cashflow.html",
        monthly=monthly, income_sources=income_sources, expense_cats=expense_cats, tds=tds)


@app.route("/entities")
def entities_page():
    db = get_db()

    entities = db.execute("""
        SELECT e.id, e.name, e.type, e.status, e.dob
        FROM entities e
        ORDER BY e.type, e.dob
    """).fetchall()

    entity_wealth = []
    for ent in entities:
        eid = ent["id"]
        val = _entity_wealth(db, eid)
        val["name"] = ent["name"]
        val["type"] = ent["type"]
        val["dob"] = ent["dob"]
        entity_wealth.append(val)

    entity_wealth.sort(key=lambda x: x["total"], reverse=True)

    db.close()
    return render_template("entities.html", entity_wealth=entity_wealth)


def _entity_wealth(db, entity_id):
    eid = entity_id
    gold_val = _scalar(db, """
        SELECT COALESCE(SUM(CASE WHEN g.purity='24K' THEN g.grams * ? * 24.0/22.0 ELSE g.grams * ? END), 0)
        FROM gold_holdings g WHERE g.owner_entity_id = ? AND g.pledged = 0
    """, (GOLD_RATE, GOLD_RATE, eid))

    holdings_val = _scalar(db, """
        SELECT COALESCE(SUM(h.quantity * h.avg_price), 0) FROM holdings h
        WHERE h.owner_entity_id = ? AND h.type IN ('stock','mf','crypto','esop','etf')
    """, (eid,))

    esop_val = _scalar(db, """
        SELECT COALESCE(SUM(e.vested_shares * e.fmv), 0) FROM esop_grants e
        WHERE e.entity_id = ?
    """, (eid,))

    fd_val = _scalar(db, """
        SELECT COALESCE(SUM(quantity), 0) FROM holdings WHERE owner_entity_id=? AND type='fd'
    """, (eid,))

    ppf_val = _scalar(db, """
        SELECT COALESCE(SUM(current_balance), 0) FROM ppf_accounts WHERE entity_id=?
    """, (eid,))

    props = db.execute("SELECT ownership_json, current_value FROM properties").fetchall()
    prop_val = 0
    for p in props:
        if p["ownership_json"]:
            owners = json.loads(p["ownership_json"])
            if eid in owners:
                prop_val += (p["current_value"] or 0) * owners[eid] / 100

    loan_val = _scalar(db, """
        SELECT COALESCE(SUM(remaining_principal), 0) FROM loans WHERE entity_id=? AND status='active'
    """, (eid,))

    total = gold_val + holdings_val + esop_val + fd_val + ppf_val + prop_val - loan_val
    return {
        "id": eid, "gold": gold_val, "holdings": holdings_val, "esop": esop_val,
        "fd": fd_val, "ppf": ppf_val, "property": prop_val,
        "loans": loan_val, "total": total
    }


@app.route("/insurance")
def insurance_page():
    db = get_db()

    policies = db.execute("""
        SELECT p.*, e.name as entity_name,
               ppy.name as payer_name,
               ne.name as nominee_entity_name
        FROM policies p
        LEFT JOIN entities e ON e.id = p.entity_id
        LEFT JOIN entities ppy ON ppy.id = p.premium_payer_entity_id
        LEFT JOIN entities ne ON ne.id = p.nominee_entity_id
        ORDER BY p.status, p.start_date
    """).fetchall()

    upcoming = db.execute("""
        SELECT pp.due_date, pp.amount, pp.status, p.policy_no, p.type as policy_type,
               p.provider, e.name as entity_name
        FROM premium_payments pp
        JOIN policies p ON p.id = pp.policy_id
        LEFT JOIN entities e ON e.id = p.entity_id
        WHERE pp.status = 'pending' AND pp.due_date >= date('now')
        ORDER BY pp.due_date LIMIT 10
    """).fetchall()

    claims = db.execute("""
        SELECT ic.*, p.policy_no, e.name as entity_name
        FROM insurance_claims ic
        JOIN policies p ON p.id = ic.policy_id
        LEFT JOIN entities e ON e.id = p.entity_id
        ORDER BY ic.filed_date DESC
    """).fetchall()

    total_premium_year = _scalar(db, """
        SELECT COALESCE(SUM(
            CASE p.premium_frequency
                WHEN 'monthly' THEN p.premium * 12
                WHEN 'quarterly' THEN p.premium * 4
                WHEN 'half-yearly' THEN p.premium * 2
                WHEN 'yearly' THEN p.premium
                ELSE p.premium
            END
        ), 0) FROM policies p WHERE p.status = 'active'
    """)

    maturing = db.execute("""
        SELECT p.policy_no, p.provider, p.type, p.maturity_date, p.sum_assured,
               e.name as entity_name,
               CAST(julianday(p.maturity_date) - julianday('now') AS INTEGER) as days_left
        FROM policies p
        LEFT JOIN entities e ON e.id = p.entity_id
        WHERE p.maturity_date IS NOT NULL AND p.maturity_date >= date('now')
        ORDER BY p.maturity_date
    """).fetchall()

    nominees = db.execute("""
        SELECT p.nominee_name, p.nominee_relation, p.type as policy_type,
               p.sum_assured, e.name as entity_name
        FROM policies p
        LEFT JOIN entities e ON e.id = p.entity_id
        WHERE p.nominee_name IS NOT NULL
        ORDER BY p.nominee_name
    """).fetchall()

    db.close()
    return render_template("insurance.html",
        policies=policies, upcoming=upcoming, claims=claims,
        total_premium_year=total_premium_year,
        maturing=maturing, nominees=nominees)


@app.route("/budget")
def budget_page():
    db = get_db()

    budgets = db.execute("""
        SELECT b.*, e.name as entity_name
        FROM budgets b
        LEFT JOIN entities e ON e.id = b.entity_id
        ORDER BY b.start_date DESC
    """).fetchall()

    budget_data = []
    for b in budgets:
        cats = db.execute("""
            SELECT bc.name, bc.category_limit,
                   COALESCE(SUM(ba.amount), 0) as actual,
                   bc.category_limit - COALESCE(SUM(ba.amount), 0) as remaining
            FROM budget_categories bc
            LEFT JOIN budget_actuals ba ON ba.budget_category_id = bc.id
            WHERE bc.budget_id = ?
            GROUP BY bc.id, bc.name, bc.category_limit
            ORDER BY bc.category_limit DESC
        """, (b["id"],)).fetchall()

        contributors = db.execute("""
            SELECT bc.contributor_entity_id, e.name as contributor_name,
                   bc.amount, bc.date, bc.narration
            FROM budget_contributions bc
            LEFT JOIN entities e ON e.id = bc.contributor_entity_id
            WHERE bc.budget_id = ?
            ORDER BY bc.date
        """, (b["id"],)).fetchall()

        total_actual = sum(c["actual"] or 0 for c in cats)
        budget_data.append({
            "budget": dict(b),
            "categories": [dict(c) for c in cats],
            "contributors": [dict(c) for c in contributors],
            "total_actual": total_actual,
            "pct_used": (total_actual / b["total_limit"] * 100) if b["total_limit"] > 0 else 0
        })

    db.close()
    return render_template("budget.html", budget_data=budget_data)


@app.route("/fno")
def fno_page():
    db = get_db()

    positions = db.execute("""
        SELECT fp.*, e.name as entity_name,
               CASE WHEN fp.current_price AND fp.buy_price
                    THEN (fp.current_price - fp.buy_price) * fp.quantity
                    ELSE 0 END as pnl
        FROM fno_positions fp
        LEFT JOIN entities e ON e.id = fp.entity_id
        ORDER BY fp.status, fp.expiry
    """).fetchall()

    total_pnl = sum(p["pnl"] or 0 for p in positions)

    db.close()
    return render_template("fno.html", positions=positions, total_pnl=total_pnl)


@app.route("/documents")
def documents_page():
    db = get_db()

    docs = db.execute("""
        SELECT d.*, e.name as entity_name,
               GROUP_CONCAT(dt.tag, ', ') as tags
        FROM documents d
        LEFT JOIN entities e ON e.id = d.entity_id
        LEFT JOIN document_tags dt ON dt.document_id = d.id
        GROUP BY d.id
        ORDER BY d.category, d.added_date DESC
    """).fetchall()

    reminders = db.execute("""
        SELECT dr.*, d.original_name, d.category,
               e.name as entity_name
        FROM document_reminders dr
        JOIN documents d ON d.id = dr.document_id
        LEFT JOIN entities e ON e.id = d.entity_id
        WHERE dr.notified = 0
        ORDER BY dr.due_date
    """).fetchall()

    cat_counts = db.execute("""
        SELECT category, COUNT(*) as cnt FROM documents GROUP BY category ORDER BY cnt DESC
    """).fetchall()

    expired_soon = db.execute("""
        SELECT dr.due_date, dr.reminder_type, d.original_name, d.category,
               CAST(julianday(dr.due_date) - julianday('now') AS INTEGER) as days_left
        FROM document_reminders dr
        JOIN documents d ON d.id = dr.document_id
        WHERE dr.notified = 0
        ORDER BY dr.due_date
    """).fetchall()

    refs = db.execute("""
        SELECT er.entity_type, er.entity_id, er.field_name,
               d.original_name as doc_name
        FROM entity_references er
        JOIN documents d ON d.id = er.doc_id
        ORDER BY er.entity_type, er.entity_id
    """).fetchall()

    db.close()
    return render_template("documents.html",
        docs=docs, reminders=reminders, cat_counts=cat_counts,
        expired_soon=expired_soon, refs=refs)


# ---- NEW Phase 2+3 Pages ----

@app.route("/tax")
def tax_page():
    db = get_db()

    tds = db.execute("""
        SELECT el.tds_section, SUM(el.amount) as total,
               a.name as account_name, b.name as book_name
        FROM entry_lines el
        JOIN accounts a ON a.id = el.account_id
        JOIN entries e ON e.id = el.entry_id
        JOIN books b ON b.id = e.book_id
        WHERE el.tds_section IS NOT NULL AND el.tds_section != ''
        GROUP BY el.tds_section, a.id ORDER BY el.tds_section
    """).fetchall()

    corp_actions = db.execute("""
        SELECT ca.*, h.name as holding_name, h.symbol,
               e.name as entity_name
        FROM corporate_actions ca
        LEFT JOIN holdings h ON h.id = ca.holding_id
        LEFT JOIN entities e ON e.id = h.owner_entity_id
        ORDER BY ca.ex_date
    """).fetchall()

    stock_sells = db.execute("""
        SELECT st.*, h.name as holding_name, h.symbol, h.avg_price as buy_avg
        FROM stock_transactions st
        JOIN holdings h ON h.id = st.holding_id
        WHERE st.transaction_type = 'sell'
        ORDER BY st.transaction_date
    """).fetchall()

    # 80C contributions: PPF + LIC + ELSS
    ppf_contribs = db.execute("""
        SELECT entity_id, annual_contribution, bank_post_office
        FROM ppf_accounts WHERE annual_contribution > 0
    """).fetchall()

    lic_premiums = db.execute("""
        SELECT p.entity_id, e.name as entity_name,
               CASE p.premium_frequency
                   WHEN 'monthly' THEN p.premium * 12
                   WHEN 'quarterly' THEN p.premium * 4
                   WHEN 'half-yearly' THEN p.premium * 2
                   ELSE p.premium
               END as annual_premium, p.provider
        FROM policies p LEFT JOIN entities e ON e.id = p.entity_id
        WHERE p.type = 'life' AND p.status = 'active'
    """).fetchall()

    db.close()
    return render_template("tax.html",
        tds=tds, corp_actions=corp_actions, stock_sells=stock_sells,
        ppf_contribs=ppf_contribs, lic_premiums=lic_premiums)


@app.route("/chit")
def chit_page():
    db = get_db()

    chits = db.execute("""
        SELECT cf.*, e.name as entity_name
        FROM chit_funds cf
        LEFT JOIN entities e ON e.id = cf.entity_id
        ORDER BY cf.start_date DESC
    """).fetchall()

    chit_data = []
    for c in chits:
        members = db.execute("""
            SELECT * FROM chit_members WHERE chit_id = ? ORDER BY status
        """, (c["id"],)).fetchall()
        auctions = db.execute("""
            SELECT * FROM chit_auctions WHERE chit_id = ? ORDER BY month_number
        """, (c["id"],)).fetchall()
        chit_data.append({
            "chit": dict(c),
            "members": [dict(m) for m in members],
            "auctions": [dict(a) for a in auctions]
        })

    db.close()
    return render_template("chit.html", chit_data=chit_data)


@app.route("/corporate-actions")
def corporate_actions_page():
    db = get_db()

    actions = db.execute("""
        SELECT ca.*, h.name as holding_name, h.symbol,
               e.name as entity_name
        FROM corporate_actions ca
        LEFT JOIN holdings h ON h.id = ca.holding_id
        LEFT JOIN entities e ON e.id = h.owner_entity_id
        ORDER BY ca.ex_date DESC
    """).fetchall()

    upcoming = db.execute("""
        SELECT ca.*, h.name as holding_name, h.symbol,
               CAST(julianday(ca.ex_date) - julianday('now') AS INTEGER) as days_left
        FROM corporate_actions ca
        LEFT JOIN holdings h ON h.id = ca.holding_id
        WHERE ca.applied = 0 AND ca.ex_date >= date('now')
        ORDER BY ca.ex_date
    """).fetchall()

    db.close()
    return render_template("corporate-actions.html", actions=actions, upcoming=upcoming)


@app.route("/esop")
def esop_page():
    db = get_db()

    esops = db.execute("""
        SELECT eg.*, e.name as entity_name
        FROM esop_grants eg
        LEFT JOIN entities e ON e.id = eg.entity_id
        ORDER BY eg.grant_date
    """).fetchall()

    esop_data = []
    for es in esops:
        vested_value = es["vested_shares"] * es["fmv"]
        potential_value = es["total_shares"] * es["fmv"]
        exercise_cost = es["vested_shares"] * es["strike_price"]
        esop_data.append({
            **dict(es),
            "vested_value": vested_value,
            "potential_value": potential_value,
            "exercise_cost": exercise_cost,
            "vested_pct": es["vested_shares"] * 100 / es["total_shares"] if es["total_shares"] > 0 else 0
        })

    db.close()
    return render_template("esop.html", esop_data=esop_data)


@app.route("/invoices")
def invoices_page():
    db = get_db()

    invoices = db.execute("""
        SELECT i.*, b.name as book_name,
               COUNT(ii.id) as item_count
        FROM invoices i
        LEFT JOIN books b ON b.id = i.book_id
        LEFT JOIN invoice_items ii ON ii.invoice_id = i.id
        GROUP BY i.id
        ORDER BY i.invoice_date DESC
    """).fetchall()

    invoice_data = []
    for inv in invoices:
        items = db.execute("""
            SELECT * FROM invoice_items WHERE invoice_id = ? ORDER BY id
        """, (inv["id"],)).fetchall()
        invoice_data.append({
            "inv": dict(inv),
            "inv_items": [dict(it) for it in items]
        })

    pending = [d for d in invoice_data if d["inv"]["status"] == "pending"]
    pending_total = sum(d["inv"]["total_amount"] or 0 for d in pending)

    db.close()
    return render_template("invoices.html",
        invoice_data=invoice_data, pending=pending, pending_total=pending_total)


@app.route("/splits")
def splits_page():
    db = get_db()

    splits = db.execute("""
        SELECT es.*, fm.name as paid_by_name
        FROM expense_splits es
        LEFT JOIN family_members fm ON fm.id = es.paid_by_member_id
        ORDER BY es.date DESC
    """).fetchall()

    split_data = []
    for s in splits:
        lines = db.execute("""
            SELECT esl.*, fm.name as member_name
            FROM expense_split_lines esl
            LEFT JOIN family_members fm ON fm.id = esl.member_id
            WHERE esl.split_id = ?
        """, (s["id"],)).fetchall()
        split_data.append({
            "split": dict(s),
            "lines": [dict(l) for l in lines]
        })

    db.close()
    return render_template("splits.html", split_data=split_data)


# ============================================================
# HELPERS
# ============================================================

def _calc_networth(db):
    gold_rate = GOLD_RATE
    ledger = db.execute("""
        SELECT a.type,
               COALESCE(SUM(CASE WHEN el.side='debit' THEN el.amount ELSE -el.amount END), 0) as balance
        FROM accounts a
        LEFT JOIN entry_lines el ON el.account_id = a.id
        LEFT JOIN entries e ON el.entry_id = e.id AND e.book_id = a.book_id
        WHERE a.type IN ('asset','liability')
        GROUP BY a.type
    """).fetchall()

    ledger_assets = sum(r["balance"] for r in ledger if r["type"] == "asset" and (r["balance"] or 0) > 0)
    ledger_liabilities = sum(-r["balance"] for r in ledger if r["type"] == "liability" and (r["balance"] or 0) < 0)

    gold_val = _scalar(db, """
        SELECT COALESCE(SUM(CASE WHEN g.purity='24K' THEN g.grams * ? * 24.0/22.0 ELSE g.grams * ? END), 0)
        FROM gold_holdings g WHERE g.pledged = 0
    """, (gold_rate, gold_rate))

    prop_val = _scalar(db, "SELECT COALESCE(SUM(current_value),0) FROM properties")
    fd_val = _scalar(db, "SELECT COALESCE(SUM(quantity),0) FROM holdings WHERE type='fd'")
    ppf_val = _scalar(db, "SELECT COALESCE(SUM(current_balance),0) FROM ppf_accounts")

    total_assets = ledger_assets + gold_val + prop_val + fd_val + ppf_val
    total_liabilities = ledger_liabilities
    net_worth = total_assets - total_liabilities

    return {
        "net_worth": net_worth,
        "total_assets": total_assets,
        "total_liabilities": total_liabilities,
        "ledger_assets": ledger_assets,
        "gold_value": gold_val,
        "property_value": prop_val,
        "fd_value": fd_val,
        "ppf_value": ppf_val,
    }


def _asset_allocation(db):
    gold_rate = GOLD_RATE

    gold_val = _scalar(db, """
        SELECT COALESCE(SUM(CASE WHEN purity='24K' THEN grams*?*24.0/22.0 ELSE grams*? END),0)
        FROM gold_holdings WHERE pledged=0
    """, (gold_rate, gold_rate))

    stocks_val = _scalar(db, """
        SELECT COALESCE(SUM(quantity * avg_price), 0) FROM holdings
        WHERE type IN ('stock','esop')
    """)

    esop_val = _scalar(db, """
        SELECT COALESCE(SUM(vested_shares * fmv), 0) FROM esop_grants
    """)

    mf_val = _scalar(db, """
        SELECT COALESCE(SUM(quantity * avg_price), 0) FROM holdings WHERE type='mf'
    """)

    crypto_val = _scalar(db, """
        SELECT COALESCE(SUM(quantity * avg_price), 0) FROM holdings WHERE type='crypto'
    """)

    fd_val = _scalar(db, """
        SELECT COALESCE(SUM(quantity), 0) FROM holdings WHERE type='fd'
    """)

    ppf_val = _scalar(db, "SELECT COALESCE(SUM(current_balance), 0) FROM ppf_accounts")
    prop_val = _scalar(db, "SELECT COALESCE(SUM(current_value), 0) FROM properties")

    cash_val = _scalar(db, """
        SELECT COALESCE(SUM(CASE WHEN el.side='debit' THEN el.amount ELSE -el.amount END), 0)
        FROM accounts a
        JOIN entry_lines el ON el.account_id = a.id
        JOIN entries e ON el.entry_id = e.id AND e.book_id = a.book_id
        WHERE a.type = 'asset' AND (a.name LIKE '%Bank%' OR a.name LIKE '%Cash%')
    """)

    items = []
    def add(label, val):
        if val and val > 0:
            items.append({"label": label, "value": round(val, 2)})

    add("Gold", gold_val)
    add("Stocks", stocks_val)
    add("Mutual Funds", mf_val)
    add("Fixed Deposits", fd_val)
    add("PPF", ppf_val)
    add("Real Estate", prop_val)
    add("ESOP", esop_val)
    add("Crypto", crypto_val)
    add("Cash & Bank", cash_val)

    total = sum(i["value"] for i in items)
    for i in items:
        i["pct"] = round(i["value"] / total * 100, 1) if total > 0 else 0

    return {"alloc_items": items, "total": total}


if __name__ == "__main__":
    print(f"Database: {DB_PATH}")
    print(f"Starting DokFin Dashboard at http://localhost:5000")
    app.run(debug=True, host="0.0.0.0", port=5000)
