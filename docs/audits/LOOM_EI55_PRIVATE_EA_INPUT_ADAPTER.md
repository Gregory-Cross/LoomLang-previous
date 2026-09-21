# EI55: shared structural rules and private EA input preparation

Date: 2026-09-19. Status: implemented and verified at this bounded input-slice
scope; not independent acceptance or completed I3-B.

## Scope

EI54 authorizes private I3-B on actual committed P -> accepted I3-A inputs while
the real large-source lifecycle work remains separate and mandatory before I3-E.
This slice implements a source-owning, borrowed structural/protocol input adapter
and extracts the shared EA-2 planner. It does **not** publish an EA-1/2/3 stage
certificate, complete I3-B, seal operational bounds, admit Open programs, or alter
production's concrete V4 predecessor. No canonical grammar/version is minted.

The input owner consumes the complete private I3-A `Prepared`, retaining original
typed P source, exact and behavior witnesses, source binding, operational V3
product, envelope, validation adjuncts and accounting. The query interface exposes
no cloning constructor, mutable source or public raw parts. A failed start returns
the exact predecessor. Query rejection leaves the owner intact; explicitly
consuming the input owner returns that same predecessor. Successful queries are
borrows, not separately owned proof objects.

## One executable structural planner

`effect_structure_plan.rs` owns the exhaustive node rules: expected EA-1
composition, evaluation order and graph-edge ordinals, branch/arm roles,
traversal outcome/cardinality/resource roles and Iterate step/capture coordinates.
Its child description is fixed inline storage or a borrowed Eval argument slice.
It allocates nothing and rejects an unrepresentable argument-edge ordinal before
copying children. Compose's execution order remains inner then outer even though
its structural edge ordinals are 1 then 0. Curry/Uncurry/Fix do not traverse helper
definitions or capture descriptors as graph children.

The production V4 adapter retains its occurrence/call/traversal/iteration lookups
and existing public tree. It attaches V4 authority to this shared plan; there is
no public V4/V5-selectable typestate. The private V5 adapter uses the same rules
to resolve an exact path from the selected definition root, not arbitrary arena
node coordinates or display names. Shared nodes remain distinct paths.

A plan is not a complete signature or operational summary. Future EA construction
must derive local facts from its freshly sealed EA-1 authority and use the shared
composition check. This slice's tests execute the existing sealed census and
that check, but the adapter itself does not yet install the census or claim its
cost as part of a completed EA stage.

## Exact source-to-behavior association

Call queries match definition, node, complete path, stable owner and seven-way
call kind against retained typed V5 occurrences. Complete identity bytes link
the selected row to the accepted behavior witness. Direct application, tail to
definition, self-tail and current-closure evaluation remain distinct; ordinary
Eval and the two traversal callback kinds use their exact owner/path/kind/callback
site. No digest-only match, ordinal coincidence, V4 discovery or rederived
candidate provenance supplies authority. Retained candidate order is untouched.

Protocol input is borrowed from the same checked typed source. Matching selects
the existing relation, not a usage outcome to decide operational behavior.
Closed/Open relations are retained as such; a missing input fails rather than
becoming a purity claim or invented declaration. Eligibility remains P's gate.
The next resolver must get targets/candidates/recursion from behavior, not from
requirements, origins or meet outcomes.

**Clarification to EI54's abbreviated dependency table:** not every direct
authority bundle has `code_target.target_protocol_ref`. Ordinary invocation does;
initializer execution has a distinct EntryV1 bundle. The adapter keeps an explicit
initializer-entry alternative with no callable protocol. That absence is neither
an Open invocation nor a prohibition on separately authorized use of its result.
It does not reinterpret initializer entry as callable invocation, import usage
permissions, or change initialization timing/arity. The exact selected call's
behavior identity remains available in both cases.

## Query accounting, not a whole-stage resource qualification

The adapter starts a fresh query scope using the existing capped transactional
meter. It cannot increase those caps or reset/copy I3-A's spent account. Repeated
queries debit the same scope. This is a bounded implementation allowance for the
input-query slice, **not** a selected numeric policy for all of I3-B.

Each definition/record/node read has a fixed shallow-payload read and inspection
charge before access. The opaque owner-map lookup has a conservative full-key
comparison allowance. Followed canonical buffers are charged by both complete
operand lengths in the comparison category; path comparisons charge their u16
operand byte lengths. Root-to-node walking checks the unchanged depth-64 limit
before reading path elements; selected child lookup is bounded by three inline
children or one borrowed argument slot. No source-sized index, path copy,
canonical output, variable payload or operational tree is allocated by a query.

