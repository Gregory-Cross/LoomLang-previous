# EA-3E-B Bounded Implementation Review Input

Review authority: `loom-v0.3.2-ea3e-a`
(`bbc33d353741e1677fbf7c68077079693b60550f`)

Contract authority: `loom-v0.3.2-ea3e-contract-c2`
(`21ff863b42c771e665efd73ff20d7c430b939518`)

Implementation commit: `c401036` — Add source-wide endpoint propagation
authority

Pre-freeze correction: `aa91b65` — Refine finite recursive endpoint projections

This review is bounded to private EA-3E-B propagation and projections. It does
not claim bound-use applicability, obligation discharge, an EA-3E-ready
typestate, EA-4, or downstream integration.

## Changed paths

```text
src/compiler/effect_resolution.rs
src/compiler/effect_resolution/effect_endpoint.rs
src/compiler/effect_resolution/effect_endpoint/propagation.rs
docs/audits/EFFECT_AUDIT_EA3E_B.md
docs/audits/EFFECT_AUDIT_EA3E_B_IMPLEMENTATION_REVIEW_INPUT.md
docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv
```

The `effect_resolution.rs` change only exposes the existing mutual-recursion
fixture to sibling test descendants. The production implementation is isolated
in the new private `propagation` submodule.

## Source excerpts and review map

Line numbers refer to `c401036` for Rust source.

### Coordinate inventory and stable occurrence authority

`src/compiler/effect_resolution/effect_endpoint/propagation.rs:187-198`

```rust
struct PropagationTopology {
    coordinates: Box<[PropagatedCoordinate]>,
    predecessors: Box<[PredecessorRelation]>,
    sequences: Box<[SequenceRelation]>,
    choices: Box<[ChoiceRelation]>,
    invocations: Box<[InvocationRelation]>,
    controls: Box<[ControlRelation]>,
    definitions: Box<[DefinitionRelation]>,
    canonical_bytes: Box<[u8]>,
}
```

The iterative structural occurrence scan is at lines 256-393. Complete
coordinate/relation construction is at lines 480-1051. Canonical topology
encoding and deterministic ordering are at lines 1053-1150.

### Predecessor, sequence, choice, invocation, SCC, and control relations

`build_topology` constructs all relation families from the retained EA-3D
snapshot at lines 480-1051. The relevant source regions are:

```text
expression occurrences and definition roots      480-585
sequence slots and predecessor edges              586-682
choice regions, ordered arms, and predecessors    683-772
direct/open/recursive invocations                  773-856
callable SCC/member coordinates                    857-913
control equations and ordered outcomes             914-1009
canonical sort, duplicate rejection, and sealing  1010-1051
```

Stable bytes contain semantic authority; `PropagatedLocalAnchor` remains a
private lookup index and is not encoded as authority.

The coordinate encoder at current lines 205-229 writes, in order:

```text
length-framed B coordinate domain;
little-endian identity version;
length-framed complete EA-3D source-authority canonical bytes;
one coordinate-kind byte (0x01..0x0c);
length-framed kind-specific payload.
```

Definition-root access paths separately bind the expression-access domain,
version, and canonical owner definition. Child ordinals and semantic
region/invocation/equation/outcome identities are framed by their kind-specific
encoders. Topology records then frame each coordinate/relation independently at
current lines 1053-1156. The endpoint profile is intentionally bound later in
witness/support/proof identity, not into source occurrence identity. Test 070
separates identical payloads under different coordinate kinds and different
length-framed payloads. EA-3E-A's collision guard at
`effect_endpoint.rs:2678-2691` rejects equal fingerprints with unequal complete
bytes; its focused collision crucible is at lines 2944-2950.

### Source-derived support and endpoint fixed point

Fact initialization from the exact witness registry is at lines 1262-1376.
No support input is accepted by the transaction. `propagate_facts` at lines
1378-1684 derives support while iterating over the sealed topology.

Representative rule shape:

```rust
EndpointSupportHyperedge {
    conclusion: key,
    derivation: EndpointDerivationRule::SequenceSuffixUnreachable(...),
    premises: Box::new([barrier]),
}
```

The fixed point covers predecessor flow, ordered sequence barriers, choice
aggregation, calls/recursive members, controls, and definition/SCC entry
relations without recursively expanding a body.

