#![no_main]

use gritshield::deps::serde_json::{json, Value};
use gritshield::mcp::schema::validate;
use libfuzzer_sys::fuzz_target;
use std::sync::OnceLock;

fn schemas() -> &'static [Value] {
    static SCHEMAS: OnceLock<Vec<Value>> = OnceLock::new();
    SCHEMAS.get_or_init(|| {
        vec![
            json!({
                "type": "object",
                "properties": {
                    "count": { "type": "integer", "minimum": 1, "maximum": 100 },
                    "name": { "type": "string", "minLength": 1, "maxLength": 32, "pattern": "^[a-z]+$" },
                    "tags": { "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": 4, "uniqueItems": true },
                    "ratio": { "type": "number", "multipleOf": 0.5 }
                },
                "required": ["count"],
                "additionalProperties": false
            }),
            json!({
                "anyOf": [
                    { "type": "string", "pattern": "^a" },
                    { "type": "integer", "minimum": 10 }
                ]
            }),
            json!({ "type": "object", "properties": {} }),
        ]
    })
}

fuzz_target!(|data: &[u8]| {
    // Schemas are developer-supplied (fixed above); the instance is the
    // attacker-controlled bytes, as it is from an MCP client / LLM.
    if let Ok(instance) = gritshield::deps::serde_json::from_slice::<Value>(data) {
        for schema in schemas() {
            let _ = validate(schema, &instance);
        }
    }
});
