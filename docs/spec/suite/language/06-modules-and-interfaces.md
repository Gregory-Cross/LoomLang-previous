# Modules and usable interfaces

The Loom Language and Semantic Model. This chapter explains retained module and use contracts. It selects no new module syntax, wire format or parameter capability, and adds no governing rule blocks.

## 1. Start with an ordinary library call

Imagine an Arithmetic module exporting a declaration named `double_plus_one`, and a client importing and calling that exact declaration with an argument meeting its arithmetic and operational requirements. Export, import and binding identify the definition called; a same-spelled local function is a different declaration. This is an illustrative module relationship, not new import grammar or evidence of current end-to-end separate compilation. The [baseline](../implementation-baseline.md) separately traces the retained fixture `fn{double_plus_one,{x},add{mul{x,2},1}}`; that trace does not supply module syntax or source execution evidence.

Three questions already differ: can the client bind/link the exported definition; does it have a validated reusable public contract; and, if it relies on a mathematical claim, is that claim admitted under its semantic/evidence policy? An ordinary code import alone answers neither of the latter questions.

### Importing code and importing mathematical authority differ

A library need not have an entry point. Its module identifies its declarations, imports and explicit export/visibility surface. Code imports make definitions available for binding/linking; semantic-knowledge imports make mathematical declarations available under their resolution contract. Importing code does not automatically grant theorem or model authority, and importing mathematical knowledge does not grant executable support (TARGET-MOD-001/002/003).

Those distinctions become concrete when a library hides how an exported function works. Suppose it exports `g`, whose body uses the exact F05 operation `M.p`, while `M` is a private implementation dependency. This is a prospective interface example, not newly admitted private-model source syntax.

| Question | In this example |
|---|---|
| What does g depend on? | Exact selected M.p, its interpretation/realization and the assumptions needed to justify g |
| Which names may clients refer to? | g and the explicitly exposed interface vocabulary; retaining M does not by itself export its name |
| Which models participate in client implicit selection? | Only the candidates admitted by the client's declared semantic-import/eligible-model policy |
| What may a caller rely on? | The exported contract, justified under its exact applicable context and trust policy |

These are overlapping concerns, not necessarily four disjoint physical stores. The compiler must preserve their roles even if implementation bytes are shared.

## 2. A fixed dependency stays fixed

`EX-EXPORTED-CONTEXT` continues the Functions example. The library body is `g(x)=M.p(x)`, conditionally justified for `x=False`. A client also has an operation spelled `p`. Proving `x=False` does not change which operation the library body denotes. Rebinding it to the client's `p` loses the checked relationship; same spelling or Bool carrier cannot replace exact selection (LANG-FOUND-004; COMP-FOUND-002; `generic` G-02/G-04).

A genuinely different interface might expose an explicit mathematical parameter `q`. That alternative requires an admitted parameter/instantiation contract and its exact interpretation, realization and use checks. It is not ambient rebinding. The selected F01–F05 presentation does not admit TheoryParameter or universe parameters; the bounded generic handoff does not itself supply general operation/model-parameter source syntax. This alternative stays unresolved, not implicitly selected by this chapter.

## 3. A retained private model is not a new client candidate

`EX-MODULE-VISIBILITY` uses a separate selection control. Suppose the client's exact scoped policy makes BoolOr the unique eligible model for a request. A code-imported library retains BoolAnd only as private validation material, with no semantic import or registration making it eligible for that client request. Mere retention does not create ambiguity; it supplies no second eligible candidate.

Contrast a separately valid semantic-import/selection arrangement that actually makes both BoolAnd and BoolOr eligible for that same request and capability. Then implicit selection is ambiguous and must not choose by registration order. The difference is the admitted eligible set, not whether one package physically contains another model. The local-only route need not use global MasterGraph lookup (TARGET-ALG-003; `algebra` LA-07/LA-08).

This does not make semantic imports harmless or every code import globally irrelevant. A changed explicit import, exported binding or eligible-model contract can affect the program. The narrow point is that validation dependency retention alone is not client registration.

## 4. Can the client establish the public precondition?

