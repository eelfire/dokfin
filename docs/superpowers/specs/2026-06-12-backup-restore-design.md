# Backup/Restore Implementation Spec

## Goal
Database backup/restore with create/list/restore/delete commands using filesystem copy operations.

## Architecture
Pure filesystem ops — copies the SQLite DB to `~/.dokfin/backups/` with timestamped names. No new tables or dependencies.

## CLI
```
dokfin backup create   [--label <label>] [--output <path>]
dokfin backup list
dokfin backup restore  <path>
dokfin backup delete   <path>
```

## Out of Scope
- Encryption
- Compression
- Cloud sync
- Data export (separate feature)
