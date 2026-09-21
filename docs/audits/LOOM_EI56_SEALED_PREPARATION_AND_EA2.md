# EI56: sealed private EA preparation and checked V5 EA-2

Date: 2026-09-19. Status: implemented and verified at the sealed-preparation / EA-2
scope; not independent acceptance, completed I3-B, a resolved summary or public
EffectAudited output.

## Concrete result and scope

The private chain now consumes actual P -> checked I3-A -> EI55 Inputs into a
fresh EA-1 census, sealed no-explicit-bound preparation and constructed/checked
V5-bound EA-2 stage. It does not fabricate a predecessor or adapt the old V4
preparation session. The same local semantic kernel and structural planner serve
both concrete predecessor paths; production continues to use V4.

The stage owns its preparation and flat per-definition occurrence records,
including local facts, execution-ordered children and exact symbolic V5 call /
iteration bindings. It is a real structural result, not another query adapter.
Callee resolution remains EA-3 work. No effect-free execution follows from
empty intrinsic call facts or an empty explicit-bound set.

Initializer execution remains a distinct symbolic call role. The original
real-inference fixture is used directly through P and I3-A; its constructed
stage contains one initializer call and zero callable invocations. A missing
initializer callable protocol is not an Open call or permission to omit it.
Compose executes inner then outer while retaining path ordinals 1 then 0.
Shared nodes receive separate owner/path rows and behavior bindings.

No explicit claim authoring API is installed here. A supplied explicit claim
rejects before sealing, and that rejection sticks to the returned input owner:
retrying with absence cannot reinterpret it as a successfully empty claim set.
The empty seal selects the existing ExactOrMaximalUnknown profile; neither
Open-program admission nor a new operational-policy choice is introduced.

The default executable's constructed-and-checked records include:

| Existing source case | Definitions | EA-2 rows | Symbolic calls | New stage combined work | New stage peak logical bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Textual scalar | 1 | 1 | 0 | 872,590 | 212,642 |
| `compose_order` | 2 | 10 | 0 | 2,770,894 | 735,895 |
| `forward_call` | 5 | 14 | 1 ordinary Eval | 21,520,598 | 6,137,522 |
| Real-inference initializer | 4 | 5 | 1 initializer / 0 invocations | 4,779,947 | 1,329,546 |

These are source-bound logical-account observations, not runtime benchmarks or
large-route guarantees. Query and original-predecessor accounts remain separate.

## Ownership, checking and canonical boundary

Preparation keeps EI55's spent query scope. A separate EA-stage scope meters
fresh construction/checking; I3-A's historical allowance is not reinstated.
Independent queries use the I lane of that same retained query meter. Returned
preparation rejection preserves complete Inputs and the attempt receipt; EA-2
rejection preserves complete Preparation, including both spent scopes. New
partial output is dropped, and no work debit is refunded. Successful output can
also be consumed back to its complete predecessor.

EA-2 construction uses iterative execution-preorder DFS. Independent checking
uses native-edge breadth-first enumeration, unique owner/path/node coverage,
fresh local-fact equality and exact input-to-behavior association. It verifies
every ordered child edge/path and every call/iteration occurrence, then proves
flat preorder closure by reverse subtree intervals. Only validated rows are
re-encoded and compared with the retained complete canonical records and seal.
The implementation shares semantics/encoding, not construction traversal.

New identity domains are private V1 domains. The absent-bound record frames the
fresh primitive registry, node profile, summary schema, origin schema, selected
profile tag and zero explicit records. The preparation envelope binds that
record to the existing source binding and accepted V3 SCC authority.

A local definition record frames the fixed bound/profile bytes and stable owner,
then its execution-preorder rows: path, structural kind/control roles, existing
EA-1 fact encoding, ordered `(edge, local-row-index)` children, and symbolic
alternative. A call includes its role and full behavior occurrence identity;
an iteration includes its full behavior identity and retained capture count.
Definition/MonoCat arena IDs, usage claims, global source/behavior/SCC/envelope
roots and the final stage root are not local canonical parents. Definitions sort
by complete stable-owner bytes. The final envelope binds preparation and the
ordered complete definition records. Digests never replace full comparisons.

## Incremental resource contract

The new stage uses the existing capped A/I meter as a separate named account.
No cap is raised. Existing EA-2 limits remain 65,536 occurrences, depth 64,
262,144 path ordinals and 262,144 construction work. Root depth is one, so the
deepest path has 63 ordinals. Checked cardinality/path arithmetic precedes each
new task-path allocation. Both construction and checking apply the same limits.

