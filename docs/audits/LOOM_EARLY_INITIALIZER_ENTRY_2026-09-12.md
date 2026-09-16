# Early initializer semantic-entry increment

Implemented as a bounded preparatory increment after reviews 1167e245 and
c00984bc approved the early sealed view and the owner instructed implementation.
This is not the full initializer successor or independent acceptance.

## Implemented boundary

`SemanticallyTypedMonoCatProgram::initializer_entry` returns a private-field,
lifetime-bound `ValidatedInitializerEntry`. It borrows that exact sealed source
and carries the existing definition/root, Unit semantic input, exact whole
derived output and unchanged source arity; logical argument count is zero.
Checked lookups and exhaustive owner-kind dispatch reject missing, dangling or
wrong-role facts. No new table, arena, canonical identity, callable protocol or
permission is minted. Stable declaration/provenance binding remains a later pass.

An iterative structural comparator resolves nested objects/signatures/effects,
compares ordered products/sums and complete callable semantics, and accepts
equal semantic content under different local IDs. It ignores ABI resolution
metadata, not semantic ownership conventions. Completed pairs support shared
DAGs; active-pair cycles reject. Current inference rejects recursive semantic
types, separately from ordinary recursive definitions, so this does not adopt
or remove a recursive-type language feature.

Both production derivation and the cfg(test) existing-signature validation path
enforce initializer root/output coherence before publication. The latter cannot
skip an initializer just because its invocation mapping is intentionally absent.
Existing Function/Closure derivation, I1/B/D/P dispatch, generated-result policy,
initialization timing/frequency/caching, limits and restore constructor remain
unchanged. Source borrowing and clone/reseal preservation are tested; actual
initializer I2PA Prepared/Rejected restoration is not established, because the
current I1 consumer still cannot admit this entry role.

## Verification and first delivery

Sixteen new tests pass: real producer and callable-result separation; arity;
wrong-kind/absent/dangling/non-Unit facts; same-size root/output substitutions;
equal-content distinct IDs; nested order and cycles; source/clone/reseal binding;
shared DAG reuse; equal Pure effects and differing ABI states; each ownership
difference; missing effects; and nested callable domain/codomain changes.
Malformed fixture probes are not claims of public-source reachability.

The first worker delivery failed `cargo check --tests` on two unsupported
`SecondaryMap.len()` calls in one new test. Root replaced these with
`iter().count()`; original bytes and failure output remain retained. A separate
source reviewer identified no additional demonstrated production defect and
recommended the five extra comparator tests, subsequently integrated. This is
model review plus executed checks, not independent human acceptance.

External checkpoint `ei13` under
`C:/Users/gregg/.codex/visualizations/2026/09/09/01a08789-1ad8-7a33-bd8d-b930ac441eb7`
retains the 744-file preimage inventory, immutable first delivery, both reviews,
formatted integration plans, first failure, final executable and selected-test
receipts. `checks-r2/source.json` binds the tested code; documentary installation
is a later, separately checked change. Full default/all-feature submission
matrices remain owner-deferred, not passed or waived.

Final default-edit checks passed **337 unique library tests and seven public-source
integration tests**, with one manual admission probe ignored. This is the union
of 263 library passes in `checks-r2` and 75 separately selected EA/public-pipeline
library passes in `consumers`, with one shared pipeline test counted once. The
sixteen new tests are included, not additional.
Formatting, `cargo check --tests`, library/integration builds and scoped whitespace
checks passed. Public fixtures retain the UsageLinearity cutoff rather than
claiming native execution. Tested inventory file SHA256:
`52f79838d897f9801c4c533108bb71e1f61c89c313e84cec1c4d1fc314035420`.
Check summary SHA256:
`ec5729bf4f306a342d9da4abd4cb2a4e11f5feb9ab6ec4ab0b928fb4afe7e1b5`;
consumer summary SHA256:
`72e9c447c82dac75088baf0386d34a064a6755f5fb1e3fc1e866dba202896c8c`.

## Next actual boundary

The [successor proposal](LOOM_INITIALIZER_ENTRY_ENCODING_PROPOSAL_2026-09-12.md)
separates fixed entry derivation from registry-relative direct applications,
retains exact source occurrence coverage, makes role-selected profile equations
explicit and removes redundant fields from new unfrozen encodings. Its flat
incremental record allowance is not a complete preconstruction proof: unchanged
collections and simultaneous temporary ownership still need justified bounds.
Resolve those obligations and the concrete successor review before changing
I1/B/D/P authority. No production V5, UsageLinearity bypass or capacity acceptance
follows from this early patch.
