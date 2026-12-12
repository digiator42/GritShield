# OpenAPI / Swagger

Auto-generated Swagger UI and OpenAPI spec for routes you already declared — no spec file to maintain.

```bash
cargo run --manifest-path examples/openapi_swagger/Cargo.toml
```

Open http://127.0.0.1:8083/admin/docs (spec: `/admin/docs/openapi.json`).

```bash
curl -i -X POST http://127.0.0.1:8083/api/v1/users -H 'Content-Type: application/json' \
  -d '{"email":"alan@example.com","name":"Alan"}'
curl -s http://127.0.0.1:8083/admin/docs/openapi.json
```

- Enable the `swagger` feature; `Router::new()` mounts `/admin/docs` and `/admin/docs/openapi.json`.
- `#[controller]`, `#[get]`, `#[post]`, `#[delete]` fill the route inventory; `GritSchema` fills the schema registry.
- `#[post("/users", body = CreateUser)]` documents the body and supplies the type `ctx.json` deserialises into.
- `Option<T>` fields are optional; integer widths map to `i64`, unknown types to strings.
- Path params are documented as strings; this example parses `:id` by hand and returns `400` on bad input.
- With `admin` enabled, `/admin/docs` sits behind the admin login — fetch the spec authenticated.