### Canonical positive-proof extraction

Selected fixture proofs are built at lines 1686-1743 by delegating to the
frozen EA-3E-A canonical proof arena. Production has an empty registry and
therefore selects no proof. Conclusion/support/proof local-ID independence is
tested at lines 4532-4552.

### Endpoint outcomes

`build_outcome_projection` is at lines 1766-1862. It retains normal return,
ordered recoverable failures, unknown control routes, and exact fixture fatal
or divergence conclusions as distinct outcome variants. Fatal identities are
never inserted into the recoverable-failure expression.

### Refined operational projections

```text
control projection from retained EA-3D authority  1884-1901
topology-bound projection                         1903-1918
finite recursive marker projection               1920-1945
iterative acyclic occurrence projection           1947-2136
definition projection and may-failure rebuild     2138-2234
```

`project_occurrence` replaces only an exactly proven-unreachable occurrence
with the empty projection. It otherwise combines the retained local facts in
the original sequence/choice order. `aa91b65` corrects the recursive branch to
visit the selected finite member root once. Recursive invocations remain marker
projections, so neither member bodies nor SCCs are unfolded. Test 067 proves the
recursive arm/requirement survive while a checked overflow suffix after a
fixture-proven barrier and its sole may-failure case are removed.

### Transaction and exact production identity

The owning private transaction begins at line 2258. Production constructs the
frozen A transaction, reuses its exact production profile, and creates an empty
registry. Fixture authority is separately compiled under `#[cfg(test)]`.

The production identity gate at lines 2577-2643 requires:

```rust
if definition.operational != source.operational
    || definition.completeness != source.projection_completeness
    || &definition.may_failure != *failure
{
    return Err(EndpointPropagationError::ProductionSemanticDrift);
}
```

It also requires zero witnesses/support/proofs, no positive endpoint fact, and
byte-exact pending obligations.

### Independent reconstruction

`EndpointPropagationTransaction::validate_independent` at lines 2448-2514
rebuilds topology, facts, support, proofs, outcomes, and refined projections.
It then reruns the production identity gate when applicable. Tests 008-009 and
052-061 independently tamper with every B-owned authority family.

### Resource meters, failure injection, and lifecycle

Resource identities and limits are at lines 2646-2791. Overflow-safe metering
and aggregate charging are at lines 2793-2846. Structured failures are at
lines 2849-2893.

Tests 018, 062, and 063 cover measured charges, exact limits, one-above
rejection, reconstruction work, and aggregate work. Test 019 injects failure at
all 16 B publication boundaries. Test 020 runs successful destruction and late
failure cleanup on independent 512 KiB stacks.

### B/C/EA-4 firewalls

The private module declaration is at
`src/compiler/effect_resolution/effect_endpoint.rs:2693`. Tests 021 and 066
reject B-ready names, explicit-bound/applicability authority, pipeline/LIR
dependencies, and downstream consumers.

The implementation contains no:

```text
Ea3eReadyOperationalProgram
explicit-bound use reconstruction
obligation applicability publication
EffectAuditedMonoCatProgram transition
EA-4 consumption
LIR/interpreter/runtime/backend evidence input
```

## Controlled measurements

### Mandatory pre-freeze gates

| Gate | Exact evidence | Result |
| --- | --- | --- |
| finite recursive-member refinement | `ea3e_b_067_recursive_choice_refines_one_finite_member_without_unfolding` | passed after bounded `aa91b65` repair |
| ordinary shared-expression occurrence isolation | `ea3e_b_068_shared_expression_occurrences_are_path_isolated` | same resolved ID, distinct sibling paths/conclusions/support/proofs; substitution rejected |
| full production identity matrix | `ea3e_b_069_full_production_identity_matrix_is_zero_positive_and_exact` | all eleven carriers exact and zero-positive |
| coordinate grammar framing | `ea3e_b_070_coordinate_kind_and_payload_framing_are_domain_separated` | passed |