Guarded arrays cover task/queue shells, paths, child links, flat rows, owner and
identity bytes, sorting indices, independent coverage flags and interval tables.
Local facts have guarded retained payload; encoding/checking scratch gets its
own overlapping lease. Canonical copying, hash inputs and full comparison
operands are debited separately. Growth and cleanup are reserved before allocation.
Output, independent scratch and predecessor can coexist; the earlier owner's
account remains intact rather than being treated as unused stage capacity.

The existing EA-1 constructors now use borrowed-table duplicate/completeness
scans instead of opaque BTreeSet storage, preserving their first-error order and
exact canonical output. Their buffers are pre-sized to 1,330/185 bytes; final
primitive/node identities remain 597/185 bytes. A source-derived finite lease
covers current 27-primitive/26-rule census work, fixed schema buffers and
construction/boxing overlap. Local facts have at most seven expression nodes,
depth three, two failure identities, four resource-expression slots and 38
encoded bytes. The local read allowance includes the shallow slot census, not
only serialized bytes. Encoder scratch starts at four explicitly reserved slots.

These are bounds for the current executable local kernel, not arbitrary imported
expressions or future semantic extensions. Current-table and encoding controls
pin that premise. General expression policies are unchanged. Accounts describe
requested logical payload/work, exclude allocator metadata and already-owned
predecessor storage, and make no physical RAM or timing claim. The independent
checker uses bounded linear lookup; this is not a large-route capacity claim.

## Verification

The executable review subject is the 852-path inventory
`02907c2e5c2ac050850533c2c4f8b1cb9f998ed345cd7b88e8299ab2f461f096`.
The final documentary postimage is separately checked against these exact tested
Rust bytes. The matrix and focused selections completed as follows:

| Check | Result |
| --- | --- |
| Default `--all-targets` | 1,635 passed, zero failed, two ignored |
| `--all-features` | 2,050 passed, including eleven doctests; zero failed, three ignored |
| Nine new EI56 tests | Nine passed, also rerun as an enumerated nonzero selection |
| EI55 input / shared-planner / existing structural selections | 7 / 2 / 15 passed |
| I3-A selection | 42 passed, one ignored |
| I2-P-A selection | 152 passed, one ignored |
| Production V4/EA preservation / explicit admission-boundary selection | One passed each |
| `check --all-features`, formatting and working-diff whitespace | Exit 0 |
| Semantic-authority surface and Entry interval Python controls | Seven passed in each of normal, `-O`, and `-OO` modes |
| Legacy specification manifest | Exit 1: the same 101 missing `docs/specfications/` references |
| Existing HEAD whitespace | Exit 2: retained historical disposition |

Focused selections overlap the full suites and one another; do not add them
into a unique-test total. Warnings remain. Both historical nonzero commands
remain nonpasses. Tests were serial and offline/locked, with assertions and
overflow checks enabled. Every changed executable subject used a distinct
guarded build target. The initial check passed on the earlier source but is
not substituted for the final corrected-source matrix.

The new tests extend the existing finite corpus through actual constructed
records: empty/scalar, direct chains/cycles, both tails, current closure, ordinary
Eval, Option/Vector traversal, Iterate, Compose, shared-node paths and the real
initializer. They test sticky explicit rejection, independently rejected altered
and re-encoded bindings/links/facts, exact/one-under finite precharges, arithmetic
overflow, structural endpoints, late stage-budget denial and full predecessor
custody/retry accounting on 512 KiB stacks.

The real 16,384-owner whole-route observation and manual optimizer benchmark
were not run. No new Kani/Verus, external acceptance or physical-performance
claim is made. Existing admission brackets remain observations, not required
failure thresholds.

The focused source review compared EI55's production-used planner extraction and
V4 attachments with their preimage and found no changed operational rule. New
EI56 source review corrected the initial schema-length premise and local-read
reservation before final test execution. A proposed depth change was rejected
after tracing the existing root-depth-one caller; a boundary control was added.
This is primary review assisted by a read-only worker, not external acceptance.

Evidence is external under
`C:\Users\gregg\.codex\visualizations\2026\09\09\01a08789-1ad8-7a33-bd8d-b930ac441eb7\ei56`.
The fresh build, commands, logs, source inventory and executable hashes are bound
by the existing source-isolation helper. No Git publication is part of this task.

## Next bounded work

Continue from this owning EA-2 result into fresh private EA-3 resolution using
the accepted V3 SCC authority and retained protocol/initializer distinctions.
EA-2 is not a resolved operational summary or completed I3-B. EI53 remains a
separate unfinished scalability workstream. Both real 16,384-owner whole-route
obligations remain required before I3-E; none is waived or moved to an optional
benchmark. I3-C/D/E, UsageLinearity, backend execution and release are unchanged.


