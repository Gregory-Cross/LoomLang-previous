# Establishing callable authority

The Loom Compiler and Execution Contract. Explanatory chapter; exact assembly membership is recorded in the manifests.

The [language chapter](../language/03-functions-scope-and-callables.md) distinguished declarations, bound references, specializations, closure construction, call sites and invocations. A compiler needs those distinctions for a practical reason: a fact established about one subject cannot silently authorize another.

This is an explanatory reading of retained contracts, with no new governing rule blocks. Observable language behavior stays owned in the Language volume and its retained sources; compiler contracts own the checks and preservation obligations. The logical sequence below does not prescribe one physical pass, allocation or Rust wrapper per row, and is not a report that the current compiler completes the sequence.

## 1. Follow one callable across the boundaries

For `double_plus_one`, parsing preserves the declaration and complete body. Binding establishes the parameter and operation references. The semantic route then establishes the concrete identities and role-specific signatures needed to describe execution. None of these facts alone says every actual invocation is permitted.

For the abstract `make_adder(k)` example, the route must additionally keep the nested body associated with the right capture mapping. Discovering a callable helper is not evidence that every use refers to the same construction, and finding a construction does not mean its nested body has executed.

Read each major boundary in four parts:

| Boundary | Input authority | Check and authority gained | Still not established by this boundary alone |
|---|---|---|---|
| Binding | Complete source form under the chosen source contract | Resolve scoped executable occurrences to exact declarations | Concrete executable signatures, totality, effect/usage permission or layout |
| Semantic concretion and erasure | Bound structural program plus enabled substitutions, selections and evidence obligations | Establish concrete semantic choices; retain exact use authorization while removing static runtime proof values | A mere selected shape is not a validated signature, complete callable topology or actual usage fulfillment |
| Semantic signature derivation | Evidence-erased concrete MonoCat | Validate definition-reachable positions under their exact role-specific signatures or explicit semantic environment schemas, including required helper/callable associations | Ordered effects, fulfilled usage or target layout |
| CallableMaterialization | Sealed validated semantic predecessor | Establish complete callable topology, declaration/protocol relations, construction facts, occurrence candidates and requirements under the admitted contract | Proof that actual uses fulfill those requirements; physical layout; transformed-program correspondence |
| EffectAudit | Callable-materialized semantic program and the selected operational policy | Validate ordered effect, failure/totality and resource authority with its declared analysis guarantees | Usage fulfillment, optimization permission or backend acceptance |
| UsageLinearityAudit | Effect-audited semantic program | Validate actual duplication/discard, consume/borrow, captures, branches and other applicable usage obligations | Target-bound authorization, representation, physical ownership or legal executable artifact |

These rows summarize COMP-FOUND-001/002/003 and COMP-OP-008, with `TARGET-PIPE-001` through `009`. Full retained clauses govern each row; the table is not an alternative conformance checklist. Ordinary closures and indirect calls retain their required profiles even where runtime model dictionaries are not enabled.

### Follow the selected F05 use through erasure

Use the selected Foundation-1-R1 F05 interpretation, not a hypothetical integer model. Its exact operation is `M.p`, its interpreted carrier is Bool, its complete graph contains only `False ↦ True`, and its exact domain is `{False}`. The complete model and both directions of domain correspondence are inputs to this story, not conclusions obtained from one successful test.

LA-09 permits a constant-True implementation as a realization on that domain, subject to independent checking of its exact source/primitive behavior and relevant operational obligations. “Full-domain realization” here covers all of `{False}`; it does not authorize source application on `True`, even if the implementation can return a value there. The named semantic fixtures are not a generic code-to-table bridge or evidence that production realization checking is implemented.

Consider the proposed use `M.p(False)`. The following field sketches explain selected relationships, not new mandated artifact types. Each row says what a successful boundary would establish; this is not a run of the present compiler.

