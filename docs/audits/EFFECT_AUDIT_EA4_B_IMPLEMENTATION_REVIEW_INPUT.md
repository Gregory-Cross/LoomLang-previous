# EA-4-B Bounded Implementation Review Input

## Review boundary

```text
starting EA-4-A: b115a99071a9a2b3b5b8d16fd18473ab8ed46321
implementation:  37d0de5
identity gate:   c95788b
contract:        aabca1e01fd58b3ec6577bc5539fd2ae458b8c67
frozen EA-3E:    7d69eea54301f43cd7b71f96f12397ec9f5011c9
```

Review only the private EA-4-B completed-behavior authority: coordinate purity,
combined callable/control graph completeness, finite component closure,
canonical references, direct manifests, completed summaries, entry-bound
identities, independent reconstruction, budgets, transactionality, and private
lifecycle.

Do not infer as implemented:

```text
EA-4-C final policy selection or publication
origin proofs or conformance discharges
evidence manifest or EffectAuditedProgramIdentity
EffectAuditedMonoCatProgram
UsageLinearityAudit
pipeline, LIR, runtime, or backend integration
```

## Exact implementation surface

```text
src/compiler/effect_resolution/effect_endpoint/propagation/
    applicability/finalization.rs

src/compiler/effect_resolution/effect_endpoint/propagation/
    applicability/finalization/behavior.rs

src/compiler/effect_resolution/effect_endpoint/propagation/
    applicability/finalization/behavior/tests.rs

src/compiler/effect_preparation.rs
    (test-only alternate-origin fixture insertion only)
```

No pipeline or downstream module was modified.

## Source evidence map

| Authority | Source |
| --- | --- |
| behavior-only coordinate domain | `behavior.rs:49-81` |
| exhaustive edge-kind domain | `behavior.rs:86-137` |
| semantic edge record versus adjacency | `behavior.rs:154-193` |
| private B owner | `behavior.rs:347-358` |
| 17 budgets and checked meter | `behavior.rs:361-539` |
| 15 failure stages | `behavior.rs:541-559` |
| atomic B preparation and independent reconstruction | `behavior.rs:618-696` |
| behavior schema identity | `behavior.rs:756-781` |
| coordinate reconstruction and local/source binding | `behavior.rs:782-888` |
| iterative typed semantic-object encoding | `behavior.rs:978-1050` |
| callable/control vertex inventory | `behavior.rs:1051-1141` |
| recursive marker validation | `behavior.rs:1369-1465` |
| complete semantic edge census | `behavior.rs:1467-1735` |
| behavior-only occurrence encoders | `behavior.rs:1910-2009` |
| iterative combined SCC decomposition | `behavior.rs:2017-2207` |
| component ordering and canonicalization | `behavior.rs:2234-2407` |
| internal/external/open references | `behavior.rs:2409-2512` |
| member/component encoding | `behavior.rs:2529-2608` |
| completed summaries | `behavior.rs:2617-2735` |
| entry-bound behavior identity | `behavior.rs:2737-2767` |
| reachability and collision checks | `behavior.rs:2788-2884` |
| evidence-only invariance crucible | `behavior/tests.rs:372` |
| valid provenance-differential identity crucible | `behavior/tests.rs:1622-1660` |
| source-coordinate injection rejection | `behavior/tests.rs:1663-1689` |
| occurrence/role/control-context sensitivity | `behavior/tests.rs:1692-1832` |
| canonical-writer source guard | `behavior/tests.rs:1835-1876` |
| external-reference growth measurement | `behavior/tests.rs:1879-1889` |
| all resource boundaries | `behavior/tests.rs:1215-1300` |
| all failure stages | `behavior/tests.rs:1302-1373` |
| 512 KiB lifecycle crucibles | `behavior/tests.rs:1376-1449` |
| B/C/publication firewalls | `behavior/tests.rs:1164-1213`, `1455-1461` |

## Highest-value review questions

1. Can any A policy/provenance/evidence byte enter a behavior coordinate,
   component, summary, or behavior identity?
2. Is the local/source/behavior coordinate relation exact and bijective?
3. Does the edge census consume frozen topology and shared execution authority
   rather than rediscovering calls or candidates?
4. Are parallel occurrence records preserved while SCC adjacency alone is
   deduplicated?
5. Are callable and control vertices decomposed in one iterative graph?
6. Is every SCC finite, including self recursion, mutual recursion, Iterate
   recurrence, and mixed callable/control cycles?
7. Are component ordinals derived only from complete coordinate bytes?
8. Can any internal reference contain a recursive self-digest?
9. Does every external reference name both the complete target component and
   exact target entry ordinal?
10. Do open explicit and maximal unknown remain distinct semantic terminals?
11. Are recursive summary markers checked against complete current SCC
    authority rather than accepted as completion?
