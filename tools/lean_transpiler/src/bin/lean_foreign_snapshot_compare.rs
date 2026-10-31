//! SOURCE: Offline M3 fixed-format comparator; independently parses frames/contents/receipt.
//! Author small-fixture checks only; real original/pair comparison belongs to Claude C's M3.
#[path = "foreign_snapshot_compare/mod.rs"]
mod comparison;
use master_graph_types::composition::Limits;
use std::{error::Error, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn numbers<const N: usize>(text: &str) -> Result<[u64; N]> {
    let mut result = [0; N];
    let mut fields = text.split(',');
    for value in &mut result {
        let field = fields.next().ok_or("missing finite request field")?;
        if field.is_empty() || !field.bytes().all(|b| b.is_ascii_digit()) {
            return Err("nondecimal request field".into());
        }
        *value = field.parse()?;
    }
    if fields.next().is_some() {
        return Err("extra finite request field".into());
    }
    Ok(result)
}

fn digest(text: &str) -> Result<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("expected digest needs64 hex digits".into());
    }
    let mut result = [0; 32];
    for (index, value) in result.iter_mut().enumerate() {
        *value = u8::from_str_radix(&text[2 * index..2 * index + 2], 16)?;
    }
    Ok(result)
}

fn account_limits(text: &str) -> Result<Limits> {
    let [
        work,
        read,
        compare,
        output_limit,
        hashed,
        allowance,
        live,
        candidates,
        _,
        _,
        _,
        _,
        _,
        _,
    ] = numbers::<14>(text)?;
    let mut shapes = [0_u32; 6];
    for (value, field) in shapes.iter_mut().zip(text.split(',').skip(8)) {
        *value = field.parse()?;
    }
    let [
        max_depth,
        max_term_nodes,
        max_proof_nodes,
        max_search_states,
        max_counter_carrier,
        max_counter_candidates,
    ] = shapes;
    Ok(Limits {
        work,
        read,
        compare,
        output: output_limit,
        hashed,
        allowance,
        live,
        candidates,
        max_depth,
        max_term_nodes,
        max_proof_nodes,
        max_search_states,
        max_counter_carrier,
        max_counter_candidates,
    })
}

fn run(args: &[String]) -> Result<()> {
    if args.len() != 11 {
        return Err("expected11 arguments: parent child SHA length profile G3_20 file_max total_max depth nodes checker14".into());
    }
    if args[4] != "LEAN-G3-MGCOMP1-CORE-1" {
        return Err("fixed CORE-1 comparison profile required".into());
    }
    let caps = numbers::<4>(&args[6..10].join(","))?;
    let context = comparison::Context {
        digest: digest(&args[2])?,
        length: numbers::<1>(&args[3])?[0],
        g3: numbers::<20>(&args[5])?,
        checker: account_limits(&args[10])?,
    };
    let caps = comparison::Caps {
        file: caps[0],
        total: caps[1],
        depth: caps[2].try_into()?,
        nodes: caps[3],
    };
    let summary =
        comparison::compare_dirs(Path::new(&args[0]), Path::new(&args[1]), &context, caps)?;
    println!(
        "SOURCE COMPARISON PASS content={} occurrences={:?} census_rows={} role_rows={} receipt_observations={:?} receipt_hashes={:?} independent_checker_peak={}",
        summary.content,
        summary.occurrences,
        summary.census_rows,
        summary.role_rows,
        summary.receipt_observations,
        summary.receipt_hashes,
        summary.independent_checker_peak
    );
    Ok(())
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if let Err(first) = run(&args) {
        eprintln!("SOURCE COMPARISON refused: {first}");
        std::process::exit(1)
    }
}
