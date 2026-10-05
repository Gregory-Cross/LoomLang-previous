# Validating module interfaces

The Loom Compiler and Execution Contract. Companion to [Modules and usable interfaces](../language/06-modules-and-interfaces.md). These are explanatory obligations and open contract questions, not a new interface artifact schema or a report of implemented separate compilation.

## 1. Preserve the selected body while resolving the client

For the Language chapter's ordinary Arithmetic export, follow the client's `double_plus_one` import to its exact declaration. Successful binding/linking, validation of a reusable callable interface, and admission of a mathematical claim are different boundaries. No new grammar or present separate-compilation capability follows from this reading example.

Binding resolves occurrences to exact declaration identities; downstream phases cannot rediscover them by display name. Deterministic linking resolves the complete dependency plan, remaps graph references exhaustively and atomically, and rejects invalid bindings under its diagnostics (COMP-FOUND-002; TARGET-PIPE-002; TARGET-MOD-004).

For `g(x)=M.p(x)`, client binding of an unrelated `p` is a separate occurrence. Retaining the library implementation's M.p prevents silent reinterpretation. At the same time, the module's export/visibility surface and semantic-import policy determine what is exposed or eligible in the client. A dependency list useful to validate g is not automatically a list of models to insert into the client's implicit selection scope.

In `EX-MODULE-VISIBILITY`, check the exact requested capability and eligible set. If only BoolOr is eligible, private BoolAnd validation material supplies no second candidate. If a separate admitted semantic import makes both eligible, unique implicit selection fails. This preserves the retained distinction rather than prescribing a new module resolution implementation (TARGET-MOD-001/003; TARGET-ALG-003).

## 2. Trace a usable public contract

Use the F05 public mathematical relation `requires x=False; result=True`. To export an executable interface, its realization and remaining operational and usage commitments must also be supplied and checked. The mathematical implication alone does not establish a normal return. The explanatory trace is:

**Private implementation.** Start from exact bound g and M.p, complete interpretation, applicable realization and context. Check those private obligations and retain their dependencies and assumptions. This does not establish an arbitrary public claim.

**Proposed public projection.** Check the public condition against the private domain, and the interpretation's defined results against the public mathematical result relation. For an executable outcome claim, additionally check the admitted realization and outcome contract at the exported boundary. Carry a checkable binding for the exact admitted projection and its dependencies. Projection validity is the question, not a premise; no universal hiding method is established.

**Import.** Check identities, trust, complete dependencies, visibility and requested precision under the explicit export/import policy. Carry the public callable contract without accidentally registering private models. The actual client's call premises remain unproved.

**Call.** Check the exact argument's `x=False`, applicable context/state, and remaining invocation/usage obligations. Carry authority for that use, with result guarantees only on success. This establishes neither other calls nor body-inspecting optimization.

This trace is conditional on a separately admitted projection mechanism; it does not manufacture one. Interface B in `EX-MODULE-PUBLIC-CONTRACT` fails the supplied client-justification step: the private-domain condition is inaccessible and no admitted route establishes it. A package can retain every private dependency and still not give that client a usable interface.

In `EX-MODULE-FALSE-PROJECTION`, well-formed private F05 inputs are shared, but public projection validity is excluded from the premises. `x=False; mathematical result=True` meets the mathematical implications. The all-Bool input claim fails on True; `x=False; mathematical result=False` fails against defined private result True. These are false mathematical projections, not inability to establish an inaccessible premise. This check concerns the interpretation's defined results. A corresponding execution counterexample additionally requires the admitted realization and outcome contract to establish the normal return used by that argument. Off-domain machine behavior cannot validate either mathematical projection.

## 3. Independent validation need not mean repeated whole-body reconstruction

TARGET-CHECK-001/002/003 binds a statement, complete relevant inputs, result, evidence and transitive trust/assumptions to its checking contract. A hash or an opaque blob labeled “validated” is not enough. The producer cannot pick an incomplete dependency universe to make its projection true; its own claimed answer cannot be the independent validator's oracle. A direct validator remains possible under its exact contract without inventing a redundant certificate object.

**Consumer’s view.** `TARGET-REUSE-003` allows a consumer to declare the exact validated projection it uses.

