//! Standalone test adapter; not included in the compiler module graph.
//! Compile with rustc, then pass the executable to ei24_capped_arithmetic_oracle.py.
#[path = "../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_capped_arithmetic.rs"]
mod arithmetic;

use arithmetic::{Cap, history, reconstruction};

fn evaluate_line(line: &str) -> Result<u64, ()> {
    let fields = line.split_whitespace().collect::<Vec<_>>();
    let number = |text: &str| text.parse::<u64>().map_err(|_| ());
    match fields.as_slice() {
        ["add", left, right] => Ok(Cap::new(number(left)?)
            .add(Cap::new(number(right)?))
            .value()),
        ["mul", left, right] => Ok(Cap::new(number(left)?)
            .mul(Cap::new(number(right)?))
            .value()),
        ["pow2", exponent] => Ok(Cap::pow2(number(exponent)?).value()),
        ["history", nodes, q, explicit, free, constructions] => Ok(history(
            number(nodes)?,
            number(q)?,
            number(explicit)?,
            number(free)?,
            number(constructions)?,
        )),
        ["reconstruction", prior, h, k] => reconstruction(number(prior)?, number(h)?, number(k)?)
            .map(Cap::value)
            .map_err(|_| ()),
        _ => Err(()),
    }
}

fn main() -> std::io::Result<()> {
    use std::io::{self, BufRead, Write};

    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        match evaluate_line(&line?) {
            Ok(value) => writeln!(stdout, "{value}")?,
            Err(()) => writeln!(stdout, "ERROR")?,
        }
    }
    Ok(())
}

#[test]
fn stdin_adapter_contract() {
    assert_eq!(evaluate_line("add 12582912 1"), Ok(arithmetic::T));
    assert_eq!(evaluate_line("mul 0 18446744073709551615"), Ok(0));
    assert_eq!(
        evaluate_line("pow2 18446744073709551615"),
        Ok(arithmetic::T)
    );
    assert_eq!(evaluate_line("history 1 1 0 0 1"), Ok(4));
    assert_eq!(evaluate_line("reconstruction 0 1048577 0"), Err(()));
    assert_eq!(evaluate_line("unknown 1"), Err(()));
}
