use gritshield::mcp_tool;
use gritshield::routing::engine::RequestContext;
use serde::Deserialize;
use serde_json::Value;

#[mcp_tool(
    name = "server_status",
    service = "Platform",
    description = "Version and health of this MCP server"
)]
pub async fn server_status(_ctx: &RequestContext, _args: Value) -> Result<Value, String> {
    Ok(serde_json::json!({
        "framework": "GritShield",
        "version": env!("CARGO_PKG_VERSION"),
        "healthy": true,
    }))
}

#[derive(Debug, Deserialize)]
pub struct SearchArgs {
    pub query: String,
    #[serde(default)]
    pub limit: u32,
}

#[mcp_tool(
    name = "search_incidents",
    service = "IncidentService",
    description = "Full-text search over incident records",
    schema = r#"{
        "type": "object",
        "properties": {
            "query":   { "type": "string",  "description": "Free-text query" },
            "limit":   { "type": "integer", "description": "Max results", "minimum": 1, "maximum": 100 }
        },
        "required": ["query"]
    }"#,
    required_role = "Operator"
)]
pub async fn search_incidents(
    ctx: &RequestContext,
    args: SearchArgs,
) -> Result<Value, String> {
    let limit = args.limit.clamp(1, 100);

    Ok(serde_json::json!({
        "query": args.query,
        "limit": limit,
        "hits": [],
        "called_by": ctx.claims.as_ref().map(|c| c.sub.clone()),
    }))
}

#[mcp_tool(
    name = "run_query",
    service = "IncidentService",
    description = "Execute a read-only query and return the rows",
    schema = r#"{
        "type": "object",
        "properties": {
            "sql": { "type": "string", "description": "SQL to execute" }
        },
        "required": ["sql"]
    }"#,
    required_role = "Admin"
)]
pub async fn run_query(ctx: &RequestContext, args: Value) -> Result<Value, String> {
    let sql = args
        .get("sql")
        .and_then(Value::as_str)
        .ok_or_else(|| "a 'sql' string is required".to_string())?;

    // The framework checks the role; this is the business rule.
    if !ctx
        .claims
        .as_ref()
        .map(|c| c.role == "Admin")
        .unwrap_or(false)
    {
        return Err("run_query requires the Admin role".to_string());
    }

    Ok(serde_json::json!({ "sql": sql, "rows": [] }))
}

#[mcp_tool(
    name = "delete_incident",
    service = "IncidentService",
    description = "Permanently delete an incident (destructive)",
    enabled = false,
    schema = r#"{
        "type": "object",
        "properties": {
            "id": { "type": "string" }
        },
        "required": ["id"]
    }"#,
    required_role = "Admin"
)]
pub async fn delete_incident(_ctx: &RequestContext, args: Value) -> Result<Value, String> {
    let id = args
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "an 'id' string is required".to_string())?;

    Ok(serde_json::json!({ "deleted": id }))
}

#[mcp_tool(
    name = "acknowledge_incident",
    service = "IncidentService",
    description = "Acknowledge an incident on behalf of the on-call engineer",
    schema = r#"{
        "type": "object",
        "properties": {
            "id":     { "type": "string" },
            "note":   { "type": "string" }
        },
        "required": ["id"]
    }"#,
    required_role = "Operator"
)]
pub async fn acknowledge_incident(
    _ctx: &RequestContext,
    args: Value,
) -> Result<Value, String> {
    let id = args
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "an 'id' string is required".to_string())?;

    if id == "unknown" {
        return Err(format!("no incident with id '{}'", id));
    }

    Ok(serde_json::json!({ "acknowledged": id }))
}
