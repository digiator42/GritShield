# RBAC and Capabilities

Login plus five endpoints guarded by roles and compile-time capability tokens. No database.

```bash
cargo run --manifest-path examples/rbac_caps/Cargo.toml
```

| User | Role | Password |
|------|------|----------|
| `ada` | Admin | `admin123` |
| `mike` | Manager | `manager123` |
| `olga` | Operator | `operator123` |
| `audrey` | Auditor | `auditor123` |
| `vic` | Viewer | `viewer123` |

```bash
curl -c jar -X POST http://127.0.0.1:8084/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"olga","password":"operator123"}'
curl -b jar -i http://127.0.0.1:8084/api/logs
```

- `GET /api/ping` is public; everything else needs a session (401 otherwise).
- `GET /api/reports` uses `role = "Auditor"`; `GET /api/team/roster` uses `ctx.require_role("Manager")?`.
- `GET /api/logs` uses `#[cap(ViewAuditLog)]`; `POST /api/refunds` ORs `ManageBilling` and `RefundOrder`; `DELETE /api/accounts/:id` uses `#[cap(DeleteAccount)]`.
- `GET /auth/me` returns the resolved session role; `/logout` is handled by the auth middleware.
- Roles inherit through `add_role_inheritance` in `src/main.rs`; capability-to-role mappings live in `declare_security_caps!` in `src/security.rs`.
- Use one `#[cap(...)]` attribute per handler and list every capability inside it.
