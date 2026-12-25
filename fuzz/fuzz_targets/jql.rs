#![no_main]

use gritshield::database::repository::jql::{CustomQuerySpec, JqlCompiler};
use gritshield::deps::sea_orm::DbBackend;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let input = String::from_utf8_lossy(data).into_owned();
    if let Ok(spec) = CustomQuerySpec::parse_from_str(&input) {
        let _ = JqlCompiler::compile(&spec, DbBackend::Sqlite);
        let _ = JqlCompiler::compile(&spec, DbBackend::Postgres);
    }
});
