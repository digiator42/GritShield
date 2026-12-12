# Admin Panel

A CRUD admin panel generated from SeaORM models, with login, an audit log and CSV export. No templates or route wiring.

```bash
GRITSHIELD_ADMIN_USER=admin GRITSHIELD_ADMIN_PASSWORD=choose-something \
  cargo run --manifest-path examples/admin_panel/Cargo.toml
```

Open http://127.0.0.1:8082/admin/login. With no credentials set, a password is generated and printed at startup.

```bash
curl -i localhost:8082/health
curl -i localhost:8082/admin/dashboard
curl -i -X POST localhost:8082/admin/api/login -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"choose-something"}'
curl -i 'localhost:8082/admin/product/search?q=WSHR'
curl -i localhost:8082/admin/product/export
```

- `#[derive(GritModel)]` and `#[derive(GritRelation)]` go on the entity in `src/models/product.rs`; `#[derive(GritAdmin)]` goes on `ProductRepository` in `src/repositories/product.rs`.
- Module names are part of the derive API: `products` maps to `models/product.rs` and `repositories/product.rs`. Overrides like `#[repository(entity = "...")]` take string literals.
- `grid_columns` is the whole visible surface; `read_only` rejects edits with 400; `internal_notes` is stored but never rendered.
- `mount_db` is required — without it panel handlers panic. `ensure_internal_audit_log_table` must run before the first save.
- The `admin` feature mounts `/admin/{model}` CRUD routes plus `/admin/dashboard`, `/admin/metrics`, `/admin/auditlog`, `/admin/rbac-matrix` and the static-panel APIs.
- Development credentials: `GRITSHIELD_ADMIN_USER` / `GRITSHIELD_ADMIN_PASSWORD`. In production (`APP_ENV=production`) set `GRITSHIELD_ADMIN_PASSWORD_HASH` instead.
- Failed logins return `200 {"status":"error"}` and sessions live in process memory; keep this behind your own auth outside local development.