For fixed F05, consider these two prospective interfaces. Both keep the implementation's exact private dependency; neither is justified simply by being printed in a package.

| Interface | What the client receives | Can it justify the advertised use? |
|---|---|---|
| A | Public Bool argument x; required condition `x=False`; mathematical result relation `result=True`; separately stated outcome, failure, effect and usage contract | Under an admitted library-to-interface justification and valid public proof of `x=False`, this particular domain premise is usable without selecting or unfolding M |
| B | Required condition `DomainOfPrivateOperation(M.p,x)`, but neither its predicate nor an admitted establishment route is exposed | The client has no supplied route to establish that premise; internal dependency completeness alone does not authorize the call |

`EX-MODULE-PUBLIC-CONTRACT` compares these uses. Interface B's missing route does not prove the predicate false or the library mathematically invalid. It prevents the advertised client use from obtaining the required justification. A different client with separately admitted authority would be a different case. Interface A is conditional on validation of the correspondence to M.p; the public sentence alone is not evidence. Its mathematical result relation concerns defined results, while a success-only runtime fact applies only when the admitted realization and outcome contract supply a normal result.

### A usable sentence can still be wrong

`EX-MODULE-FALSE-PROJECTION` fixes `g(x)=M.p(x)`, exact F05 domain `{False}`, with `p(False)=True`. Its records, private interpretation, realization and context are well formed and applicable. The proposed public sentences are well formed; their validity is deliberately **not** a shared prerequisite. Fix all other obligations and check these particular mathematical claims:

| Proposed public mathematical claim | Decisive mathematical check |
|---|---|
| Requires x=False; defined result=True | The input condition implies the private domain; the private defined result satisfies the public result relation |
| Accepts every Bool, without changing g or adding a wrapper | Refuted: True is public-admissible but outside this fixed private operation's domain |
| Requires x=False; defined result=False | Refuted: the admitted input False has private mathematical result True |

**Input check.** Satisfying the public condition must establish membership in the private operation’s domain.

**Mathematical output check.** The private operation’s defined result must satisfy the public result relation.

These are checks of mathematical projection. They establish neither termination nor an implemented general mechanism for hiding private details. In F05, the graph itself refutes the proposed mathematical relation `result=False`.

**Execution is a separate claim.** To refute “if execution returns normally, its result is False” using an actual normal-return case, the argument also needs the admitted realization and outcome contract to establish that normal return. Mathematical definedness alone does not supply an execution trace.

A false projection differs from a correct-but-unusable predicate in interface B, and from a correct usable interface whose actual caller has not met `x=False`. An actual True argument is a known violation; an unfinished justification alone is not. Wider underlying machine behavior does not change fixed mathematical g: exposing it requires a separately declared and justified operation or wrapper.

For more complex interfaces, possible designs include exposing an abstract predicate with an admitted proof route, publishing a justified claim in public vocabulary, or requiring an explicitly admitted parameter. None is chosen universally here. Not every private dependency can necessarily be hidden behind a simple predicate.

## 5. Hiding a name does not discharge an assumption

Suppose a public guarantee was proved under some private assumption. Omitting the assumption's name from the displayed result does not establish that result unconditionally. The interface's justification must retain the required context or validly discharge/transport it; transitive assumptions remain subject to the applicable policy (`kernel_base` SEM-EVIDENCE-ASSUMPTIONS-001; `generic` G-01).

The [transition account](../transition-map.md) records the unused-binder counterexample for a later Generics/theories treatment. Its lesson applies here: deleting a context binder can strengthen a statement even if the conclusion never mentions that binder. Visibility hiding, runtime proof erasure and changing the context of a theorem are different operations.

Nor must every ordinary caller necessarily inspect every private body and proof. A separately admitted, validated interface projection can support exactly the uses its contract covers. A body-inspecting optimizer may need a different view. The [compiler companion](../compiler/06-validating-module-interfaces.md) names the checks and unresolved allocation, without defaulting either to opaque trust or whole-implementation reproving at each call.

## 6. Export the complete outcome, including cleanup