The only newly owned heap payload is the precharged shared meter, with cleanup
reserved before allocation. Live/peak numbers exclude the already owned
predecessor and allocator headers; they are not physical whole-process memory.
Each atomic denial retains prior successful work and consumes none of the denied
debit. There is no query-wide rollback; retrying a query can consume another
successfully admitted prefix before a later denial.

The complete EA lifecycle still needs its own construction/independent-check
account, census, retained trees/local records, encoding, bounds and cleanup.
The existing EA occurrence/path/construction and expression/equation/endpoint
limits have not been weakened or declared satisfied by a handful of queries.

## Verification and next work

The final executable verification binds the 847-path source inventory
`9aec5f5e6a5a3f30f67e94dc7af0d2d49877efcfbf0817e8cf25f6148238dcea`.
The subsequent audit/roadmap edits are documentary only; external preservation
evidence compares their final postimage with these exact tested Rust bytes.

| Check | Result |
| --- | --- |
| Default `--all-targets` | 1,626 passed, zero failed, two ignored |
| `--all-features` | 2,041 passed, including eleven doctests; zero failed, three ignored |
| Seven new input-adapter tests and two shared-planner tests | All nine passed, also rerun as nonzero enumerated selections |
| Existing structural tests | 15 passed |
| I3-A selection | 34 passed, one ignored |
| I2-P-A selection | 152 passed, one ignored |
| Production V4/EA preservation | One passed |
| Explicit admission-boundary selection | One passed with `--ignored` |
| `check --all-features`, formatting and working-diff whitespace | Exit 0 |
| Semantic-authority surface and Entry interval Python controls | Seven passed in each of normal, `-O`, and `-OO` modes |
| Legacy specification manifest | Exit 1, the same 101 missing `docs/specfications/` references |
| Existing HEAD whitespace | Exit 2, retained historical disposition |

Focused selections overlap the full suites and each other; do not add their
counts into a unique-test total. Warnings remain. The two historical nonzero
commands remain nonpasses, not a new waiver or blanket clean-checkpoint claim.
The real 16,384-owner whole-route observation and manual optimizer benchmark
were not run. No new Kani, Verus, independent acceptance or physical-performance
result is claimed.

The executed adapter corpus includes empty/scalar, direct chains and cycles,
tail-other, self-tail, current-closure, ordinary Eval, Option and Vector callback,
Iterate and shared-node/two-path cases. It queries every enumerated reachable
occurrence from actual P -> I3-A owners, compares local composition with freshly
reconstructed sealed EA-1 in the test, and checks full custody on restoration.
The real-inference initializer fixture completes that chain with exactly one
initializer entry and zero invocation entries. All seven call kinds therefore
have executed query coverage; this is not complete EA summary/control coverage.
Bad owner/path/depth and failed-start cases retain the predecessor; exact and
one-under budgets distinguish a late denied debit from prior admitted work.

Earlier failed/cancelled attempts are preserved, not folded into the passing
matrix. The initial check found a test-only child-visitor arity mistake.
An early default run exposed the incorrect assumption that `compose_order`
contains an initializer call; it actually has ten structural occurrences and
zero calls. A cancelled intermediate build established no test result. The
next initializer test went through the generic legacy fixture converter and
failed `validate_existing` before P with `CallableOutputMismatch`. The final
test instead retains the original `semantic_signature::derive` result from
the existing real-inference fixture. Its old module/V4 wrapper remains intact.
No inherited validator was weakened, and the derived-versus-generic-fixture
validation distinction is not claimed repaired. No production code changed
for those test corrections.

Primary source/caller/precharge review, assisted by a bounded read-only worker,
also added the explicit typed Iterate -> behavior full-identity join before
final verification. This is self-review assistance, not independent approval.

Evidence is retained outside source at
`C:\\Users\\gregg\\.codex\\visualizations\\2026\\09\\09\\01a08789-1ad8-7a33-bd8d-b930ac441eb7\\ei55`.
`review4/` holds the complete source inventory, configuration, exact commands,
logs, enumeration and executable hashes. `before/`, `postimages/`,
`source-review.md` and `final-preservation.json` retain the source boundary,
failed-attempt dispositions and final documentary continuity. Every executable
source revision used a distinct guarded build target; tests were serial,
offline/locked, with assertions and overflow checks enabled.

## Next implementation boundary

Continue from this adapter to source-owning sealed EA preparation and fresh
EA-2/EA-3A/C/D/E reconstruction, sharing existing semantics and accepted V3 SCC
authority. Finalize each actual stage's local grammar, envelope and resource
contribution before minting it. Retain EI53 and both real 16,384-owner whole-route
obligations; no I3-C/D/E, UsageLinearity, backend or release claim follows.