| Point | Available here | Checked here | Carried forward | Not yet established |
|---|---|---|---|---|
| Selected mathematical subject | Exact F05 presentation/model, interpreted sort, graph `False ↦ True`, domain `{False}` and complete admitted certification | Current certification and exact selection/context applicability | Exact `M.p`, its interpretation, domain and selected policy | Executable realization and this call's permission |
| Executable realization | That subject plus exact constant-True source/primitive candidate and its independently admitted checking contract | Correspondence on the whole domain `{False}`; required termination, effect, failure, resource and usage facts—not merely output agreement | Exact checked implementation-to-`M.p` relationship and applicable operational requirements | Authorization of arbitrary Bool inputs or whole-program usage fulfillment |
| This use before erasure | Actual argument `False`, exact source-use identity, model/branch scope and relevant-state bindings | `False = False` establishes this domain predicate under the admitted method; alternatively, an expressly admitted conditional use checks its exact transfer | Use → `M.p` → realization; argument, established domain or checked transfer, specialization, context and policy | Complete later callable topology and joint fulfillment by all uses |
| Evidence-free boundary | The selected program and compiler-only authorization covering its local uses | Independent coverage/consistency validation and absence of residual static runtime proof nodes | The same exact semantic selections and checkable use requirements, without runtime proof representation | The separate later effects/usage/ownership audits |
| Later operational and usage audits | Validated evidence-free program and its signature/callable predecessors | Complete ordered operational relationships and actual path-specific fulfillment of retained requirements | Audited semantic obligations for target/representation/ownership consumers | A legal backend artifact or permission for an unchecked transformation |

For a conditional body `g(x)=M.p(x)`, replace the literal argument row with the exact checked relationship under `x=False`; its caller still establishes or validly transfers that premise. `p(True)` violates the domain. A use attempt with neither permission nor a completed negative determination is unestablished; a completed check of the universal Bool-input claim can refute it. These are different requested statements, not outcomes chosen by whether the argument is symbolic. Realization and exact-use authorization retain COMP-OP-005 and COMP-OP-006 as separate owners.

**Which early checking responsibilities are still unassigned?** For the selected F01–F05 local-algebra/generic handoff, three questions remain: Which early component supplies each claim required by G-01 and LA-10? What does its independent validator check? Which exact requirements does it carry forward for later fulfillment?

The retained contracts state the obligations, but do not completely assign these producer and validator responsibilities. A required early claim cannot be postponed merely by calling it a later audit when no early producer supplies it. In the other direction, preparing the input for a later audit cannot assume that audit has already succeeded. The table points out this missing contract; it does not fill it in.

The [selected-F05 allocation decision](../../../adr/002-selected-f05-erasure-allocation.md) compares three options: a reusable conditional realization contract plus retained exact-use requirements and later fulfillment, moving more checking earlier, or deliberately moving the erasure boundary. All remain unselected. The first is a leading candidate, not proof that G-01 is satisfied. Its worked claim table names the still-missing producer and independent validator for each early claim; a negative with an unfulfilled residual premise cannot publish a stronger successor. One semantic subject may carry separately checked claims without being redescribed in a series of new “validated” objects.

Checked addition remains a useful **separate contrast**: an admitted `I64AddChecked(MAX,1)` reports overflow and no normal result under its primitive/status contract. That permitted operational failure differs from an unauthorized mathematical `M.p(True)`. Admitting an I64 interpretation/realization bridge is a separate extension unless another exact governing contract selects it; it is not a prerequisite introduced for the selected F05 handoff. See the [transition account](../transition-map.md) for these two distinct work items.

Owners: `algebra` LA-05/LA-08/LA-09/LA-10; `generic` G-01/G-02/G-04; COMP-OP-005/006; `TARGET-PIPE-004` through `009`; checked-addition contrast: `primitive` §§2–3. No new evidence method, dictionary, runtime domain test, early certificate or phase bypass is introduced.

## 2. Declaration requirements are not construction facts

**Requirements.** A callable protocol can describe invocation multiplicity, environment consumption, result lifetime and escape requirements. These are requirements, not facts already proved about every construction or use.

**Construction facts.** A particular construction supplies facts about captures, their semantic paths, correlated roots and lifetimes.

**Compatibility at this occurrence.** The question is whether this occurrence's actual candidate constructions satisfy the interface at this use.

