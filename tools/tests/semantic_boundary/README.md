# Normal-library semantic-boundary probes

The existing `fixture_boundary_probe.rs` and `canonical_derive_probe.rs` are
driven by `tools/verify_loom_semantic_boundary.py`. They check unavailable
test-only construction and a positive programmatically constructed source.
They do not parse textual Loom source.

`textual_source_probe.rs` is a separate positive external client. Compile it
against an identified **normal** library (not a `cfg(test)` library), using the
matching `rustc`, dependency search directory and Cargo-reported native link
search arguments:

```text
rustc --edition=2024 --extern Loom=<identified-libLoom.rlib> -L dependency=<deps> <native-link-args> textual_source_probe.rs -o <external-executable>
<external-executable> <absolute-textual_source_scalar.loom> scalar
<external-executable> <absolute-tests/fixtures/lir/make_adder.loom> capturing
```

Run both cases for normal default and all-feature libraries. Preserve the
source/dependency applicability decision, library/compiler/client/fixture and
executable hashes, exact arguments, exit statuses, stdout and stderr. Nonzero
exit, unexpected output or stale bindings fail the check. A reused library is
not a fresh compilation of changed source. Use an external short output path.

The expected single-line marker starts `TEXTUAL_SOURCE_V4_AUDITED`, with the
selected `mode`, then `canonical_definitions=true canonical_protocols=true
scc_membership=true effect_audit=true stop=UsageLinearityAuditUnavailable`.
The scalar suffix is `capturing=false indirect=false`; the capturing suffix is
`capturing=true indirect=true`. Require empty stderr. The probe's assertions
check every definition's canonical identity/SCC and every present definition
protocol, with at least one real protocol; not every static definition requires
a first-class protocol. Zero final effect records is an expectation for this
exact constant fixture, not arbitrary programs accepted under the `scalar` mode.
The canonical/SCC booleans mean required entries are present, not an independent
encoding or SCC-correctness proof. Capture and indirect-call booleans establish
separate existence, not target correspondence between those two records.

These checks exercise normal textual elaboration through production V4 CM and
final audit, then verify the deliberate UsageLinearity stop. They do not execute
the backend, prove all callable forms, select a W1-CM acceptance procedure, or
replace a required final test matrix. The September 12 focused development
receipt lives externally under `cm0912`, separate from the existing Q2 harness.