`EX-MODULE-FAILURE-CONTRACT` uses the [Effects chapter's complete trace](05-effects-failure-and-continuations.md), not a second implementation. The private invocation contract is valid. On its reached post-entry overflow path, body event A precedes completed authorized close(R), event C and S=True, all before the named failure return F to caller handler H. No replacement R is returned. The public projection under test is not assumed valid.

| Proposed claim at F | Check against that reached outcome |
|---|---|
| On this post-entry overflow, R is discharged and no replacement is supplied | Agrees with the complete private outcome; importing and using it still need admitted projection authority |
| Original R survives every overflow | Refuted by this post-entry path, despite its sharing a status with pre-entry failure |

If an interface includes the pre-entry path, it must account for that path's still-owned obligation: it cannot promise universal discharge either. The common handler's retry/fallback checks use these outcome-specific permissions, not permission supplied by a status label.

A public condition about S at F must hold after the invocation's required cleanup; the body's earlier S=False fact is insufficient. A normal-result implication such as `result=True` is only a successful-outcome assertion. It specifies neither return existence nor termination, recoverable failures, traces or resource outcomes. Separating mathematical definedness from failure does not make those operational contracts optional.

**Proposed interface check.** `EX-OPAQUE-CONTINUATION` asks whether this proposed interface can support its promised continuation.

**What the caller receives.** A pre-entry overflow and the reached post-entry overflow both expose only status F. The caller has no other way to distinguish them: no usable state test, result carrying permission or preserved distinction between continuations.

**The two states.** On the pre-entry path, R and its linear obligation remain. On the post-entry path, R has been discharged and no replacement exists.

**The handler’s promise.** It must settle any remaining obligation and return normally. Always retrying or closing R fails on the discharged path. Always ignoring R and returning fails on the still-owned path. Continuing forever or terminating the process does not meet the promised return.

Knowing both possibilities exist does not give the handler a usable way to distinguish them at runtime. The compiler’s private knowledge alone cannot supply that distinction.

Several designs remain possible: normalize both paths to one public ownership state before F; expose an admitted outcome-associated value or permission; preserve distinct continuations or hidden control information under a checked ABI contract; or reject the proposed recovery capability. The example chooses none of them and does not imply a universal status or `Result` encoding. The [public-outcome research decision](../../../adr/003-public-outcome-information.md) records the architectural question; its existence does not adopt a semantic change or authorize implementation.

A proof explaining why one of these paths is safe may erase without runtime representation. A branch discriminator, resource-state value or control distinction needed to enact the promised continuation is computational information, not a proof object merely because static evidence justified preserving it. Erasure therefore cannot make an otherwise unusable opaque continuation usable.

## 7. Reusing a contract is not replacing an implementation equivalently

`EX-MODULE-CONTRACT-REUSE` fixes a deliberately weak validated public contract: a call completes successfully, returns an element of `{0,1}`, and has no relevant effects or resource obligations. Its dependencies and trust requirements are met. Fixed implementation I0 always returns 0; fixed I1 always returns 1. Both satisfy that contract, but a client simply returning the result distinguishes them.

| Proposed conclusion | What the premises support |
|---|---|
| Admit I1 as a deliberately selected new version satisfying the public contract | Its stated contract obligations can be met; version admission and compatibility still follow their own policy |
| Reuse a client proof depending only on that exact validated contract | Conditional on an admitted mechanism checking its source-to-contract binding, dependencies, trust, precision and consumer scope |
| Replace I0 by I1 as an equivalence-preserving transformation | Not justified: returned 0 versus 1 is distinguishable under this observation contract |

Weak specification does not make either fixed implementation nondeterministic. An ordinary caller may use the unchanged validated public contract; an optimizer that inspected or inlined I0 relies on body facts that public-contract equality does not preserve. This example does not establish actual reuse authority while the concrete mechanism remains unresolved. No automatic module swapping, binary compatibility or cache permission follows (TARGET-REUSE-003; TARGET-CHECK-008).

Next: [Validating module interfaces](../compiler/06-validating-module-interfaces.md)