**Actual fulfillment.** UsageLinearity separately checks whether the program really honors those requirements.

```text
declaration / protocol requirements
                 +
construction-local capture and lifetime facts
                 ↓
occurrence-local candidate compatibility and requirements
                 ↓
audited fulfillment by actual uses
```

This is a dependency picture, not a new inference calculus. A signature such as `I64 → I64` supplies none of the omitted lifetime premises. A physical environment pointer cannot replace them either.

For `make_adder(2)` and `make_adder(5)`, sharing the body helper does not justify copying one construction's capture contract to the other. Conversely, different physical callable classes are not automatically incompatible: the retained contract defines compatibility as a relation between facts and requirements, not a guessed ranking of `Static`, `NoCaptures` and `Captured`.

Suppose a call may select either of two closures. One permits repeated invocation; the other's interface consumes its environment when invoked. Looking only at the first closure cannot establish that this call-site interface is repeatable.

The admitted closed-candidate contract specifies how to combine the two sets of requirements. It calls that operation a *meet*. Use the meaning given by that contract: it is not permission to choose the easier candidate or to invent a general ranking of capabilities. Both candidates' contributions remain. The contract determines the compatible interface, or determines that they are incompatible.

Argument facts can also be correlated with candidates. `EX-INDIRECT-CORRELATION` assumes hypothetical already-admitted interfaces `f0` requiring argument `0` and `f1` requiring argument `1`:

| Branch | Selected callable | Argument |
|---|---|---|
| `b` true | `f0` | `0` |
| `b` false | `f1` | `1` |

The actual pairs are `(f0,0)` and `(f1,1)`. A sufficiently precise admitted analysis can preserve those branch/candidate/argument relations and establish the required uses, subject to remaining protocol and audit requirements. A coarser sound abstraction may contain all four cross-pairs and fail to establish admission. A spurious `(f0,1)` in that abstraction is not evidence of an actual invalid execution.

Now change the program so the true branch selects `f0` with argument `1` and the false branch selects `f1` with argument `0`. **Given:** the declarations, individual realization and earlier formation conditions are valid; `b = True` is a feasible input and its evaluation reaches the named call without an earlier failure. **Derived:** that witnessed call supplies `1` where the selected interface requires `0`. The mismatch is established at actual-use checking, not merely a precision problem. This is a semantic counterexample witness for the proposed program, not a claimed execution by the current compiler of an unauthorized call.

Thus the cluster has three controls: correct pairs with sufficient precision, correct pairs with an inconclusive coarse abstraction, and an actually violating pair on a feasible path. If reachability were not supplied, the last conclusion would be only “this local use violates the interface if reached.” Syntactic presence alone would not exhibit a program execution.

Both candidates remain. Better correlation is not permission to delete one, redefine the protocol meet as a domain-predicate operation, or silently install a path-sensitive analyzer. Candidate-protocol combination and exact call-domain transfer retain their distinct contracts. A more precise producer/refinement method needs its own approved soundness and applicability contract. This explains `TARGET-FN-002`, `TARGET-PIPE-007`, `TARGET-REFINE-001` and COMP-OP-006.

An open dependency is not an empty closed set; it retains the separately admitted conservative contract and authority that runtime candidates conform.

`EX-CALLABLE-AUTHORITY` isolates these negatives with valid earlier inputs assumed. Neither is a report about the present implementation. Owners: LANG-FOUND-005; `TARGET-FN-002`, `TARGET-PIPE-007/009`.

### Check the continuation, not just each interface

In `EX-JOINT-USAGE`, A and B each have a valid conditional contract requiring exclusive ownership of the supplied root. Their separate validity is the input, not a successful joint UsageLinearity audit. If the first specified invocation consumes the only permission for `R`, the second cannot reuse it without an admitted recovery, transfer, duplication or split. With separate available roots and permissions, this particular conflict is absent. The mathematical proofs have not become false; the program cannot jointly instantiate their resource premises in the first sequence.

