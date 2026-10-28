//! Private regression harness for physical compiler mechanisms that are not
//! reachable from the production pipeline until UsageLinearity exists.

pub(crate) mod cap_attrib;
mod characterization;
#[cfg(test)]
mod codex_f_0192_fuel_cleanup;
mod demo_runner;
mod g2_byte_identity_probe;
mod guarded_match_tests;
mod lir_golden;
mod native_jit;
mod storage_legalization;

#[cfg(feature = "traversal-fusion-pilot")]
mod categorical_egraph_benchmark;

#[cfg(feature = "traversal-fusion-pilot")]
#[test]
#[ignore = "manual categorical optimizer benchmark; not a production example"]
fn categorical_optimizer_benchmark_is_available_to_the_private_harness() {
    categorical_egraph_benchmark::run_benchmark();
}
