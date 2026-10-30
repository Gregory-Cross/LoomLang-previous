# RC2 allowed-input specification

SOURCE: Evidence filenames below identify members of the outside author packet
`C:\Users\grego\.codex\reviews\2026-10-29-CODEX-F-OCP-RC2-C9-SEPARATION-R1`.
Its final OUTPUT_BINDINGS.json binds that evidence; independent review is pending.

PROPOSED: This is the R1 binding of the RC2 specification drafted on0226.
Its operand catalog comes from the installed semantic contracts below.
It instantiates the existing CUT sections 5.2, 6.1-6.3 and owner D3; it adopts no
new callable guarantee, operational profile, language restriction or producer.
The specification is semantic: an implementation read is permitted only if it
can be justified by one of the following inputs. Reading a field does not add it
to this list. All proposed tests start NOT RUN.

SOURCE: Rebased from the unsealed0226 draft; all seven existing RC2 preimages
and all37 primary/leaf reference files are byte-identical (BASE_DELTA.json).
No native step is authorized or run on0227. Every new native control is NOT RUN.

SOURCE: The subject is the private, successful Eligible V5 path at export
8aed369, from exact-source/behavior projection through I3-A, EA input preparation,
EA-2, EA-3, EA-3E, EA-4-A/B/C and final publication. Production remains V4. The
unchanged D3 void condition applies to this subject and to any later composition.

PROPOSED: Write B for the behavior projection, L for the allowed local inputs,
P for the frozen operational policy, O for semantic operational records, X for
the exact successful source, and S for the source binding. Then:

```text
O = F(B, L, P)
S = bind(X, B)
final = finalize(S, O, P)
```

SOURCE: P in these equations denotes operational policy. The implementation
transport root SourceBehaviorBindingRootV1 is S here; its complete X/B framing
is distinct from operational policy. The retained S4 frame encloses that root.

PROPOSED: These equations describe successful semantic products, not elapsed
work, allocation history, readiness, diagnostics, or acceptance under every
quota. A source-only change can change resource costs or refusal under a fixed
budget without giving a different semantic operational record permission to
publish. All admission, independent checking, first-failure and custody checks
still run. Invalid raw mutants are negative controls, never Eligible positives.

PROPOSED: B has the following independent semantic coordinates:

1. Every callable owner, including isolated definitions; exact stable semantic
   owner identity, independent of arena numbers and allocation order.
2. Every runtime call occurrence: owner-relative structural path, one of the
   seven frozen call kinds, optional callback component path, and stable
   occurrence identity. Parallel occurrences remain distinct.
3. Each source-owned concrete direct relation and its exact target owner.
4. Each source-owned candidate relation, its canonical arm ordinal and target
   owner. No origin, producer or meet evidence is a target coordinate.
5. Each source-owned Open relation: exact semantic protocol and call kind. Open
   means no fabricated target, not a default finite candidate population.
6. Iterate/control occurrence coordinates and semantic capture-component width.
   Graph adjacency, SCC membership, internal/external classification,
   condensation and deterministic order are reconstructed from these inputs.

PROPOSED: L permits only the existing operational meaning of the typed local
program, associated with the exact owner and occurrence:

1. Operation form, fixed primitive semantic identity and arity, and intrinsic
   semantic effects, failure/totality and resource facts specified by the
   installed EA-1 contract sections "Primitive facts" and "Local operation
   facts". Checked arithmetic can fail; wrapping/saturating/comparison/Boolean
   primitives are total and observation-free; division has prioritized zero and
   overflow cases; remainder has zero only; shifts use InvalidBounds; VectorMap
   has allocation-failure/resource facts. A malformed arity rejects rather than
   selecting another rule. Scalar constant payloads, display labels and source
   locations are excluded from operational identity. A semantic declaration name
   used as an exact owner coordinate remains B, not a display label.
2. Ordered structural child roles, composition order, branch/decision arms,
   traversal kind and callback placement, and Iterate step/control structure.
   This includes the evaluated local bodies even when the call graph is equal.
3. The number of runtime environment capture components for construction and
   iteration. This determines existing resource observations. Lexical origin,
   binder ordinal, capture proof/producer identity and capture contract identity
   are excluded. A change to capture count is not a provenance-only change.
4. Exact semantic shapes of Iterate's invariant capture components, evolving
   state and result, and exact semantic callable protocols at call/control
   boundaries, as required by the installed EA-3D finite-recurrence contract
   (section 10). Exact semantic object content is permitted; declaration identity,
   parameter/result usage annotations and callable usage-guarantee authority are
   not separate operational inputs. A change that alters the semantic protocol
   must be reflected in B where B carries that protocol.
5. Existing semantic effects, ordered failure/totality outcomes and resource
   observations derived from items 1-4 and B by the frozen rules. They are
   derived local inputs to later stages, not free caller assertions or an
   alternate channel for usage evidence. Their dependencies must be traced back
   to items 1-4, B and P, without an exact-source envelope seed.

PROPOSED: P is the already selected registry, node/summary/origin/endpoint and
completed-component schema families; the existing composition, effect,
failure-order, totality, control and endpoint rules; and the sealed
ExactOrMaximalUnknownV1 absence-of-explicit-claims profile. No new profile or
claim API is authorized. Unsupported policy/profile substitutions must reject;
they are not a lawful second semantic profile. Resource limits govern admission
and cleanup and cannot silently select an alternate semantic implementation.

PROPOSED: The following are excluded from local semantic O seeds, transitively:
candidate origin/provenance; callable usage guarantees and requirements;
parameter/result usage annotations; capture provenance/contracts; protocol-meet
evidence and mismatch normal forms; declaration and rule producer registries;
eligibility policy and blocker evidence; proof/evidence manifests; derived
validation/lookup indexes; readiness, resource-work counters and reconstruction
reports; terminal V4 correspondence/equivalence reports; exact-source witness,
source/behavior binding, source-owning stage envelope and final program identity.
The complete B identity and aggregate O identity are also excluded as local
parent seeds, although the aggregate O reconstruction envelope must bind B and
the complete ordered local products.

PROPOSED: Valid provenance-only sources must preserve B, all local O records and
their operational projections while changing X, S and final identities. Valid
changes to L must remain observable wherever the existing semantics distinguish
them; equal B alone does not permit erasing those inputs. A B change must update
the aggregate and affected dependency closure; disconnected/unaffected records
remain byte-identical. A source-owned outgoing edge does not seed the target
solely through an incoming lookup index. A schema change governs every record
in its scope, but this patch enables no schema change.

PROPOSED: The control inventory distinguishes (a) complete independently derived
Eligible source pairs, (b) typed operational algorithm fixtures which cannot
issue an Eligible candidate, (c) raw/canonically reminted negative controls, and
(d) deferred genuine guarantee variation. Category (c) is never promoted to (a).
X8 and X49b remain deferred only if the complete producer census and full
dependency review support D3; finding an enabled qualifying producer, or failure
to show separation, returns C9 before I3-E. Independent source/account reviews,
native replay and exact-final-stack reassessment remain required.

SOURCE: The independent operand catalog above is grounded in the installed
EA-1 primitive/local-semantics contract (lines 8-24, 36-78) and EA-3D control
contract (sections 1.4 and 10), in addition to CUT/D3. The initial specification
is retained as history/0226/ALLOWED_INPUTS.initial.md. The refinement removes the potentially
circular phrase "where the existing operational semantics inspect them" and
expressly excludes constant payloads under EA-1's context-free rule; an
implementation read cannot enlarge this catalog. It changes no compiler rule.