`EX-CALLABLE-FAILURE` asks the same question on a failure edge. For `cMax(1)`, the primitive contract settles overflow and normal-result nonpublication. It does not settle whether a particular environment protocol transferred ownership before the failure. The semantic failure contract must determine which obligations remain, are discharged or appear in an explicit recovery state. UsageLinearity checks each reachable normal and recoverable path; later ownership elaboration and LIR ownership validation establish the corresponding cleanup and exact-once physical actions.

The [Effects and failure companion](05-preserving-effects-and-continuations.md) now follows the retained fold transfer contract, distinct failure origins and compatible path-dependent joins. It separates result/status behavior, semantic permission after the outcome and checked physical cleanup. The missing selected early-erasure allocation above remains missing even after those later obligations are explained.

## 3. A specialization is not an invocation receipt

The generic handoff defines semantic specialization from declaration identity and canonical meaning-changing substitutions/selections. Alternative valid evidence, receipt timing, physical layout and ordinary invocation arguments are not automatically part of that mathematical content.

The authorization for a use is more local. It binds the specialization to the actual model/operation, semantic arguments, domain obligation, policy, branch/model scope and relevant state validity. A fact about invocation `C#1` cannot authorize `C#2` just because both came from one source occurrence. Nor does erasing a static proof's runtime representation erase its compiler-side applicability obligations.

This separation permits shared semantic content without granting universal use permission. It also prevents an unsound shortcut: baking a branch assumption into specialized code while omitting its meaning-changing contribution from identity. A literal I64 argument to an ordinary call is not a static specialization parameter merely because a compiler can see it.

Erased justification and retained computation have different roles. A proof that an outcome-specific continuation is safe need not become a runtime theorem object. A discriminator, resource-state value or control-flow distinction needed to choose that continuation can still be computationally necessary. The [opaque-interface probe](06-validating-module-interfaces.md) asks whether a caller actually receives or retains enough information to meet its promised usage contract. Compiler knowledge that two states are possible is not itself a runtime choice between them. No dictionary, universal recovery type or status extension is selected by this distinction.

The canonical encoding and production reachability of future generic specialization remain with their owning contracts. This chapter introduces no new identity version or production constructor. Owners: COMP-FOUND-003 and COMP-OP-005/006; `TARGET-GEN-004`, `TARGET-PIPE-004/005`; `generic` G-01/G-02/G-04.

An exported conditional body preserves this same separation. [Validating module interfaces](06-validating-module-interfaces.md) distinguishes the library's fixed `M.p`, its private validation dependencies, client resolution scope and public use justification. No module format or general model-parameter capability follows from specialization identity alone.

## 4. Say which direction an analysis guarantee supports

Before the dedicated Effects chapter, it helps to make “conservative” precise. The following vocabulary is explanatory mathematics for a named statement, universe, context and interpretation. It does not add a universal `AnalysisGuarantee` enum or require every analysis to implement every listed guarantee.

Let `R` be the actual set of possibilities for the property being advertised, and `S` the reported set. The contract must say whether these are concrete behaviors, abstract facts or another defined relation; they are not interchangeable universes.

| Guarantee | Relation and justified reading | Unjustified shortcut |
|---|---|---|
| Exact | `S = R` for the specified object | Treating exact abstract reconstruction as perfect concrete reachability |
| May / upper bound | `R ⊆ S`; absence from `S` excludes membership in `R` under this guarantee | Presence in `S` proves that the event occurs |
| Must / lower bound | `S ⊆ R`; membership in `S` establishes membership in `R` under this guarantee | Absence from `S` proves impossibility |

For a “*must occur*” analysis, `R` must be the set of facts guaranteed over the specified executions. A reported lower bound `S` then contains only facts in that guaranteed set.

If `R` instead contains **possible** events, a lower bound on `R` establishes only that its events are possible. It does not establish that they occur in every execution. Likewise, a fact about a prefix ending in failure does not automatically apply to a path that returns successfully.

For a sound may-failure summary, excluding `overflow` can prove absence of that failure within the statement's exact scope; including `overflow` does not prove any particular invocation fails. If a valid must-fact summary establishes an occurrence on every execution in its scoped class, that is stronger than inclusion in a may-set. Empty execution classes and path feasibility need their contract's interpretation, not an informal vacuous conclusion.

