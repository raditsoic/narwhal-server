# narwhal-backend (`narwhal-hub`)

Self-hosted Rust microkernel hub for **narwhal**, a quiet, fast personal Android dashboard.
There is no AI chat or AI UI inside the app — external coding agents connect to `narwhal-hub` over MCP to author and push plugins, SDUI layouts, and logic, while the Android shell renders them offline-first.

- **Android companion repository:** [`raditsoic/narwhal-android`](https://github.com/raditsoic/narwhal-android)
- **Visual design system & themes:** [DESIGN.md](DESIGN.md) (`Polar Night` default, `Deep Sea`, `Iceberg`)
- **System architecture & phased roadmap:** [docs/architecture-spec.md](docs/architecture-spec.md)
- **Shared v1 JSON Schemas & fixtures:** [schema/](schema/)

---

## Repository Layout

```text
narwhal-backend/
├── Cargo.toml                  # Rust crate manifest (`narwhal-hub`)
├── src/                        # Axum HTTP server, SQLx store, seed data, schema validation
├── migrations/                 # SQLite migrations (+ Postgres-compatible SQL in migrations/postgres/)
├── tests/                      # API integration tests & schema fixture parity tests
├── schema/                     # Canonical v1 JSON Schemas & fixtures (ThemeConfig, PluginManifest, SDUI, Tabs, SyncBatch)
├── DESIGN.md                   # Visual tokens, WCAG AA contrast verification, theme presets
└── docs/                       # Architecture specification & system diagrams
```

---

## HTTP API (Phase 1)

| Method | Endpoint | Description |
| --- | --- | --- |
| `GET` | `/health` | Health check (`status`, `service`, `version`) |
| `GET` | `/v1/bootstrap` | Returns active theme (`Polar Night`), all 3 built-in themes, navigation tabs (`today`, `read`, `spend`), and seeded `Today` SDUI widgets (`#9 Commute Checker`, `#2 Personal Ops`, `#1 Minimal Habit Bar`) |
| `POST` | `/v1/sync` | Applies offline outbox ops, writes to `records` and actor-tagged `record_audit`, and returns delta records + refreshed SDUI widgets |
| `GET` | `/v1/plugins` | Lists registered plugins |
| `POST` | `/v1/plugins` | Validates and registers a `PluginManifest` v1 payload |

---

## Configuration (Environment Variables)

| Variable | Default | Description |
| --- | --- | --- |
| `DATABASE_URL` | `sqlite://narwhal-hub.db?mode=rwc` | SQLite connection string (auto-creates local DB file on startup) |
| `NARWHAL_BIND` | `0.0.0.0:8080` | TCP bind address for the HTTP server |
| `RUST_LOG` | `narwhal_hub=info,tower_http=info` | Tracing filter directive |

### Database Setup (SQLite & Postgres)

- **SQLite (default, zero-friction):** `narwhal-hub` runs embedded migrations from `migrations/` automatically on startup and seeds the built-in themes, tabs, plugins, and `Today` widgets.
- **Postgres:** Postgres-compatible DDL migrations are provided in [`migrations/postgres/0001_init.sql`](migrations/postgres/0001_init.sql) for self-hosted Postgres deployments.

---

## Local Development

### Prerequisites
- Rust stable toolchain (`rustup`, `cargo`, `rustfmt`, `clippy`)

### Run the Hub Server
```bash
# Default local SQLite (narwhal-hub.db) on 0.0.0.0:8080
cargo run

# Custom bind address and database path
DATABASE_URL="sqlite://local.db?mode=rwc" NARWHAL_BIND="127.0.0.1:8080" cargo run
```

### Format, Lint & Test
```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

---

## License

MIT License — see [LICENSE](LICENSE).
