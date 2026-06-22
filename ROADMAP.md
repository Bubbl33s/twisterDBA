# Roadmap

twisterDBA aims to bring **DataGrip-class database tooling to the terminal** —
keyboard-first (Vim-modal, LazyVim-style) with optional mouse support as the
feature surface grows, running on the minimal footprint of a native TUI.

This roadmap is intentionally long-horizon and evolves over time. Dates are not
promised; phases ship when they're ready. Feedback and contributions on
prioritization are welcome — open an issue or see [CONTRIBUTING.md](CONTRIBUTING.md).

**Legend:** ✅ Shipped · 🚧 In progress · 🗓️ Planned

---

## Shipped

- ✅ **Multi-DB** — PostgreSQL, MySQL/MariaDB, SQLite
- ✅ **Schema Explorer** — deep introspection (schemas, tables, views, columns, indexes, foreign keys, routines) with speed-search
- ✅ **Schema-aware SQL editor** — Tree-sitter highlighting, statement-under-cursor execution, Vim modal editing (Normal/Insert/Visual)
- ✅ **Results grid** — virtual scrolling, inline cell editing, auto-pagination, CSV export
- ✅ **Floating modals** — Connection Manager, Quick Documentation, Keymap Help, Command Palette
- ✅ **Lua scripting** — themes, keymaps, commands, data extractors, and event hooks via LuaJIT
- ✅ **OS keychain** — credentials stored via Keychain Services / Credential Manager / Secret Service
- ✅ **Borderless Darcula UI** — TrueColor theming with Nerd Font icons, session persistence

---

## Horizon 1 — Deepen the IDE core

### SQL autocompletion 🚧
Schema-aware completion as you type: SQL keywords, schema objects (tables, views,
columns), and basic alias resolution — iterating toward clause-aware suggestions.

### Advanced editor & execution modes 🗓️
- Execute the current **visual selection**, the **whole script**, or individual statements
- Multiple statements → multiple result tabs
- Find/replace, keyword case toggling, and a built-in SQL formatter

### Mature Data Editor + transactions 🗓️
- Staged multi-cell edits with **Submit / Revert** (pending-changes buffer)
- Insert and delete rows
- Per-console transactional sessions (BEGIN / COMMIT / ROLLBACK, manual transaction mode)

### Professional results grid 🗓️
- Column sorting, quick filtering, in-grid search
- Transposed single-row view, dedicated value viewer, explicit NULL handling

---

## Horizon 2 — Distribution, input, sync

### Cross-platform distribution & community 🗓️
- CI/CD (format, lint, test, release) and prebuilt binaries for Linux (GNU/musl), macOS (Intel/Apple Silicon), and Windows
- Packaging via Homebrew, Scoop, and Winget
- Issue templates, Code of Conduct, and product demos

### Mouse support (optional, LazyVim-style) 🗓️
- Click-to-focus panels, cells, and tree nodes; scroll grid/editor/explorer; drag to resize splits — keyboard remains the primary interface

### Cloud Sync (E2EE) 🗓️
- End-to-end encrypted sync of connections, keymaps, and SQL consoles (AES-256-GCM, Argon2id key derivation)
- Backends: S3/MinIO and encrypted Git; secure bidirectional reconciliation over TLS 1.3

---

## Horizon 3 — Full DataGrip parity (long term)

### Semantic completion & refactoring 🗓️
- Full scope resolver aware of CTEs, subqueries, and chained aliases
- Go-to-definition, basic rename refactoring, live templates/snippets

### DBA depth 🗓️
- Execution plan visualization (`EXPLAIN` / `EXPLAIN ANALYZE`)
- Session and lock monitoring, role and permission management

### More database engines 🗓️
- Oracle, SQL Server, and analytical engines (DuckDB, Snowflake, Redshift)

### Import/export & comparison 🗓️
- CSV import into tables, additional export formats, richer data extractors
- Schema diff/compare and full DDL generation

### Relational navigation 🗓️
- Foreign-key navigation ("go to related"), bookmarks/favorites, and a query history browser

---

*This document reflects current direction and is subject to change based on
community feedback and contributions.*
