# Running DokFin

One-time setup:

```bash
make web-build   # builds the web app (needs `bun`)
cargo build --release
```

Every time you want to use it:

```bash
make serve
```

Then open **http://localhost:5000** in a browser. Leave the terminal window open — closing it stops the app.

## First time in the app

- Click **Setup** in the sidebar and fill in your name and family name. This creates your ledger book and starting accounts.
- Or, to explore with sample data first: `cargo run -- config seed-demo --force`, then `make serve`. This loads a fictional family (the "Shah Parivaar") so you can see every screen populated before switching to your own data.

## Where your data lives

Everything is stored locally in `~/.dokfin/dokfin.db` — nothing leaves your computer. Back it up like any other file, or use the **Backup** page in the app.

## Something broke?

Run `cargo test` from the project folder — if that passes, the problem is likely data-specific, not a bug in the app itself.