12. Are manifests direct-only and occurrence-sensitive?
13. Is each behavior identity definition- and entry-bound rather than treated
    as an extensional quotient?
14. Does independent reconstruction cover every stored family and compare full
    bytes on digest matches?
15. Does any downstream consumer, B-ready type, proof, discharge, evidence
    manifest, or final program identity exist prematurely?

## Important semantic details

### Recursive dispatch arms

When a closed indirect candidate lies inside the frozen recursive-member
topology, its final relation is `RecursiveCurrentCall` and its global candidate
arm remains present in `candidate_arm`. A nonrecursive closed candidate uses
`ClosedIndirectCandidateArm`. The representation preserves both recursion role
and arm authority without inventing two executable edges for one occurrence.

### Iterate relations

Every Iterate control records its recurrence backedge. `IterateStepRelation` is
used when an executable invocation is owned by the Iterate step. A step with no
invocation (for example the controlled `CatInr` fixture) has no fabricated step
call edge. Definition-to-control and nested-control edges retain structural
entry into the Iterate/control equation.

### Evidence invariance

The current production origin domain still has no alternate supported proof
producer. A `#[cfg(test)]` bounds-builder method accepts an explicit existing
origin kind only for isolated fixtures; it does not add a production insertion
path or publish any compiler authority. Test 112 uses it to construct two
separately valid EA-3E/A sources with different declaration-origin and staged
A-policy bytes, then requires identical canonical B edges, references,
manifests, components, summaries, and behavior identities. The earlier copied-A
tamper test remains and separately proves that an invalid A owner is rejected.

### Occurrence identity purity

All occurrence content is rebuilt behavior-only before entering canonical B
families:

```text
invocation occurrence = canonical owner + structural path + dispatch arm
control occurrence    = canonical owner + structural path
edge/reference role   = exact edge kind + candidate arm + callback path
control context       = control kind + typed semantic context + recurrence role
```

No occurrence encoder writes an EA-3E stable coordinate or EA-3D source-binding
identity. Test 113 replaces a self-consistent edge occurrence with real EA-3E
source-bound coordinate bytes and independent validation rejects it. Tests 114
and 115 prove path, arm, callback, control-context, and recurrence sensitivity.
Test 116 source-checks the canonical encoder functions for forbidden evidence
and source-authority inputs.

### External-reference representation

External references currently retain the target component's complete canonical
identity bytes plus exact entry ordinal. Since that identity binds complete
target component bytes, dependency chains have superlinear aggregate storage.
Test 117 records `5,257`, `20,944`, and `70,210` aggregate bytes for synthetic
chains of length 2, 3, and 4. The 128 MiB frozen resource bound fails closed;
no fixed-size address is claimed by the V1 grammar.

## Controlled counts

Counts are ordered as:

```text
coordinate, vertex, semantic-edge, SCC-adjacency, component, member,
internal-reference, external-reference, open-reference, definition
```

```text
identity:          1 1 0 0 1 1 0 0 0 1
closed candidate:  2 2 2 2 1 2 2 0 0 2
OptionMap:         3 3 2 2 3 3 0 2 0 2
VectorMap:         3 3 2 2 3 3 0 2 0 2
Iterate:           2 2 2 2 2 2 1 1 0 1
nested Iterate:    4 4 4 4 4 4 1 3 0 2
OpenExplicit:      2 2 2 1 2 2 0 1 1 1
MaximalUnknown:    1 1 2 1 1 1 1 0 1 1
mixed cycle:       3 3 3 3 1 3 3 0 0 2
```

## Crucible inventory

The B module reports 117 tests:

```text
001-023   coordinate mapping and complete edge authority
024-035   SCCs, dependency order, components, ordinals, self-digest exclusion
036-052   versioned encoding, collision closure, identity sensitivity
053-067   summaries, recursive markers, direct manifests, independent tamper
068-072   unsupported-policy independence and private/downstream firewalls
073a-q    all 17 exact resource limits and one-below rejection
074a-o    all 15 injected failure boundaries
075-078   512 KiB stack success/drop and late-failure cleanup
079-080   frozen budget domain and dynamic-dictionary exclusion
081       controlled fixture census
112-116   occurrence identity-purity verification gate
117       external-reference storage-growth measurement
```

## Validation environment

```text
toolchain: stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

The final exact command matrix is recorded in `EFFECT_AUDIT_EA4_B.md`. The
focused B command passes 117 tests serially; the default library passes 1071,
the all-feature library passes 1467, and the complete default-feature
all-targets matrix passes without a failure.

## Required conclusion boundary

A conforming review may freeze EA-4-B only as:

```text
private completed-behavior authority complete
behavior identity excludes evidence/provenance
callable/control references finitely completed
no final proof, discharge, evidence manifest, or program identity
no EffectAudited compiler typestate
no pipeline or downstream integration
EA-4-C and UsageLinearity still pending
```
