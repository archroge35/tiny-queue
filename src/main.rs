fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}

#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }

#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
// rev 10 (2026-12-16): extend edge case (check=161ms, ref=c056)
// rev 11 (2026-12-23): clean up notes (check=38ms, ref=5f08)
