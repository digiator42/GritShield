use std::sync::{Mutex, OnceLock};

const CAPACITY: usize = 200;

fn buffer() -> &'static Mutex<Vec<String>> {
    static BUFFER: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    BUFFER.get_or_init(|| Mutex::new(Vec::new()))
}

fn stamp() -> String {
    chrono::Local::now().format("%H:%M:%S%.3f").to_string()
}

pub fn record(who: &str, message: impl AsRef<str>) {
    let line = format!("[{}] {:<14} {}", stamp(), who, message.as_ref());
    let mut buf = buffer().lock().unwrap_or_else(|e| e.into_inner());
    buf.push(line.clone());
    if buf.len() > CAPACITY {
        let overflow = buf.len() - CAPACITY;
        buf.drain(0..overflow);
    }
    println!("{}", line);
}

pub fn snapshot() -> Vec<String> {
    buffer()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

pub fn clear() {
    buffer().lock().unwrap_or_else(|e| e.into_inner()).clear();
}
