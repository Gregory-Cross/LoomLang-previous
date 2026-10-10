//! Deliberately does not read stdin, parse an unbound grammar or emit a receipt.
fn main() -> std::process::ExitCode {
    eprintln!("HELD: canonical encoders, trusted channel and operational profile are unbound");
    std::process::ExitCode::from(78)
}