Keep three independent questions visible:

| Question | Distinctions |
|---|---|
| Which statement? | Unconditional claim, or a claim under an explicit admitted precondition |
| Which guarantee strength? | Exact characterization, sound upper bound, sound lower bound |
| Was it established? | Established, not established, interrupted |

An exact conditional answer can be completely established. A conservative unconditional answer can also be completely established under its advertised guarantee. Neither should be grouped with failure to establish an answer. What remains missing at a later use may be that use's premise, not the conditional theorem itself.

In `EX-CONDITIONAL-REUSE`, the compiler checks the body for an arbitrary argument satisfying the admitted precondition. Each calling context establishes or validly transfers it. Repeated execution need not repeat that proof; it must remain an instance of the relationship already checked. Common call-site identity alone supplies no such relation.

`EX-ANALYSIS-POLARITY` retains the incomplete-attempt negative: no answer is established, and an empty set or false result cannot be invented. A consumer requiring exactness cannot silently accept an upper bound, while a contract admitting an approximation need not demand exactness. Ordered operational structure remains authoritative; a summary cannot replace branch, invocation or failure order.

Owners: COMP-OP-008 and LANG-OP-009/010; `TARGET-PIPE-007/008`, `TARGET-CHECK-005/006/007`. These contracts require honest precision and consumption; the set notation explains those requirements rather than selecting a new analysis algorithm.

## 5. Preserve meaning without preserving every physical instruction

The [preservation chapter](02-preserving-evaluation.md) now starts its successful-transform examples with constant folding, then considers removal of unobservable strict work. Both need a complete statement and independently checked correspondence, in addition to valid candidates.

Source semantics specifies required behavior and order, not one mandatory runtime instruction for each source token. This is not an exception to strict evaluation: an implementation omitting physical work must still implement that evaluation's required observations under its complete contract. Allocation failure, finalizers, divergence, usage and other relevant observations cannot be discarded just by calling the computation “pure.”

For callables this distinction matters twice. Constructing a nested callable does not execute its body, and optimizing that body does not waive captures, occurrence relations or actual-use obligations.

`EX-CONSTRUCTION-FREQUENCY` makes a shape-preserving change that need not preserve behavior. Assume the selected construction and repeated-invocation contracts admit both sketches:

```text
A: let c = build_callable()
   return callable x ↦ c(x)

B: return callable x ↦ build_callable()(x)
```

| Uses of the returned wrapper | Executions of build_callable in A | Executions in B |
|---|---|---|
| Never invoked, after successful outer construction | Once, before returning the wrapper | None |
| Invoked twice, both evaluations reaching the inner construction in B | Once | Twice |

The counts refer to `build_callable`, not all possible wrapper-construction work. In A, its declared failure can prevent the wrapper from being returned. In B, the corresponding failure can occur during invocation instead. Relevant construction observations, capture lifetime and consumption obligations can also differ. Moving work into a callable body may delay, repeat or eliminate its evaluation; equal input/output shape is not an operational correspondence proof. This follows strict let semantics and construction-versus-body execution (`TARGET-SEM-008`, `TARGET-PIPE-007`, `TARGET-CHECK-008`), without resolving global callee/argument order.

## 6. What this lesson does and does not establish

The lesson explains why a valid declaration, a correct binding, a shape-compatible callable and a permitted invocation are different achievements. It neither makes every possible callable mandatory in every profile nor excuses missing positive support where the retained profile requires it.

The unchanged [implementation baseline](../implementation-baseline.md) records its source-bound observations and review state, including the production stop at `UsageLinearityAuditUnavailable`. Its private V5 work is not a route around that stop. No callable, effect or usage implementation was built or exercised for this chapter.

Continue to [Establishing operation authority](07-establishing-operation-authority.md) for the separate certification, realization and actual-domain obligations. The open application-order and follow-on interface questions remain in the [transition account](../transition-map.md), not hidden inside the callable table.

Next: [Algebraic Value Spaces, constructors, and matching](../language/04-avs-constructors-and-matching.md)