**Checks before reuse.** Reuse still checks the binding between the source and that projection, the exact applicable content, complete dependencies, current trust and expected precision.

**Scope of those checks.** This does not unconditionally require proving every private implementation detail again for every ordinary call. A consumer using a signature and an optimizer inspecting the body depend on different information. If an answer depends on the body, equal signatures alone do not authorize reusing it.

For a future module interface, the owning contract must identify what is sealed, which private material the validator can inspect, what the importer independently checks, and which public facts an ordinary caller may use. No proof-data hiding convention can silently remove required assumptions or merge evidence identity with the selected operation's meaning (`generic` G-01/G-02/G-04).

`EX-MODULE-CONTRACT-REUSE` makes the consumer distinction concrete. I0 always returns 0 and I1 always returns 1; each satisfies the stipulated terminating, effect/resource-free public contract with result in {0,1}. A client proof using only that contract may be reusable after applicable validation. An inlining or body-inspecting consumer depends on different content; public-contract equality alone cannot authorize reuse of its old answer. Deliberate version admission, proof reuse and equivalence-preserving replacement are different claims. A client returning the result distinguishes I0 and I1, refuting the last claim under that observation contract without universally prohibiting the first two. The weak contract does not make either implementation nondeterministic. Actual reuse authority remains unestablished without its admitted mechanism and checks.

### Include failure and cleanup in the projected boundary

For `EX-MODULE-FAILURE-CONTRACT`, use the completed failure edge F from [Preserving effects](05-preserving-effects-and-continuations.md). Available private facts include the entered body's A, overflow and completing authorized close that emits C, discharges R without replacement and establishes S=True. Compare the complete outcome with the public promise. “R discharged on this post-entry outcome” agrees; “original R survives every overflow” is refuted. Body-local S=False cannot justify public S=False at F. The validator may not assume projection validity, cleanup correspondence or the subsequent handler use in order to establish them.

A public normal-result implication is not a contract for failing or nonreturning executions. Check effect/failure/totality/resource dimensions at their exact boundaries, then check the handler against the carried permissions. Equal status is insufficient for either task (TARGET-PIPE-008/009; TARGET-EFFECT-009; TARGET-CHECK-008).

## 4. An opaque caller needs a usable continuation, not just a true private fact

The prospective, unadmitted `EX-OPAQUE-CONTINUATION` and its four remedies are owned by [Language Modules §6](../language/06-modules-and-interfaces.md). Here the compiler-local obligation is to validate every feasible private-outcome-to-public-state mapping and the promised handler's usable permissions. Knowing both possibilities is not a runtime choice; divergence or process termination does not implement promised normal return. This counterexample rejects the unsupported recovery promise, not every opaque interface.

Erasing static proof does not authorize erasing a discriminator needed to enact that promise. A weaker public observation cannot discard a distinction needed by the public continuation itself. Apply the [preservation owner, §4](02-preserving-evaluation.md) for observation-projection reuse. The [public-outcome ADR](../../../adr/003-public-outcome-information.md) remains ResearchOnly/Open and selects no interface, ABI, `Result` conversion or implementation.

## 5. The missing contract is bounded

**Existing obligations.** Retained rules already require fixed identities, explicit visibility, semantic selection under its policy, complete justification and exact use.

**Open responsibilities.** For this prospective interface, the concrete producer/validator allocation remains unresolved: which components supply the required information and which validate it. That allocation covers five areas:

- Public vocabulary for predicates and claims.
- Private-to-public correspondence, with all required assumptions accounted for.
- The view admitted for validation and the checks performed by the importer.
- The exact mechanism that prevents eligibility from extending beyond its permitted scope.
- Versioning and invalidation behavior for separate compilation.

General operation/model parameters still require their own source contract.

These decisions are not resolved by the explanatory traces, a wire format, a cache hit or a broader MG/SSG/PSG design. The [selected F05 early-erasure allocation](03-establishing-callable-authority.md) is another explicitly bounded handoff question; an I64 model bridge is not its prerequisite. The [transition account](../transition-map.md) keeps these open decisions without creating a new gate or granting implementation permission. Compiler source, current production stopping point and the implementation baseline are unchanged.

Next: [Operations, definedness, evidence, and failure](../language/07-operations-definedness-and-failure.md)