The production matrix cases are, in fixed order: control-free direct call,
direct recursion, mutual recursion, OptionMap, VectorMap, Iterate, nested
traversal inside Iterate, OpenExplicit, MaximalUnknown,
KnownCandidateConformance, and OpenProtocolProvenance. Every row invokes the
complete equality validator over ordered effects/failures/totality/resources,
completeness, all-definition may-failure indexes, and retained pending
obligation content/order. The last two rows also assert their exact retained
obligation variants. Applicability remains EA-3E-C.

Production conservative fact counts from test 069 are:

| Carrier | Coordinates | Reachability U / M / P | Continuation U / M / P |
| --- | ---: | ---: | ---: |
| direct call | 15 | 6 / 9 / 0 | 4 / 11 / 0 |
| direct recursion | 8 | 5 / 3 / 0 | 8 / 0 / 0 |
| mutual recursion | 23 | 9 / 14 / 0 | 19 / 4 / 0 |
| OptionMap | 21 | 6 / 15 / 0 | 5 / 16 / 0 |
| VectorMap | 25 | 6 / 19 / 0 | 7 / 18 / 0 |
| Iterate | 9 | 3 / 6 / 0 | 4 / 5 / 0 |
| nested Iterate traversal | 26 | 10 / 16 / 0 | 7 / 19 / 0 |
| OpenExplicit | 11 | 2 / 9 / 0 | 5 / 6 / 0 |
| MaximalUnknown | 11 | 2 / 9 / 0 | 5 / 6 / 0 |
| KnownCandidateConformance | 29 | 9 / 20 / 0 | 4 / 25 / 0 |
| OpenProtocolProvenance | 11 | 2 / 9 / 0 | 5 / 6 / 0 |

Here U/M/P mean Unknown/May/proven-positive. Unknown is a conservative final
fact. There is no unresolved published fact variant, so unresolved final facts
are zero. Counts are review evidence, not semantic identity.

| Fixture | Coordinates | Predecessors | Sequence | Choice | Invocation | Control | Definition |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| identity | 4 | 1 | 0 | 0 | 0 | 0 | 1 |
| sequence | 8 | 5 | 1 | 0 | 0 | 0 | 1 |
| choice | 9 | 6 | 0 | 1 | 0 | 0 | 1 |
| direct call | 15 | 8 | 1 | 0 | 2 | 0 | 2 |
| OptionMap | 21 | 14 | 2 | 0 | 1 | 1 | 2 |
| VectorMap | 25 | 18 | 2 | 0 | 1 | 1 | 2 |

Every production row has:

```text
witnesses = 0
support edges = 0
selected proofs = 0
pruned observations = 0
EA-3D semantic equality = exact
```

## Crucible map

| Frozen B cases | Test coverage |
| --- | --- |
| 1-8 | 001-007, 022-029, 065 |
| 9-22 | 011-017, 023, 030-037 |
| 23-30 | 007, 014, 024, 027-028, 038-040 |
| 31-39 | 004-006, 041-047 |
| 40-50 | 010, 017, 029-034, 043, 048-051 |
| 51-60 | 008-009, 052-061 |
| 61-64 | 018-020, 062-064 |
| 65-66 | 021, 066 |
| pre-freeze gates | 067-070 |

The focused B suite has exactly 70 tests. The frozen A suite retains 89.

## Validation evidence

```text
focused EA-3E-B:                    70 passed
frozen EA-3E-A:                     89 passed
effect_resolution:                 238 passed
effect_preparation (serial):       166 passed
effect_structure:                   15 passed
effect_scc:                         38 passed
default library:                   858 passed
callable_materialization:           57 passed
all-feature library:             1,254 passed
LIR golden (serial):                24 passed
native-JIT (serial):                67 passed
cargo check --all-features:             passed
cargo fmt --all -- --check:             passed
cargo xtask spec-check manifest:        passed
conformance key uniqueness:             passed
git diff/show whitespace checks:        passed
```

The all-target gate also passed the 858-test library, one binary target, seven
characterization tests, 24 LIR goldens, 67 native-JIT tests, two negative-ABI
tests, and four storage-legalization tests.

## Review disposition

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`.

Review only B's complete inventory, deterministic fixed point, source-derived
support, fixture proof plumbing, projections, exact production identity gate,
budgets, reconstruction, and firewalls. Do not reopen frozen A proof normal
form or profile architecture absent a concrete contradiction.

EA-3E-C and EA-4 are explicitly deferred.
