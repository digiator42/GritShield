use gritshield::http::request::Request;

fn seed_corpus() -> Vec<Vec<u8>> {
    vec![
        b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec(),
        b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\n\r\nhello".to_vec(),
        b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\nTransfer-Encoding: chunked\r\n\r\nhello".to_vec(),
        b"POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n".to_vec(),
        b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\nhello".to_vec(),
        b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: abc\r\n\r\n".to_vec(),
        b"GET /a?b=c%20d HTTP/1.1\r\nHost: x\r\nExpect: 100-continue\r\n\r\n".to_vec(),
        b"GET /../etc/passwd HTTP/1.1\r\nHost: x\r\n\r\n".to_vec(),
        b"\r\n\r\n".to_vec(),
        vec![0xFF; 64],
    ]
}

fn xorshift(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

#[test]
fn fuzz_request_parser_no_panics() {
    let mut state = 0x9E3779B97F4A7C15u64;
    let seeds = seed_corpus();

    for iteration in 0..10_000 {
        let mut input = seeds[(xorshift(&mut state) as usize) % seeds.len()].clone();
        let mutations = (xorshift(&mut state) % 6) + 1;
        for _ in 0..mutations {
            match xorshift(&mut state) % 4 {
                0 => {
                    let idx = (xorshift(&mut state) as usize) % (input.len() + 1);
                    input.insert(idx, xorshift(&mut state) as u8);
                }
                1 if !input.is_empty() => {
                    let idx = (xorshift(&mut state) as usize) % input.len();
                    input[idx] ^= xorshift(&mut state) as u8;
                }
                2 if !input.is_empty() => {
                    let idx = (xorshift(&mut state) as usize) % input.len();
                    input.remove(idx);
                }
                3 => {
                    input.truncate((xorshift(&mut state) as usize) % (input.len() + 1));
                }
                _ => {}
            }
        }
        let _ = Request::parse_bytes(&input);
        if iteration == 0 {
            let _ = Request::parse_bytes(&[]);
        }
    }
}

#[test]
fn huge_content_length_does_not_panic() {
    // Regression: h_end + 4 + content_length overflowed usize for huge values.
    for cl in ["18446744073709551615", "18446744073709551614", "18446744073709551610", "99999999999999999999999999"] {
        let raw = format!(
            "POST / HTTP/1.1\r\nHost: x\r\nContent-Length: {cl}\r\n\r\nhello"
        );
        assert!(Request::parse_bytes(raw.as_bytes()).is_err(), "cl={cl}");
    }
}
