# W1-SIG Semantic Signature Derivation Audit

Baseline: `c5fd2a9` / tag `loom-v0.3.2-wave0`  
Authority: target v0.3.2, roadmap v0.2.2

## Result

### September 12: independent admitted-scope completion accepted

Review `77045e19-f81c-4679-8d71-cded171441cf` (attachment SHA-256
`13e678aa639dc55096b3a8d7032c4a16340f1667e61b0d61a538d4e7d515d74c`)
accepts W1-SIG completion for the assessed admitted production scope, including
the completed preservation and normal-build guards. It reviewed archive
`05f57836d0ccbd3970d649a3cae8af7c6bdab2cd050e933647ebe111c2a6c215`,
source inventory `4bc504f4c198b6f7ef4979f4b116d390186aa842d5c93305be590146db9af465`.
This later disposition supersedes the pending-completion wording below, not
the historical evidence. The separate [R1-CLOSE owner procedure/result act](LOOM_R1_CLOSE_OWNER_ACCEPTANCE_2026-09-12.md)
is now recorded. W1-CM revalidation and W1-EA have their own completion boundaries.

### September 11 later disposition and exit assessment

Review attachment `c862a9f3-8bac-4e04-934f-368b98df0824`, SHA-256
`c547a46ef6dbd8c7302c9cb99bf6951721b7c440a6e9b51387f224dd0b146e57`,
accepts the recovered Q2 sealing subject
`6008e375863ccf674ca87590ab1ed7ea6efdbfbe9d81f255bbf137a2272f392f`.
The follow-through reviews retain that acceptance. W1SIG-01 remains accepted;
Q1 remains nonblocking. Historical packages and pending-review records are not
rewritten. W0-E acceptance is recovered, not absent globally.

The bounded current-source exit assessment finds no remaining production
signature-authority gap. Its exact source/evidence and new regression results
are bound in `r1-closure-procedure-2026-09-11`; this is an explicit gate-obligation
assessment, not a claim that Q2 acceptance alone proved the whole gate.

| Exit obligation | Applicable source and evidence |
|---|---|
| Reachable executable and definition signatures | `derive` solves and materializes signatures, then `validate_derived_postconditions` walks roots/children/helpers and rejects missing signatures/structures before publication; `production_derivation_signs_every_reachable_node` invokes real derivation despite its fixture-module location |
| Callable associations | `build_callable_signatures` and `materialize_semantic_object` issue exact protocols and definition outputs; production postconditions reject missing function/closure associations; canonical external client reaches CM and checks definition/protocol identities |
| Environment-side-table omissions | Hidden environments may omit source-visible semantic-object entries, not concrete signatures; exact consumer contracts remain distinct; captured/helper fixtures do not replace production-derive evidence |
| Malformed references | Seven `static_reference_tests` cover dangling numeric/composed targets, semantic-stage propagation, valid exact targets and genuine indirect calls; absence never converts a dangling authoritative target into uncertainty |
| Sealed construction | `publish_derived` requires the private derivation certificate; `validate_existing`, its certificate and `publish_validated` are test-only; normal external negative requires E0425 for `validate_existing`, not E0603 or arbitrary failure |
| Restoration and copying | `restore_after_private_i2pa` returns already admitted source after restoring its original callable topology; preparation borrows all semantic tables/structures immutably. `Clone` copies admitted authority; neither is a new derivation route |

The construction-surface regression pins the complete private publisher module,
capability blocks and capability-reference file paths and line text. Its classification
includes Clone and does not truncate the module at its first `cfg(test)`.
This is a conservative source tripwire, not a formal Rust macro/unsafe proof.
Moving unchanged reference text between callers in the same file can evade that
inventory; enclosing caller and control-flow changes still require source review.
Such changes require an explicit source disposition, not automatic pin regeneration.

The test-only restoration comparison exhaustively names module/graph/callable/
structure fields, compares keyed contents, exact side-table entry presence and
each secondary map's fallback default, and
checks both Prepared and all sixteen injected Rejected stages on a canonically
derived input. The existing fixture rejection coverage and downstream V4/effect
identity comparisons remain. Same-count mutations discriminate signature, graph,
callable, structure and static-target changes. Equal stored entries with a changed
default, and absent versus explicitly stored default entries, are separate
negative controls. No new production hash or publisher
is introduced. Source preservation and complete resource accounting are separate
claims; W1-SIG need not wait for R1-CLOSE.

`tools/verify_loom_semantic_boundary.py` integrates the exact recovered external
clients as a repeatable default/all-feature normal-build regression. Each pair
uses the same Cargo-identified library; the canonical positive must compile and
execute. The harness retains source, compiler, library, client and executable
identities and rejects unrelated diagnostics. Run with explicit `--repo`,
`--cargo`, `--rustup` and a fresh external `--artifact-dir`. This nonblocking
integration does not reopen Q2 or establish production backend reachability.

W1-SIG exit closure is supported for this admitted production scope by the
accepted repairs plus the mapped current evidence; the external completion
record owns whether the newly added checks actually completed. W1-CM revalidation
is the next separate task, not an automatic V5 cutover or part of this patch.

### Retained original implementation account

The production semantic-signature pass was already a real consuming transition:
`EvidenceErasedMonoCatProgram -> SemanticallyTypedMonoCatProgram`. It derives
definition and node types from categorical constraints, rejects unresolved
variables, creates concrete structures, builds callable semantic objects, and
does not default unknown values to integers.

W1-SIG adds an explicit production postcondition audit before the sealed artifact
is published. It reconstructs definition-reachable topology and proves:

- every definition has an exact concrete signature whose structures exist;
- every reachable executable node has an exact concrete signature;
- static evidence is absent;
- every child and helper definition resolves;
- every callable function/closure has a declared protocol identity.

Hidden environment-bearing nodes may omit a source-visible semantic-object
side-table entry. They still require a concrete semantic signature. This avoids
fabricating an environment as a source-visible value-space object.

## Hand-authored defensive fixtures

`validate_existing` remains a separately documented fixture boundary. It does
not derive facts, and its node-disposition policy deliberately permits selected
internal signature omissions so malformed downstream classifier/lowerer
contracts can be tested without an unchecked typestate constructor. It validates
the exact tables consumed by the boundary under test and is not used by the
canonical source pipeline.

The canonical `CompilerPipeline` calls `semantic_signature::derive`. The new
postcondition applies to that production path. The all-feature matrix preserves
the defensive fixture tests while ensuring source compilation cannot publish an
incomplete derived artifact.

Two sum-layout fixtures carried contradictory `Unit -> Unit` concrete roots plus
sum semantic roots. They now use matching concrete sum structures; no production
behavior changed.

## Wave-1 entry guardrails

- Interpreter step/depth exhaustion remains oracle exhaustion, not Loom failure.
- Dynamic dictionary lifecycle remains mechanically source-unreachable; W1-CM
  must fail closed if that changes.
- Runtime descriptor callbacks remain outside language-call topology.
- The interpreter consumes the canonical LIR validator stack and does not define
  a second logical-LIR validity contract.

## Validation

```text
cargo +stable-x86_64-pc-windows-msvc test --lib compiler::semantic_signature -j 2
    11 passed

cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2
    731 passed

cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1
    24 passed

cargo +stable-x86_64-pc-windows-msvc test --test native_jit --all-features -j 2 -- --test-threads=1
    69 passed

cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
    passed
```

The existing compiler warning inventory is unchanged.
