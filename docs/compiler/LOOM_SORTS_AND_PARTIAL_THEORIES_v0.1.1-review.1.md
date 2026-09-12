# Loom Sorts, Partial Operations, and Checked Theory Interpretation

**Version:** 0.1.1-review.1
**Date:** 2026-09-07
**Status:** FINALIZED REVIEW CANDIDATE — leading semantics for design validation; soundness, adoption and implementation authority remain unestablished
**Reference target:** Loom Language and Compiler Target Specification v0.4.0-draft.5, reviewed maintenance postimage
**Reference target SHA-256:** `8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b`
**Proposed owning area:** W2-ID / W2-ALG, with W2-GEN integration and separately gated later consumers
**Coordinated review target:** `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md`
**Coordinated review roadmap:** `docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md`
**Baseline impact evidence:** `LOOM_SORTS_UMBRELLA_CHANGE_MAP_v0.1-draft.2.md` (historical proposal map; provisional TARGET labels not allocated)

> Values inhabit value spaces. Theories declare nondependent sorts, symbols, and laws. Models interpret those declarations. Explicit propositions describe where partial operations are defined; checked evidence establishes the claims that a consumer needs.

## Contents

1. Purpose, authority, and proposed choices
2. Semantic categories and scope
3. Signatures, contexts, and terms
4. Mathematical definedness and the selected logic
5. Checked inference, equality, and substitution
6. Models, law certification, and executable realization
7. Theory maps, inheritance, and transport
8. Identity, canonical content, and storage
9. Compiler integration and runtime-checked alternatives
10. Checker interface, results, and resource contracts
11. Knowledge preservation and future reasoning consumers
12. Worked specification examples
13. Conformance and adversarial cases
14. Design comparison and component selection
15. Roadmap placement and implementation stages
16. Required overall-spec adjustments
17. Open decisions and acceptance gates
18. Source basis and reference inventory

---

## 1. Purpose, authority, and proposed choices

### SORT-AUTH-001 — Status and protected boundaries

This document proposes a successor design for Loom's sort/theory/model boundary. It does not edit or adopt the reference target, ratify Batch A, alter a frozen semantic kernel, reopen R1, authorize I3 or V5 publication, implement UsageLinearity, or unseal any backend. A separately approved versioned migration is required wherever the proposed semantics differ from existing authority.

`MUST`, `MUST NOT`, `SHOULD`, and `MAY` express obligations of this proposed design **if selected**, not claims that current code satisfies them. The `SORT-*` identifiers are local to this draft; they are not installed `TARGET-*` requirements. Illustrative syntax is not a new parser grammar.

The source materials support a design-first evaluation, a working preference for nondependent sorts, explicit mathematical domains, independently checked evidence, and long-run reasoning capability. They do not already specify every rule below. The logical profile, empty-carrier choice, exact-domain policy, and staged acceptance rules below are explicit **draft proposals**, not recovered historical decisions. [U1–U3]

### SORT-AUTH-002 — Design priority

Select the foundation for semantic fidelity, expressive adequacy, compositional reasoning, preservation of reusable knowledge, and sound executable realization. Existing implementation is an asset and migration input, not the deciding criterion. Performance work MUST preserve the selected meaning and accepted guarantee.

The selected candidate in this draft is **nondependent many-sorted signatures with a finitary, context-explicit partial-Horn core**. It makes partial-operation domains and their evidence structural semantic content, not opaque helper checks. This is the leading candidate for review, not a claim that dependent presentations are mathematically inferior or that any existing inference engine has already won the implementation comparison.

Long-running research may use stronger search than ordinary compilation. A larger execution budget MUST NOT silently change the statement being proved. A bounded attempt may decline to establish a claim; it may not weaken the claim to obtain an answer.

### 1.1 Explicit draft selections

| Decision | Proposed selection | Adoption consequence |
|---|---|---|
| Sort dependency | Sorts do not take term/value indices | `Arrow(a,b)` is not a core sort expression |
| Domain semantics | Total operations or explicitly exact mathematical domains | A sufficient guard alone does not establish an exact domain |
| Logical core | Positive finitary partial-Horn sequents with strict equality and definedness | No negation-as-failure, implicit existentials, or automatic theorem search |
| Carrier emptiness | Empty carriers are permitted | No unconditional inhabitant or context-dropping rule |
| Richer propositions | Preserve Loom's broader proposition language separately | No claim that Horn checking covers every first-order proposition |
| Evidence | Bounded checking separated from replaceable search | Search results cannot mint acceptance without validation |
| Identity | Exact presentation binding required; successor encoding not preselected | Existing ordinal keys remain valid for their existing schema |
| Release scope | Preserve the reviewed initial public-profile obligations | No dependent-sort, arbitrary-theory solver, or combinatorial solver preview prerequisite |

These choices make the draft concrete enough to review. Rejection of a choice requires an identified revision, not an implementation silently selecting another meaning.

### 1.2 Finalized-candidate correction boundary

Version 0.1 retained draft.2's nondependent partial-Horn direction and all 46 local requirement IDs. It adds explicit structural context rules, a schema-bound general proposition domain reference, mechanically acyclic certification, and a separate initial automatic-domain cycle policy. Unit's singleton semantics and inhabitant are fixed; their trusted encoding is not forced into an ordinary operation record. Guarded-map semantics remains selected for validation, not proved sound by this document.

The coordinated target/roadmap are new versioned review documents; adopted predecessor bytes, compiler source, frozen R1 contracts and the Git index remain unchanged. Reference examples below are specified tests, not executed kernel tests. Section 17 defines the next separately authorized design-validation work. Finalizing prose is not soundness approval, owner adoption, prototype authorization, or a W2 implementation gate.

This bounded v0.1.1-review.1 correction keeps those 46 IDs. It separates design-direction authorization from semantic adoption, defines the minimum bounded W2 inclusion profile, names the later local-static-algebra execution contract, and makes certification disposition policy-scoped while allowing multiple witnesses. Full guarded-map validation is conditional on the behavior selected/admitted, not an automatic Public Language prerequisite.

For foundational logic/model changes, semantic adoption requires accepted applicable design-validation results, approved semantic component dispositions, exact coordinated Charter/Kernel/schema successor texts and derived-contract/prior-evidence migration dispositions. Approving this investigation or its plan does not satisfy that requirement. Capacity-sensitive implementation choices may remain DEFER during semantic adoption; each choice needed by W2-ID must be resolved under its applicable later capacity/implementation gate before use. There is no requirement to implement W2 or finish downstream A0-CAPACITY to close A0-IMPACT.

## 2. Semantic categories and scope

### SORT-ONTO-001 — A sort is a static theory declaration

A `SortDeclaration` identifies an abstract carrier position within a theory presentation. A `TheoryBoundSortRef` is a checked reference to that declaration. Neither is an ordinary runtime value, a machine representation, an AVS constructor, or a generic value-space parameter.

A `SortInterpretation` binds an effective sort declaration to a value-space expression in one model. The mapping is total and functional over the required effective signature; it is not required to be injective. Two distinct sorts may map to the same value space without becoming one declaration. One sort may map differently in different models without acquiring new sort identity.

`Sort` has no runtime layout, ABI field, ownership obligation, or hidden dictionary entry. Exact sort/model relationships MAY remain in compiler-side semantic reports, specialization authorization, diagnostics, and artifact provenance where relevant. Erasure of executable data is not destruction of semantic applicability information.

### SORT-ONTO-002 — Related categories remain distinct

| Theory side | Interpreted meaning | Separate checking obligation |
|---|---|---|
| Sort declaration | Value-space expression | Carrier/context compatibility |
| Operation symbol | Mathematical operation, with a selected morphism or schema realization where executable | Signature, exact domain, and realization compatibility |
| Relation symbol | Mathematical relation over interpreted carriers | Signature and interpretation validity |
| Law naming a proposition | Proposition instantiated by the model | Accepted evidence for that exact proposition |
| Theory map | Checked translation into another presentation | Preservation of signatures, domains, axioms, and substitution |

A relation is not automatically a Boolean predicate. Executable decision requires an identified decision procedure and correctness evidence. A law is not evidence, and evidence is not a runtime proof value. A source-level operation symbol is not automatically a primitive, an executable `DefId`, or an already audited morphism. [B1: TARGET-ENTITY-004/005/006; B3]

### SORT-ONTO-003 — AVSs are not renamed sorts

An AVS specifies a value-space construction under its constructor/elimination contract. A theory signature specifies operations and laws that interpretations must satisfy. Declaring two nullary operation symbols does not establish that the carrier has exactly two distinct inhabitants. Ordinary theory declarations supply no implicit constructor injectivity, disjointness, exhaustiveness, induction, recursive layout, or destruction strategy.

The existing AVS, generic-constructor, recursive-value, and semantic-usage requirements remain independent. Nondependent sorts do not mean non-generic value spaces. Fixed applications of an admitted value-space constructor are not value-dependent sort families.

## 3. Signatures, contexts, and terms

### SORT-SIG-001 — Nondependent signature formation

A theory presentation has an exact finite declaration inventory, explicit imported/inherited maps, and an identified logical profile. Its semantic schema MUST distinguish:

```text
sort declarations
operation symbols with ordered arguments and one result
relation symbols with ordered arguments
law declarations referencing closed propositions
exact-domain declarations and their generated obligations
universe/theory parameters where the admitted profile permits them
```

The sort of a term is determined from this signature and its bound variable context. It MUST NOT depend on the runtime value of another term. Contexts still exist: nondependent does not mean unbound, context-free, or without substitution.

The broader theory-domain expression interface preserves the reviewed categories `SortRef`, theory parameter, concrete value-space reference, `Unit`, binary product/coproduct, and fixed constructor application. Each implementation profile MUST enumerate the exact supported variants, parameter classes, and interpretation rules. Unsupported variants are not erased or guessed. This draft does not assert that the live `TheoryValueSpaceExpr` already supports that interface. [U3; B3]

The mandatory comparison kernel supports atomic sort references and `Unit`; ordered argument lists derive their associated categorical products. `Unit` is the structural singleton carrier, not an independently interpreted empty-capable theory sort. The zero-argument product is also a singleton. The proposed comparison profile supplies a distinguished total Unit inhabitant and singleton uniqueness through sealed builtin authority. It need not be an ordinary user-visible `OperationSymbol`; a builtin term or an existing checked constant representation may be chosen. Its exact term/proof encoding and rule ownership must be specified before implementation. This does not identify a nullary source operation with a unary operation over Unit.

General source-generic and AVS integration retains its existing W2 owning contracts. A constructor-expression adapter must prove exact signature interpretation rather than silently flatten or invent carrier sorts.

### SORT-SIG-002 — Binding and arity

After source binding, theory members and variable occurrences use checked category-specific references. No consumer may rediscover semantic identity through display-name lookup. Source namespaces and qualified names are resolved before this boundary; structured declaration names may still contribute to identity under the selected identity contract.

Keep nullary operations, unary operations over `Unit`, multiple arguments, and one argument whose carrier is a product distinct. Preserve ordered argument association and the declared curried/tupled convention. A derived categorical realization is not permission to rewrite the authoritative source arity.

All referenced sorts must belong to the declared effective theory context, including explicitly admitted inherited instances. Unknown or foreign references reject formation. Snapshot-local numeric IDs are checked against their owning snapshot; numerical equality is not cross-snapshot identity.

### SORT-SIG-003 — Sortedness precedes interpretation

The checker MUST validate a theory term before substituting its model carriers. A model that maps both `State` and `Symbol` to `Bool` cannot make a term using `Symbol` where `State` was required well-sorted.

Formation and admissible evaluation are separate judgments:

```text
T; Γ ⊢ t : S             t is a well-sorted expression
T; Γ | Φ ⊢ t↓            t is established to denote under assumptions Φ
```

A partial application can be well-sorted even where its definedness is unestablished. The former does not authorize execution, equality reflexivity, or theorem substitution requiring the latter.

### SORT-SIG-004 — One binder authority

A context is an ordered finite list of variables classified by admitted nondependent carrier expressions. Bound occurrences are capture-avoiding references, using the existing versioned binder convention where retained. Binder display renaming does not change normalized proposition content.

Every persisted law refers to one closed proposition. Its authoritative quantifiers are in that proposition, not duplicated in a second law-variable list. The sequent notation used below is a view of that proposition's binder context. Operation-domain clauses use the operation's exact argument context; any cached context projection must be checked against its authority.

Adding a context variable and removing one are different operations. With empty carriers, an unused context variable cannot simply be dropped from a proved judgment. Section 5 specifies the required substitution/inhabitation discipline.

## 4. Mathematical definedness and the selected logic

### SORT-LOGIC-001 — Loom partial-Horn profile

The proposed profile name is `LoomPartialHornV1`. It is a finitary, explicitly contextual fragment, not an adoption of all systems called partial Horn logic or of the Eqlog evaluation algorithm.

```text
Term    ::= bound variable | operation application | sealed Unit inhabitant
Atom    ::= StrictEqual(Term, Term) | RelationApplication(symbol, terms)
Formula ::= True | Atom | And(Formula, Formula)
Sequent ::= ForAll(Γ, Implies(Formula, Formula))
```

Both sides of strict equality have the same theory carrier expression before interpretation. The body of a Horn formula contains no existential binder, arbitrary disjunction, negation-as-failure, or newly generated conclusion variable. Every variable in either side of a sequent is explicitly declared in Γ and universally quantified. Variables unused in the premise are not existential witnesses.

`Defined(t)`, written `t↓`, is display notation for `StrictEqual(t,t)`. It does not introduce a second conflicting definition of denotation. Source conjunctions retain the named canonical structural association; logical reassociation may be proved, but need not collapse presentation identity.

Loom's wider proposition grammar is preserved. An unsupported non-Horn proposition may be retained under its actual semantic schema, but this checker may not claim to have checked it. A bridge to richer logic must preserve definedness, binders, assumptions, and equality interpretation. Absence of a Horn derivation is not falsity.

**Research basis:** Palmgren–Vickers specifies contextual partial logic with a modified substitution rule; Bidlingmaier distinguishes its related modern formulation from extensions that introduce new conclusion variables. The above named profile is Loom's proposed acceptance contract, not a claim that a paper's theorem already verifies Loom's encoding or checker. [R1 §2; R2 §§4.2–4.3]

### SORT-LOGIC-002 — Denotational meaning

For the set-based reference semantics used to assess this draft, a model assigns each sort a possibly empty set, each operation a single-valued partial function of its declared arity, and each relation a subset of the appropriate product. This is a mathematical reference semantics, not a required runtime representation.

A valuation for Γ assigns a value to every context variable. Operation application denotes only when all argument terms denote and their tuple lies in the operation's domain. Strict equality is satisfied only when both terms denote and their denotations agree. A relation atom is satisfied only when every argument denotes and the tuple belongs to that relation. A sequent is satisfied when every valuation satisfying its premise also satisfies its conclusion.

Two undefined applications are **not** strictly equal. Canonical syntactic identity of their expressions does not establish self-equality or denotation. An equality operation from a user model is not automatically logical equality; a required congruence or quotient relationship needs explicit authority.

### SORT-LOGIC-003 — Empty carriers

The draft permits empty carriers rather than globally assuming every sort is inhabited. A variable exists under a valuation of its context; its declaration does not provide a closed inhabitant of that sort.

A total nullary operation entails an inhabitant. A sort with no such justified inhabitant may remain empty if its theory permits it. In particular, a directed graph with a nonempty vertex carrier and an empty edge carrier is admissible. `Never` is never replaced by `Unit` to meet a checker assumption.

An imported checker, theorem, or model certificate whose logic assumes nonempty carriers MUST either receive the necessary nonemptiness evidence or remain inapplicable. No such evidence is invented by adding dummy elements. A nullary application established to be defined—in particular, a total nullary operation—requires an inhabitant and is incompatible with an empty result carrier. A partial nullary operation may be nowhere-defined and does not by itself require an inhabitant. Neither case permits a fabricated runtime default.

This empty-carrier policy is a new explicit draft choice. Its compatibility with the existing logical kernel and imported evidence must be reviewed before adoption; no old proof is silently reinterpreted. [R1 §2, Remark 2]

### SORT-DOM-001 — Exact operation domains

Every operation admitted for this draft's executable theory interface declares one of:

```text
Total
ExactDomain(proposition_ref, logic_schema_ref, argument_context_ref)
```

`ExactDomain` refers to a general Loom proposition under an identified logical schema and exact argument context. It MUST NOT structurally own a permanently Horn-only formula type. The references are schema-/owner-bound semantic authority, not unqualified numeric IDs. `LoomPartialHornV1` admits only its stated positive formula subset; storing a richer proposition neither makes this checker accept it nor establishes any truth claim.

`Total` is shorthand for an exact domain whose condition is `True`. For `f(x1,…,xn)` with admitted condition `Φ_f`, the theory carries both generated obligations:

```text
Γ_f | Φ_f          ⊢ f(x1,…,xn)↓
Γ_f | f(x1,…,xn)↓  ⊢ Φ_f
```

A conjunction in the conclusion remains a checked formula or is split by a versioned equivalence-preserving elaboration. The source domain declaration, generated sequents, and their origin binding must agree exactly. The checker does not trust an unverified derived cache.

The forward direction establishes sufficiency. The reverse establishes necessity. Proving only a convenient sufficient guard is not certification of the exact domain. A restricted interface may require a stronger guard, but it must be identified as a different interface/refinement and retain its relationship to the original domain.

### SORT-DOM-002 — Domain conditions are semantic content

A domain condition is a bound proposition over arguments and declared symbols, not a string, arbitrary host callback, or Boolean field. In `LoomPartialHornV1`, it must be a `Formula` of SORT-LOGIC-001 in the exact argument context; a richer stored proposition is not silently accepted as a Horn domain. A different admitted profile must define its own formation and transport rules. It participates in interpretation, transport, evidence applicability, diagnostics, and relevant semantic fingerprints.

A domain condition may itself contain partial terms. Its truth then includes their definedness through strict atoms. The checker MUST NOT infer domain facts by recursively assuming the operation or domain fact it is currently trying to establish.

Cyclic axioms or domain dependencies are not automatically definitions by least or greatest fixed point. They remain finite constraints on models. A finite acyclic derivation may establish a consequence of recursively stated axioms; a cyclic proof graph is not that derivation.

The initial automatic-domain elaboration/checking policy is `AcyclicDomainDependenciesV1`. Build its finite dependency graph from each exact-domain proposition to every operation application referenced by that proposition (under exact effective declaration binding). Reject self-cycles and multi-operation cycles on this automatic path with structured unsupported-domain-dependency diagnostics before recursive expansion or evaluation. The graph, scope and cycle witness must be independently reconstructible; a richer unsupported proposition is rejected by profile admission before pretending this graph is complete.

This is a policy for automatic domain use, not a ban on representing cyclic theories, checking a separately supplied finite proof, or interpreting cyclic constraints in a separately admitted model-checking profile. Such other paths require their own explicit admission and evidence. No worklist fixed point is an implicit domain semantics. Supporting automatic cyclic domains requires a separately named policy with an approved checking argument; the initial policy does not select its semantics in advance.

### SORT-DOM-003 — Definedness is neither failure nor computability

Keep separate:

```text
mathematical domain:      whether an operation has a denotation here
executable realization:   how admitted computation realizes that denotation
runtime outcome:          completion, declared failure, or divergence
compiler attempt:         checked result, rejection, or resource interruption
```

A mathematically defined operation may have no admitted executable realization. A realization may have declared resource failures or termination conditions; these require their own contract and do not redefine the mathematical domain. Conversely, a mathematically undefined application is not silently a successful computation returning a sentinel, `None`, or error status.

The three existing EffectAudit dimensions remain distinct. This draft adds no fourth global audit pass. Its domain obligations are semantic inputs and obligations handled at their owning boundaries.

## 5. Checked inference, equality, and substitution

### SORT-PROOF-001 — Finite checked derivations

Accepted derivations bind the exact theory presentation, logic version, variable context, local assumptions, conclusion, and transitive axiom/trust dependencies. Every inference is checked against that binding.

The minimal rule interface includes assumption selection; conjunction introduction/elimination and `True`; definedness of a variable in its context; the sealed Unit inhabitant's totality and singleton uniqueness; strictness of equality, relations, and applications; equality symmetry/transitivity; definedness-sensitive congruence; and instantiation/cut using explicit substitutions. These are proposed rule responsibilities. Concrete proof-node encoding and an independently checked soundness argument remain pre-implementation obligations.

For partial congruence, equal corresponding arguments alone do not prove either application denotes. A sufficient instance is:

```text
Φ ⊢ ai = bi  for every i       Φ ⊢ f(a1,…,an)↓
------------------------------------------------
Φ ⊢ f(a1,…,an) = f(b1,…,bn)
```

That conclusion establishes definedness of both sides. Relations transport along established equality with their arguments' required definedness; they do not supply a decision procedure.

Axiom use is explicitly conditional on the theory/assumption context. A proved consequence of declared axioms is not a proof that those axioms have an intended model.

### SORT-PROOF-002 — Partial substitution

For a sequent `Γ | Φ ⊢ Ψ`, a substitution σ into a destination context Δ must be well-sorted and capture-avoiding. Before applying that sequent under destination assumptions Θ, establish:

```text
Δ | Θ ⊢ σ(x)↓       for every variable x declared in Γ
Δ | Θ ⊢ Φ[σ]
```

Only then may the checker establish `Δ | Θ ⊢ Ψ[σ]`. The definedness requirement includes variables not textually used by Ψ; it prevents unsound removal of an empty context. Source and destination context bindings, exact substitution arity, and all indices are checked.

For well-defined substitutions, composition must preserve the specified substitution/interpretation relationship. The comparison uses the profile's structural or explicitly evidenced equality, not arbitrary program equivalence. An implementation must test nested substitution, capture avoidance, unused variables, and repeated shared subterms.

#### Structural context rules

Contexts remain finite ordered lists of independently typed nondependent binders. The following are semantic rules or checked derived rules; they do not normalize presentation identity:

- **Weakening:** from `Γ | Φ ⊢ Ψ`, infer `Γ,x:S | Φ ⊢ Ψ` for a fresh binder and well-formed context. This is sound even when S is empty: the enlarged context then has no valuations.
- **Renaming:** a bijective, sort-preserving, capture-avoiding renaming is admissible, with every bound occurrence/reference transported.
- **Exchange:** a permutation of independent binders is admissible only with its complete sort-preserving index/occurrence remapping. The checker may implement it through checked substitution/renaming rather than a primitive rule.
- **Strengthening:** dropping an unused binder is not generally admissible. It requires explicit justification, such as a defined substituting term in the remaining context; syntactic nonuse alone is insufficient.

Mathematical exchange does not turn ordered contexts into sets. Reordered presentations may retain distinct canonical bytes and require explicit transport. Reference tests must include empty sorts, unused variables, bound-index permutations, and stale occurrence maps.

### SORT-PROOF-003 — Equality is scoped and evidence-bearing

The system distinguishes:

1. exact expression/presentation matching;
2. equality under a named automatic conversion procedure;
3. propositionally established equality under explicit assumptions;
4. equality of denotations in a particular model;
5. declaration identity and cross-presentation transport.

None is silently substituted for another. In particular, accepting an equation does not merge declarations or change a value-space/sort classification. There is no equality-reflection rule that turns arbitrary proved equations into unrestricted formation/conversion rules.

Any normalization algorithm has an exact rule policy and either justified termination or an explicit bounded incomplete result. Theory laws do not all become automatic rewrite rules. Proof search may propose conversion evidence; the checker authorizes the resulting judgment.

### SORT-PROOF-004 — Facts remain within their assumptions

Branch facts, generic assumptions, selected-model equations, and candidate-search decisions retain distinct scopes. An equality database or congruence closure shared across scopes MUST NOT make a branch-local or model-local fact visible globally.

A fact concerning a program value binds that value's semantic identity and applicable state/region. A mutation or unknown call that may invalidate it kills the fact unless non-invalidation or re-establishment is proved. A fact about a hypothetical model is not a fact about a selected executable model without interpretation/certification authority.

Finite proof sharing is permitted. A shared node's applicability includes context, substitution, statement, and rule policy—not just its printed conclusion. A validated equality or domain witness cannot be replayed against new arguments because their displays happen to match.

## 6. Models, law certification, and executable realization

### SORT-MODEL-001 — Complete interpretation is a staged transaction

Model admission follows this logical order:

```text
validate theory presentation and effective signature
    → validate complete sort interpretation
    → instantiate operation/relation/domain signatures
    → validate mathematical interpretations
    → instantiate laws and exact-domain obligations
    → check applicable certification and trust policy
    → publish the admitted model authority atomically
```

Every required effective sort, operation and relation receives exactly one effective mapping of the required kind. Within one admission record bound to the exact model core and selected admission-policy version, every required law and generated exact-domain correspondence obligation receives exactly one effective certification disposition for its exact instantiated proposition. That disposition binds one or more accepted witnesses sufficient under that policy; independent alternatives may coexist without duplicate mappings or renamed model meaning. Combining witnesses requires the admitted checker/composition rule, not an arbitrary list of proofs. Different policy-bound admission records may coexist, but a consumer selects its exact authorization; they are not silently conflated. Missing, conflicting, extra, or foreign mappings/dispositions reject. Inherited mappings can satisfy obligations only through checked maps; exact textual redeclaration is not required. Deliberate restriction to a subtheory is a separately named reduct, not a partial model mislabeled complete.

A model interpretation may remain semantic-only. Executable use additionally requires supported concrete substitutions and realization authority. A complete model record is not necessarily a computable model, a source-to-native vertical, or a consistency proof for all imported assumptions.

A derivation `T ⊢ L` proves a consequence conditional on T's axioms; it does not by itself prove that a concrete interpretation satisfies those axioms. Model-law and exact-domain certification must establish the obligations for the actual interpretation under independently admitted assumptions. The model-satisfaction authority under construction MUST NOT discharge itself, directly or through a dependency cycle. Certification admission reconstructs the complete transitive evidence-dependency graph and rejects a dependency on the certification being minted. Independently established facts about the model core, concrete carriers/operations, other evidence, and explicitly admitted external axioms/trusted assertions may be dependencies; unresolved or disguised self-authority may not. Complete graph validation uses bound references, rejects dangling/foreign/cyclic nodes, and does not treat an opaque external proof label as an acyclicity witness. Generated domain axioms constrain a model; selecting those same axioms is not evidence that the model satisfies them. An explicitly permitted trusted assertion remains labeled with its trust boundary, not relabeled independently checked mathematical evidence. Generic code checked conditionally under a model assumption remains valid as a conditional use, not as model admission.

### SORT-MODEL-002 — Model meaning and model certification do not form a hash cycle

Keep the model core (theory and interpretations) separate from its law-certification evidence. Evidence refers to the exact interpreted proposition and model core. The core does not recursively acquire its own identity through that evidence.

Two accepted proofs of the same law do not, merely by differing as proof objects, rename the selected sort interpretations or operations. Authorization still records the exact evidence, checker, assumptions, and policy. Changing the mathematical interpretation changes applicable model/specialization meaning; changing trust may invalidate authorization even if the interpretation is unchanged.

### SORT-MODEL-003 — Domain realization is checked in both directions

For an interpreted exact-domain operation, certification establishes that its mathematical domain is exactly the interpreted domain condition, and that outputs have the interpreted result carrier. An implementation satisfying only a subset of the domain does not claim the whole operation without a separately stated restriction.

A declared runtime failure within a valid domain requires a realization contract, not a modification of the domain equation. A status-partial realization can be admitted only under the separately enabled operational contract; it does not turn a total mathematical algebra into a different total algebra by treating failures as ordinary carrier values.

In particular, checked i64 addition on the full bounded i64 carrier must not inherit the total ordinary-addition monoid contract; wrapping addition is a different operation with its own laws. The bounded `Rational` carrier must not be certified as the total field of mathematical rationals merely from its name or representation. A separately proved status-partial realization of an unbounded mathematical operation is a different claim, not certification of that bounded carrier as the unbounded algebra. Existing checked/wrapping/saturating and bounded-Rational distinctions remain in force. [B1: TARGET-CORE-002/004]

### SORT-MODEL-004 — Three permissions remain separate

```text
Model certification:
    the interpretation satisfies the specified laws and domains

Executable realization authorization:
    selected code realizes that interpretation under an exact
    effect/failure/resource/usage/termination contract

Transformation authorization:
    this particular source-to-candidate change preserves the
    required operational meaning and semantic obligations
```

A mathematical proof may duplicate a variable without authorizing a runtime duplication of a linear capability. Mathematical equality alone does not authorize moving a failure, changing evaluation order, deleting an observable operation, or erasing a required semantic discharge.

Finite model checking can establish a universal law only for an exactly finite, exhaustively covered domain under its declared checker contract. Sampling remains sampled evidence. An external theorem remains conditional on its exact trust/assumption boundary. This draft broadens no installed evidence-acceptance policy.

## 7. Theory maps, inheritance, and transport

### SORT-MAP-001 — Theory maps are explicit semantic translations

The candidate foundation treats theory maps as more general than inheritance, while preserving a small admitted implementation subset. A map from T to U identifies its sort/carrier translation, operation translations, relation translations, and evidence that the translated T axioms hold in U.

The proposed reference map profile is `GuardedTermMapV1`. In its comparison fragment, each source sort maps to an atomic target sort or structural Unit; an operation maps to a target term `e_f` and Horn guard `H_f` in the translated formal argument context; a relation maps to a target Horn formula `ρ_R`. Broader nondependent carrier expressions require a separately checked structural adapter. General context-indexed carrier families are not part of this draft.

The pair `(e_f,H_f)` denotes a partial function whose domain is exactly where `H_f ∧ e_f↓` holds. A term-only map is the subset with `H_f = True`. This deliberately admits a useful restriction that a bare term cannot express: the everywhere-defined projection `x`, restricted to `D(x)`, can represent a partial operation with exact domain D. It must not be confused with the total projection.

Use the following proposed compositional reference semantics. Each source term t translates to a target expression `e_t` and guard `G_t`. Bracket substitution is simultaneous, well-sorted and capture-avoiding; each template uses only its declared formal context.

```text
translate(x) = (x, True)

for t = f(t1,...,tn), let σ = [x1 := e_t1, ..., xn := e_tn]:
    e_t = e_f[σ]
    G_t = (And_i G_ti) ∧ H_f[σ] ∧ (e_f[σ]↓)

F(s = t)        = G_s ∧ G_t ∧ (e_s = e_t)
F(R(t1,...,tn)) = (And_i G_ti) ∧ ρ_R[xi := e_ti]
F(True)        = True
F(Φ ∧ Ψ)       = F(Φ) ∧ F(Ψ)

F(Γ | Φ ⊢ Ψ)  = FΓ | F(Φ) ⊢ F(Ψ)
```

The empty conjunction is True. Every term guard entails that its result expression denotes under the translated context; variables use their contextual definedness. Thus all source argument definedness survives, including arguments unused by an operation or relation template. A nullary application has no argument guards but still has its own template guard and result-definedness obligation. These guards are semantic formulas, not generated runtime checks or an evaluation schedule.

**Guard polarity is mandatory.** Guards contributed by a conclusion atom remain conjuncts of the translated conclusion. They MUST NOT be moved into the sequent's antecedent, used only as an applicability precondition, or omitted after translating an unused argument. Moving a required conclusion guard into the premise proves a weaker statement.

For each source operation with exact domain `Φ_f`, prove both directions, in its translated formal argument context:

```text
F(Φ_f)  ⊢  H_f ∧ e_f↓
H_f ∧ e_f↓  ⊢  F(Φ_f)
```

For a total operation, `Φ_f = True`. Checking only `e_f↓` is insufficient when `H_f` restricts the domain. Every source law, including the generated domain sequents, must also translate and check. Map validation is conditional on the target theory; it does not independently certify any target model.

For example, mapping total binary `ignore(x,y)` to `(x,True)` must retain the guard for a potentially undefined `p(a)` in `ignore(b,p(a))`. Separately, a source law `True ⊢ p(c)↓` must not translate to the tautology `p(c)↓ ⊢ p(c)↓`.

A symbol-only inclusion remains a restricted supported subset. The equations above settle proposed denotational behavior, not a production serialization format or a completed soundness proof. Implementation admission still requires the checked rule/transport argument, finite encoding, and the tests in §13.

### SORT-MAP-002 — Map validation and composition

A checked map establishes well-sorted translation, capture avoidance, substitution compatibility, translated domain obligations, and preservation of every source axiom in scope. Map composition retains exact intermediate bindings or checked evidence of their composition; it cannot be inferred from matching theory names.

For composition `T → U → V`, translate both the first map's guard and result term through the second map. The composed guard retains the translated original guard and every guard contributed while translating that result term. Replacing the pair with its bare result expression is not valid composition. Validate strictness, exact domains, and transported axioms again under the composed bindings. Presentation bytes need not be identical across associative compositions unless a separately specified canonicalization requires it; semantic composition laws require checked correspondence.

A map's acceptance does not by itself prove full abstraction, conservativity, invertibility, model equivalence, or compiler operational equivalence. Each stronger claim requires separately identified evidence. A reduct induced by `T → U` takes an admitted U-model to a T-model only through the validated translation and applicable certification.

A general theory translation implementation is a possible successor component, not something the current bounded parent-to-child morphism is assumed already to provide. [U3; R3]

### SORT-MAP-003 — Inheritance and repeated instantiation

Shared inclusion preserves originating declaration identities. A cached effective inherited signature is derived from the exact inclusion graph, not a new authoritative flattened theory.

A coherent diamond can identify one shared inherited member when the composed mappings agree under the declared coherence contract. Repeated named instantiation of one theory is different: additive and multiplicative instances of a monoid can map the same original symbol to different target operations. Origin alone never permits merging the instances.

The initial implementation may reject unsupported combinations, but cannot silently choose a parent, merge same-named symbols, or strengthen inherited laws. A binding to the same concrete carrier does not settle any of these questions.

The initial Public Language minimum is `BoundedTheoryInclusionV1`: a named single-parent theory inclusion, total over the parent's effective sorts/operations/relations/laws and applicable domain obligations, and injective over parent-owned declarations; parent-to-child direction; exact inherited declaration origins/categories and signature/domain/law preservation; complete child-model interpretation; and a derived parent-model reduct with exact projected mappings and compatible certification under the parent admission policy. The inclusion cannot drop, reinterpret or strengthen an inherited exact domain. The required positive fixture is a controlled `Semigroup → Monoid` inclusion and child-model-to-parent reduct. Empty relation families do not waive relation-map completeness in other admitted theories. This profile maps members to inherited symbols, not arbitrary guarded terms or formulas.

Single-parent support is mandatory; multiple parents/shared diamonds are unsupported by this initial profile. A separate later admitted diamond profile must require both composed paths to agree in exact bound target member identity, including domain/law applicability, under its explicit coherence contract. Unsupported diamonds, cycles, repeated-instantiation combinations or incomplete mappings fail closed before publication. No conflict resolution, automatic merging by name or general colimit construction is implied. The bounded profile's formation, inclusion/reduct preservation and any later admitted coherence behavior require their own argument; existing MG3/MG4 tests alone do not prove new partial-domain semantics.

## 8. Identity, canonical content, and storage

### SORT-ID-001 — Distinct identity responsibilities

The contract distinguishes declaration reference, exact presentation version/content, context-bound term, interpreted model content, evidence, and explicit cross-presentation lineage/transport. These are distinct semantic responsibilities, not a mandate for six heavyweight allocations.

Stable declaration identities exclude arena addresses, iteration order, local paths, target layouts, and execution timing. They need not be invariant under every source edit. An owner-plus-member-kind-plus-canonical-ordinal scheme remains legitimate under its versioned contract. A successor may instead introduce stable declaration lineage, but lineage alone cannot authorize evidence for changed content.

No unconditional source-reordering or rename-invariance requirement is introduced by this draft. The selected identity design must state exactly which edits preserve declaration identity, exact-presentation identity, both, or neither. Names may be structured declaration provenance without becoming downstream name-resolution authority.

### SORT-ID-002 — Exact applicability and serialization

Domain clauses, binder contexts, logic profile, relevant theory maps, model interpretations, explicit assumptions, and requested guarantee bind the mathematical statement/result that depends on them. A changed admitted axiom set changes that statement; changing only a checker/trust-acceptance policy changes authorization, not the same mathematical result.

Proof identity MUST NOT change the identity of an otherwise identical established mathematical result. Evidence and validation receipts retain their own exact identities. Deterministic admission policy binds the applicable request/authorization; timeout, cancellation, cache capacity and measured costs bind execution provenance. Only a language-observable quota/failure policy belongs to the semantic meaning it actually changes. These are projections of the adopted identity contract, not a new universal ID hierarchy.

Canonical encoding must be explicitly versioned and independently checked. Local shared-node IDs are not serialized as stable authority. Same-domain digest matches require the existing exact-content collision checks. Theory/owner cycles are handled through the selected finite bundle or graph encoding, not recursive unchecked content duplication.

A normalization or proof search must not be run merely to decide a declaration's basic serialization identity. Canonical presentation identity is not a normal form for all mathematically equivalent presentations.

### SORT-ID-003 — Sharing does not erase costs or scope

Implementations may share immutable terms, contexts, proofs, and inherited signatures, but must bind the exact context and substitution of each use. Hash-consing or an e-graph representative is not model/declaration identity.

Avoid transitive byte duplication where a reviewed encoding can express bounded references. Encoding changes still require migration; they are not free retrofits to R1. Counts distinguish logical occurrences, physical retained storage, and actual checking work. Shared proof nodes are charged according to the declared work model; repeated substituted uses cannot masquerade as one check of an uninstantiated node.

## 9. Compiler integration and runtime-checked alternatives

### SORT-PIPE-001 — No new mandatory global pass

The feature refines existing declaration binding, model resolution, specialization, evidence erasure, semantic audits, and checked transformation boundaries. It does not introduce a replacement pipeline or a general solver pass required by every compilation.

A proposed logical sequence within the relevant declaration transaction is:

```text
BoundTheoryDeclaration
    → WellFormedTheoryPresentation
    → CompleteModelCore
    → ApplicableModelCertification
    → ResolvedTheoryUse with explicit obligations/assumptions
    → concrete specialization and executable realization authorization
```

Resolution names the requested capability. A semantic query may select an appropriately certified semantic-only interpretation. An executable call requires an eligible realization and exact operational contract before an executable specialization is admitted; it cannot silently select a semantic-only model and defer the missing implementation past publication. Existing executable model-eligibility rules remain unchanged until their own successor is approved.

These names describe validation responsibilities, not approved Rust typestates. Existing published predecessor authority remains immutable on failure. A caller cannot fabricate a completed result by constructing a marker wrapper.

### SORT-PIPE-002 — Compile-time domain obligations

An executable application that requires a mathematical domain must carry the exact obligation generated from its selected model, operation, actual semantic arguments, context, and substitution. The obligation must be discharged before the boundary that relies on it, or explicitly retained as a checked precondition of an admitted generic/callable interface.

A generic body may be checked under declared model/domain assumptions without a concrete model for every future instantiation. Those assumptions are not discharged at the generic definition. Each selected instantiation or call must establish the required binding. Unproved conditions must not vanish during monomorphization or evidence erasure.

A source notation such as `M.State` or `M.Symbol` must bind the exact theory-sort declaration and elaborate to that sort's interpreted value-space expression. `M.Carrier` is permitted only as an explicitly declared alias, never as an inferred projection for every many-sorted model. Distinct source sort projections retain their bindings even when both interpret to Bool. No projection smuggles an unresolved `SortRef` into an ordinary executable signature. Runtime argument values may remain dynamic; the absence of dependent sorts does not require all program data to be compile-time constants.

### SORT-PIPE-003 — Indirect calls, regions, and erasure

For indirect or open-callable interfaces, a domain requirement belongs to the exact callable contract or an explicitly checked adapter; a direct-call proof does not authorize every runtime candidate. The actual candidate/model and argument binding must satisfy the interface before invocation.

Branch-derived facts may discharge an obligation only within the proved region and while their semantic dependencies remain valid. Later lowering must preserve that dominance/scope relationship. Evidence erasure removes proof objects from runtime data but preserves the compiler-side fact that the obligation was established for this use.

If a domain depends on an observation with effects or mutable state, the operation's realization must specify how that observation is stabilized and related to execution. The compiler cannot silently perform the observation twice or reuse a stale result. Frozen callable/EffectAudit/UL contracts require explicit successor amendments before accepting such new authority.

### SORT-PIPE-004 — Explicit runtime-checked operations

A separately declared operation may check a decidable condition at runtime and return a specified `Result` or status. Its contract must bind the decision procedure, success/failure meaning, evaluation order, cleanup, and the scoped fact established on success.

This is a distinct executable interface, not a fallback automatically substituted for an unproved static call. `Option`/`Result` construction alone proves neither exact-domain correspondence nor completeness of the check. Nondeterministic or partial predicates cannot be treated as total correct deciders without the required realization/evidence contract.

Mathematical undefinedness is not Loom undefined behavior. An executable application is discharged statically, retained under an explicit admitted callable precondition, rejected, or made through the separately declared checked interface. An unproved or false domain condition never licenses arbitrary machine behavior.

No raw `Sort` object, theorem proof, or implicit type dictionary is introduced into the ABI by these interfaces.

## 10. Checker interface, results, and resource contracts

### SORT-CHECK-001 — The checked query is complete

A proof-check request binds at least:

```text
logic/schema version
exact theory presentation and admitted rule inventory
context and local assumptions
queried proposition/sequent
model/translation binding when applicable
requested guarantee and trust policy
relevant source/dependency projection
candidate evidence identity
```

The mathematical statement, established result, evidence artifact, validation receipt, and execution receipt are distinct responsibilities following TARGET-CHECK-001/002. They may share storage or be referred to by one result envelope; five new allocations or duplicate compiler machinery are not required. Candidate evidence identity belongs to the validation request, not the underlying mathematical statement. The validation receipt binds checker/source/rules, statement/result, evidence and trust policy; the execution receipt binds the actual run, input closure, limits, work and completion state.

Inputs are closed or explicitly context-bound, never unresolved free metavariables. Declared dependencies include relevant negative availability facts where reuse depends on them. A producer cannot select a convenient incomplete symbol, axiom, or member universe.

### SORT-CHECK-002 — Search cannot mint acceptance

Search, normalization, equality saturation, relational inference, and external theorem tools may propose evidence. A bounded checker validates the exact claim and assumptions. No specific engine—including Eqlog, egglog, GATlab, Lean, or an SMT solver—is mandated or implicitly trusted by this draft.

An equality engine may maintain scoped congruence data, but it must preserve partial definedness and emit evidence sufficient for the selected checker boundary. A proof-producing label alone establishes neither soundness nor resource predictability.

The initial correctness argument must cover all implemented proof rules, parsing/decoding trust, builtin interpretation checks, empty-context behavior, and translations from external evidence. Literature soundness results are not executable validation of Loom's adaptation.

### SORT-CHECK-003 — Outcome separation

Represent the established mathematical claim separately from evidence-validation and execution outcomes. The following are distinct dispositions; an implementation may encode them differently while retaining the distinctions:

| Disposition | Meaning |
|---|---|
| `Established(statement, result)` | The identified claim was checked under its stated assumptions; evidence and receipts are separately bound |
| `CounterclaimEstablished(counterclaim_kind, statement, result)` | A compatible checker established the exact counterclaim; its relationship to the original query is explicit |
| `NotEstablished` | No accepted evidence was obtained; neither truth nor falsity follows |
| `MalformedInput` / `InvalidEvidence` | A schema or derivation failed validation; this does not refute the mathematical claim |
| `UnsupportedProfile` | The selected checker does not admit the syntax/rule/evidence form |
| `AdmissionRejected` | A deterministic compiler admission constraint rejects this attempt |
| `ExecutionInterrupted` | Operational cancellation/exhaustion prevented completion |

A positive Horn checker need not itself prove negations. Counterclaim acceptance requires a separately identified claim schema and counterexample/refutation contract. A countermodel to entailment refutes that entailment, not every instance of the conclusion; an infeasibility certificate concerns a fixed instance, not a theory's general inconsistency. Failure to find a domain witness is not proof of undefinedness.

`NotEstablished` records the outcome of an attempt, not a canonical negative mathematical answer. Timeouts or unsupported forms cannot populate a reusable semantic refutation cache. Previously checked partial facts retain their individual exact statements and validation authority.

A handled interrupted search may retain already checked facts as a clearly partial result of a separately authorized consumer. It cannot publish a sealed complete model or phase successor whose required obligations remain open. A process crash may prevent a final receipt and then establishes no successful execution claim.

### SORT-CHECK-004 — Bounded checking

Checking must be bounded under the owning resource contract over input decoding, reference checks, traversal, substitution, normalization, hashing, comparisons, canonical writes/copies and storage. Every applicable deterministic ceiling is enforced before the operation crosses it, using explicit checked interfaces or an equivalently audited mechanism; counter arithmetic fails closed. This does not silently enable the conditional M-BUDGET/Budgeted Authority Construction API profile or amend frozen R1 accounting.

The contract covers cyclic proof rejection, maximum traversed depth, explicit iterative or justified stack-safe processing, repeated shared subproofs, substitution expansion, inherited-signature diamonds, and enormous encoded evidence. An acyclic proof graph does not by itself provide an acceptable size or stack bound.

The owning attempt aggregates child queries, retries, and fallbacks. Releasing temporary storage does not erase cumulative work. Validation receipts bind the checker and accepted statement/result/evidence; execution receipts bind the actual source/input closure, execution settings, completion and available measurements. Semantic quotas, deterministic compiler-admission policy, and operational limits retain their distinct target roles. No R1 event meaning or ceiling changes under this draft.

## 11. Knowledge preservation and future reasoning consumers

### SORT-KNOW-001 — Preserve meaning beyond the immediate call check

Theory/model authority retains explicit domain propositions, relation/operation interpretation, proof assumptions, theory maps, and dependency relationships wherever later reasoning can legitimately depend on them. A compiler may erase static executable data or discard a cache, but it must not replace the only authoritative semantic record with an opaque success bit.

Preservation does not require every compilation to perform every available inference or keep every search trace. Store sufficient versioned authority for applicable checking, diagnostics, and reuse. More expensive external research may return evidence for the same statements without changing their meanings.

The motivation is future reasoning capability, not a claim that this logical fragment already supports all mathematics or automatically discovers algorithms. GAT and partial-operation presentations remain competing or interoperating representations only under a checked translation. [U2; R4]

### SORT-KNOW-002 — Distinguish query modes

Every consumer that reasons about an instance must identify whether it is:

```text
checking a consequence of declared assumptions
evaluating a query in an exact fixed model/instance
constructing a free or extended model
searching for a witness/candidate
proposing a reformulation
```

A claim schema must identify its exact subject and accepted evidence kind. At minimum keep these families distinct:

| Claim family | Exact subject and evidence obligation |
|---|---|
| Theory entailment | Theory/profile/context/assumptions and sequent; checked derivation |
| Fixed-model satisfaction | Exact interpretation, valuation/query and proposition; admissible semantic evaluation or proof |
| Model certification | Interpretation core and all selected law/domain obligations; no circular satisfaction assumption |
| Executable realization | Mathematical operation plus code, carriers and operational contract; correspondence evidence |
| Transformation preservation | Exact source/candidate and observables/assumptions; applicable preservation evidence |
| Feasibility / candidate value | Fixed instance and candidate; independent constraint/value checks |
| Lower or upper bound | Exact optimization problem, direction and bound; bound-specific justification |
| Optimality / approximation | Candidate plus exact guarantee and objective assumptions; compatible evidence for that guarantee |
| Reformulation correspondence | Original/transformed problems and declared mapping; explicit preservation directions and properties |

A result/evidence kind from one row cannot stand in for another. Stronger or weaker claims require explicit checked implication/transport, not relabeling a status.

These modes cannot silently substitute for one another. A free-model construction may introduce elements or identify equivalence classes under its contract; that does not authorize changing a fixed graph or optimization instance. The logical core does not implement an unrestricted chase merely because partial operations are expressible.

### SORT-KNOW-003 — Fixed instance and candidate isolation

A fixed-instance claim binds its exact carrier universe, input relations and their open/closed-world dispositions, equality/distinctness policy, constraints, objective direction, numeric/cost domain, arithmetic/overflow policy and cost data. Element and tuple references are instance- and kind-bound; equal numeric IDs across instances are not interchangeable. Derived facts, auxiliary proof/search objects, and candidate decisions are separately scoped. A candidate decision is not a consequence true in every solution.

No consumer may solve an easier problem by adding an absent input edge, merging declared-distinct vertices, creating replacement input elements, weakening constraints, or changing costs. Closed-world absence requires an explicit complete input-table interpretation; failure of open-world proof search is not absence.

A reformulation binds the original and transformed instances plus its exact forward/backward correspondence and the properties each direction preserves. Auxiliary variables or proof objects are not newly added input vertices or edges. Feasibility equivalence alone does not establish objective preservation. Exact optimization, approximation bounds, feasible-candidate verification, and lower-bound verification require distinct statements and evidence.

This is an interface preservation requirement for future consumers. It does not bring MAE, SRE, LoomLab, a general CSP solver, or an algorithm-discovery engine into the compiler's required W2 implementation.

### SORT-KNOW-004 — Honest incomplete and approximate claims

A checked feasible solution of cost U establishes an upper bound for minimization. A separately checked lower bound L for the same exact problem, objective and arithmetic yields an interval `[L,U]`; equality establishes optimality. Bounds from a relaxation require an explicit bound-transport argument. An inconsistent pair `L > U` triggers a failed compatibility/evidence check; it is not itself a valid optimality or infeasibility certificate. A multiplicative ratio requires the declared objective assumptions, including a positive denominator where used. Arithmetic overflow or unrepresentable bounds must not produce a fabricated certificate.

Search may be heuristic, expensive, or interrupted. Accepted claims must state exactly their assumptions and strength. Verified approximation is not inaccurate verification. None of these result classes implies a general complexity breakthrough or a complete solver.

## 12. Worked specification examples

All examples use explanatory mathematical syntax. They are specification fixtures to implement and test, not reported executions.

### 12.1 Ordinary sorts with a partial composition operation

Use `then(f,g)` to mean first f, then g:

```text
theory CategoryExample:
    sorts Object, Arrow

    total source : Arrow → Object
    total target : Arrow → Object
    total identity : Object → Arrow

    partial then(f:Arrow, g:Arrow) : Arrow
        defined exactly when target(f) = source(g)

    laws:
        source(identity(a)) = a
        target(identity(a)) = a

        then(f,g)↓ ⇒ source(then(f,g)) = source(f)
        then(f,g)↓ ⇒ target(then(f,g)) = target(g)

        then(identity(source(f)), f) = f
        then(f, identity(target(f))) = f

        target(f) = source(g) ∧ target(g) = source(h)
            ⇒ then(then(f,g),h) = then(f,then(g,h))
```

Each displayed law is closed over its explicitly declared variable context. The associativity conclusion uses strict equality and therefore entails that both composite terms denote under its premise. Formation must not assume those terms are total on all triples.

For an executable use `then(f,g)`, the obligation is the exact interpreted `target(f) = source(g)`. If it is unestablished, reject the static use or retain a declared precondition; do not infer that endpoints differ. A separately declared runtime-checked composition may have its own result/failure contract.

This example does not require a sort family `Arrow(a,b)`, nor does expressing a category theory make the compiler's internal categorical IR a runtime `CategoryExample` model.

### 12.2 A domain that cannot be discharged by syntactic reflexivity

Suppose `p : S ⇀ S` has an unestablished domain at `a`. The expression `p(a)` is well-sorted. Nevertheless:

```text
identical syntax for p(a) and p(a)
    does not prove p(a) = p(a)
    does not prove p(a)↓
```

A theorem `x=x` in context `x:S` cannot be instantiated with `p(a)` until `p(a)↓` is established. This is the central partial-substitution regression.

### 12.3 Two sorts with one concrete carrier

```text
theory TransitionExample:
    sorts State, Symbol
    total step : State × Symbol → State

model M:
    State  ↦ Bool
    Symbol ↦ Bool
```

`step(symbol,state)` fails sorted formation even though its eventual machine arguments would have equal representations. The successful model binding does not introduce a theory-level coercion.

### 12.4 Same carrier, distinct models and evidence

`BoolAndMonoid` interprets combination by conjunction and identity by true. `BoolOrMonoid` uses disjunction and false. Sort identity is shared; model interpretation and selected operation identities are not. A certificate for one model's interpreted laws cannot be transferred to the other by matching `Bool` alone.

`CheckedIntAddition` is not substituted as a total monoid combination. With `MAX` the greatest i64, `(MAX+1)+(-1)` fails before completion while `MAX+(1+(-1))` completes. This is an operational/model mismatch, not an objection to abstract integer addition.

### 12.5 Empty graph and context preservation

A directed graph can interpret `Vertex` by a singleton and `Edge` by the empty set. Source/target are total functions with empty input domains. No edge is thereby constructed.

A judgment proved under `e:Edge` is conditional on a valuation of that context. Removing e to obtain a closed existence/definedness conclusion would be unsound. Adding a total nullary edge constructor changes the theory and makes this particular model inadmissible.

A partial nullary edge operation with exact domain `Enabled()` remains admissible in the same empty-edge model when the nullary relation Enabled is false and the operation is nowhere-defined. Changing it to total, or proving its application defined, rejects that model. In contrast, Unit remains a singleton: total `Unit → Edge` cannot exist in this model.

### 12.6 Fixed combinatorial instance and checked reformulation

As a future interoperability probe, take a finite directed simple graph with at least two vertices, no self-loops, and nonnegative integer edge costs. A Hamiltonian cycle candidate must visit exactly the original vertices and use only original edges.

A proposed encoding uses one binary decision variable for each existing edge. It requires exactly one selected incoming and outgoing edge per vertex, plus reachability of every vertex from a fixed root along selected edges. A checker for the encoding must establish that these conditions describe one spanning directed cycle, not a disjoint cycle cover. The objective is the sum of the original costs of selected edges.

The two correspondence directions map a cycle to its edge selection, and an admissible selection to the root-normalized cycle. They preserve feasibility and cost. Omitting reachability is a deliberately invalid reformulation fixture. Adding variables for absent edges as though those edges were permitted is another.

Boolean constraints, reachability, cost arithmetic, and optimality evidence are not all supplied automatically by the positive Horn core. They require the appropriate richer statement schema or a dedicated exact checker, with a checked binding to the same instance. This probe evaluates preservation and interoperability; it is not a new preview solver requirement.

### 12.7 Map guard polarity and model-admission counterexamples

Let T declare total c, partial p with exact domain D(x), and the additional law `True ⊢ p(c)↓`. Let U contain the same signature and domain axioms but not that additional law. An identity-looking translation does not establish a map T → U: a singleton U-model with D empty and p nowhere-defined violates the source law. Hoisting the conclusion guard would instead accept the tautology `p(c)↓ ⊢ p(c)↓`; the map checker must reject that weakened certificate.

Separately, let a theory demand a total commutative binary operation. Boolean left projection `m(x,y)=x` violates that law at `(false,true)`. Selecting the theory's commutativity axiom proves a conditional theorem of the theory, not satisfaction by this interpretation. The model checker must reject that circular certification route.

## 13. Conformance and adversarial cases

### SORT-TEST-001 — Required semantic fixture families

The table is a capability-indexed inventory: execute every mandatory case for the selected/admitted fragment. General-map and shared-diamond cases become acceptance obligations only when those capabilities or their behavior are relied upon; separate exploratory comparison results do not activate them for Public Language. The mandatory bounded inclusion, core logic, domain and certification cases cannot be waived by selecting a smaller test list after seeing results.

| Family | Positive case | Required negative/control case |
|---|---|---|
| Binding | Same spelling in distinct theories resolves distinctly | Foreign snapshot/sort or category-confused reference |
| Noninjective interpretation | State and Symbol both map to Bool | Ill-sorted term accepted after carrier collapse |
| Arity | Correct nullary/unary/multiple-argument mapping | Curried/tupled or product/argument-list conflation |
| Partial equality | Defined term reflexivity and valid partial congruence | Identical undefined syntax used as proof |
| Substitution | Nested capture-avoiding, fully defined substitution | Missing definedness for used or unused context variable |
| General maps | Guarded operation/relation translation with unused arguments | Dropped undefined argument makes target term/atom defined |
| Guard polarity | Conclusion guards remain in the translated conclusion | Hoisted guard turns an unproved law into a tautology |
| Guarded restrictions | `(x,D(x))` realizes exactly D; composition retains guards | Bare x substituted for the restricted operation |
| Domains | General schema-bound domain proposition with explicit checker admission | Permanent Horn-only storage or richer formula silently checked as Horn |
| Exact domains | Both directions certified | Sufficient guard mislabeled exact |
| Cyclic domains | Finite constraints retained, independent proof/model paths separately admitted | Initial automatic-domain cycle accepted as an implicit fixed point |
| Context structure | Empty-sort weakening and correctly remapped exchange/renaming | Unused-binder strengthening; sorting contexts without occurrence transport |
| Scope | Branch/model assumptions used within their context | Local equality leaks to sibling/global scope |
| Models | Bool-AND and Bool-OR with exact certificates; multiple valid witnesses in one policy-bound effective disposition | Carrier-only matching, wrong-model evidence, circular certification, conflicting dispositions or unvalidated witness aggregation |
| Model eligibility | Semantic-only use and separately eligible executable use | Missing realization deferred past executable specialization admission |
| Many-sorted projection | Explicit M.State and M.Symbol | Unbound generic M.Carrier inferred for a many-sorted model |
| Inheritance | Required single-parent Semigroup-to-Monoid inclusion and reduct; coherent shared diamond only if admitted | Missing bounded inclusion, dropped inherited domain/law, separate instances merged, or unsupported/incoherent diamond accepted |
| Empty carriers | Edgeless graph and nowhere-defined partial nullary edge operation | Dummy edge, dropped empty context, total empty constant |
| Unit | Fixed singleton and sealed inhabitant | Unit treated as an empty interpreted theory sort |
| Realization | Explicit failure/resource/usage contract | Checked Int or bounded Rational treated as total algebra |
| Erasure | No runtime Sort/proof object, retained applicability | Domain obligation erased before discharge |
| Proof validation | Finite shared acyclic proof in exact contexts | Cycle, dangling node, stale substitution, forged builtin |
| Interruption | Stop before the targeted expensive operation | Earlier unrelated failure used as apparent protection |
| Identity and receipts | Two proofs, one statement/result, distinct evidence/receipts | Proof bytes rename result; timeout becomes a semantic refutation |
| Resource observations | Real zero distinguished from unavailable/inapplicable | Missing metric replaced by zero; retries evade the parent ceiling |
| Instance preservation | Cycle encoding with connectivity and equal cost | Cycle cover, added edge, changed objective/closed-world/overflow policy |
| Counterclaims and guarantees | Exact countermodel, bound, feasibility and optimality schemas | Entailment counterexample relabeled as fixed-instance infeasibility |
| Reference scope | Bundle-, theory-, instance- and kind-bound IDs | Same local numeric ID replayed in another domain |

The eventual W2 Public Language source conformance additionally requires a nontrivial partial-domain vertical: a source theory with two sorts or a meaningful interpreted domain relation/operation, complete local model interpretation, and one statically established call that specializes, erases accepted evidence and executes through the mandatory pipeline. The same operation with a false domain must reject; a domain not established under the selected checker/profile must also reject without being mislabeled mathematically false. Wrong-model or stale actual-argument evidence must not discharge either call. This is a later compiler feature gate, not an entry condition for the isolated design-validation task.

### SORT-TEST-002 — Independent evidence and capacity

Known-answer mathematical fixtures and malformed-input tests must be independent of the production census or search procedure whose result they check. A producer/checker agreement test alone does not exclude a shared mistake. A finite reference-model evaluator should exercise strict partial semantics and empty carriers; it is a separate test oracle, not a required runtime backend.

Measure at least signature size/arity, inherited-view size, proof nodes and edges, maximum context/substitution depth, repeated-use count, canonical output growth, live retained storage, and actual check work where relevant. Applicable evidence reports the target's four ledgers: logical content; physical retained/temporary/peak-live storage; executed work; and charged budget. Every metric names its units, scope and method, distinguishing measured/charged values (including real zero) from `Unavailable(reason)` and `NotApplicable(justification)`. This is not a requirement for four universal telemetry subsystems; required unavailable evidence blocks its claim, while genuine inapplicability must be justified. Nested attempts, rejected candidates and retries follow the parent aggregation contract.

Cold and reuse-enabled runs retain distinct receipts and exact applicability. No performance target is invented from literature claims or from an old R1 fixture count.

Semantic correctness and source-to-executable profile conformance are separate gates. A host-constructed theory fixture does not prove source syntax, generic integration, or production reachability. A completed public claim requires the existing mandatory verticals; research probes cannot stand in for them.

## 14. Design comparison and component selection

### SORT-SELECT-001 — Falsifiable selection

This draft makes the partial-operation candidate explicit enough to test against the recovered kernel and a restricted dependent alternative. Compare presentation, checking, and execution separately. The evaluation may retain, adapt, replace, or defer individual components.

Hard correctness gates precede speed comparisons: preserve sortedness, definedness, substitution, assumptions, model interpretation, scope, and relevant executable behavior. Then compare expressive adequacy, diagnostics, trusted implementation size, proof burden, capacity, migration, and future research interoperability.

A dependent frontend is a later possible adapter only if its elaboration is shown to preserve admitted judgments, binding, domain conditions, and interpretation—not merely successful examples. This draft neither implements that adapter nor promises equivalence of arbitrary generalizations. [R4]

The comparison must include category composition and the fixed-instance reformulation probe, not only today's simple monoid tests. It must not discard existing valid evidence or treat existing implementation answers as infallible where a versioned semantic change is intentionally under review.

## 15. Roadmap placement and implementation stages

### SORT-ROAD-001 — Existing gate shape retained

The following is a projection of the reviewed roadmap, not its complete prerequisite graph; W2-STDLIB requires both branches, and W2-PREVIEW retains its other registered prerequisites:

```text
W0-C substrate
    → W2-ID program-local identity
    → W2-ALG local static theories/models
    → W2-GEN constrained generic specialization
    → { W2-AVS, W2-VF }
    → W2-STDLIB
    → W2-PREVIEW
```

W2-ID keeps its broader AVS/generic identity duties. The theory/signature work is a named slice, not a replacement for that gate. W4 global MasterGraph/Lean integration must not be a prerequisite for local static models. Foundation does not acquire the entire W2 theory language. [B2]

### 15.1 Bounded deliverables

| Stage | Deliverable | Does not establish |
|---|---|---|
| Design selection before source integration | Candidate judgments, finite probes, component decisions, migration inventory | Authority to replace production/frozen components |
| W2-ID slice | Consume approved per-component dispositions; implement/version-bind selected declaration/presentation/reference identity | Model satisfaction, domain validity, map soundness, evidence eligibility, executable authority |
| W2-ALG formation | Supported sorted signatures, terms, domains, propositions, effective views | Truth of axioms or accepted model evidence |
| W2-ALG interpretation | Complete model cores, exact obligations/certification, deterministic selection | Ordinary source-to-native completion |
| W2-GEN integration | Exact model/parameter binding and discharge or explicit propagation of conditions | New runtime dictionaries or dependent types |
| Owning conformance gates | Source-level positive/negative verticals and scoped resource evidence | Unrelated advanced theories, solvers, or later profiles |

Formation and interpretation may be ordered sub-checkpoints within W2-ALG; no new global registry gates are introduced here. The accepted design-validation result and selected component/migration dispositions are inputs to this foundational successor's A0-IMPACT/A0-ADOPT decision before W2-ID, not implementation work deferred into W2-ID or an unregistered gate deemed passed. The owner must select the actual minimum supported theory/checker fragment before results are chosen. The design probes are not automatically extra Public Language operations.

The future `LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md` owns the W2 executable contract: source forms, binding/sorted formation, domain elaboration, model cores, law/domain certification and policy, bounded inclusions/reducts, local selection, specialization interface, static erasure and compile-fail/source-to-execution verticals. This focused document remains the candidate semantic basis, not a substitute executable contract. Its eventual semantic authority requires the coordinated adoption above.

The existing R1 repair remains independent under its frozen authority. Source-changing work for this proposal requires its own bounded authorization and exact base/input identity. An absent tooling lane is a reason for an explicit plan, not permission to broaden the router silently.

## 16. Required overall-spec adjustments

The coordinated review target refines existing requirements; its generated clause-delta inventory records text and interpretation impact. The draft.2 impact map remains historical design evidence, not a permanent allocation of its four provisional TARGET labels. The essential adjustments are:

- make theory sorts, explicit mathematical domains, and the selected partial-logic profile normative concepts without creating runtime sorts;
- distinguish strict partial equality from generic equality/conversion and protect empty-context substitution;
- require complete model/domain certification separately from executable and transformation authority;
- carry domain obligations through the existing resolution/specialization/erasure/audit boundaries;
- define checked theory translation, proof scope, and fixed-instance versus model-construction claims;
- update the semantic charter/kernel/schema, relevant W2 contracts, interpretation-dependency inventory, and profile/conformance maps through a versioned proposal.

This is more than renaming a type category. New partial-term semantics and empty-carrier assumptions can change interpretation even where a requirement's local text is retained. They cannot be installed by changing a roadmap paragraph alone. Existing accepted Draft.5 and Batch A bytes remain immutable evidence.

## 17. Open decisions and acceptance gates

### 17.1 Explicitly unresolved implementation choices

| Question | Default in this draft | Required decision before the affected implementation |
|---|---|---|
| Exact published logic/rule encoding | Named profile, structural rules and fixed Unit semantics | Versioned proof format, Unit builtin encoding, rule-by-rule soundness review, decoder trust |
| Empty-carrier migration | Empty-capable semantics | Audit existing assumptions and define explicit adapters/rejections |
| Automatic cyclic domains | AcyclicDomainDependenciesV1 rejects unsupported cycles on the automatic path | Any extension requires its own checking argument; finite constraints/proofs are not globally prohibited |
| Persistent declaration scheme | Existing schemes preserved in their old domains | Select successor identity/edit policy and cross-version transport |
| Admitted structural signature expressions | Preserve broader interface; bounded advertised fragment | Exact constructor/parameter semantics needed by the chosen W2 scope |
| Executable domain-carrying interface | No silent runtime fallback | Callable/precondition/region binding and erasure contract |
| General theory translations | GuardedTermMapV1 reference equations; symbol-only subset allowed | Finite encoding, composition/preservation proof, supported carrier adapters and certificate format |
| Search/normalization implementation | Replaceable and bounded | Concrete algorithms, rule policies, measurement thresholds |
| Initial public support set | Existing first-order public obligations preserved | Named law/evidence fragment and required verticals before testing |

These are not placeholders permitting discretionary semantics at implementation time. Each unresolved item blocks only the consumer that needs the missing decision, unless it exposes a conflict in the foundation itself.

### 17.2 Design-validation package: the next separately authorized task

The next uncertainty is preservation of the specified semantics, not another broad language redesign. A design-validation task must pin its input versions, finite rule/encoding subset, reference domains, resource limits and comparison criteria before producing results. It is not production implementation permission.

| Work item | Required artifact and exit evidence |
|---|---|
| A — Formal core | Exact syntax, contexts, sorted judgments, strict definedness/equality, relations, Horn sequents, substitution, domains, models and builtin rules |
| B — Soundness argument | Logic, selected bounded inclusion/reduct/coherence and certification arguments with all hypotheses; full GuardedTermMapV1 translation/composition only if selected/admitted; unresolved required lemmas block acceptance |
| C — Reference checker | Tiny isolated evaluator/proof checker; no parser/compiler integration, optimizer, global authority or production path |
| D — Adversarial crucibles | Execute §13 cases independently of producer bookkeeping, including context exchange, domain cycles and certification cycles |
| E — Comparative disposition | Recovered kernel, selected partial-Horn candidate and a bounded dependent alternative assessed per component: RETAIN / ADAPT / REPLACE / DEFER, with semantic reason, obligations, migration and capacity evidence |

A finite obligation matrix binds each theorem, rule, fixture and measurement to its exact semantic profile and selected component. Distinguish mandatory bounded inclusion/reduct obligations from conditional general-map obligations. A shared encoding alone does not activate general semantics; any general-map behavior actually relied upon, including internal-only behavior, must enter the proof/validation closure. Unsupported behavior must be rejected at the profile boundary, not assumed unused. No completed optional result compensates for a missing mandatory lemma.

Three soundness layers MUST remain separate:

1. **Logic soundness:** for the admitted rule fragment, `T; Γ | Φ ⊢ Ψ` implies validity in every admitted partial model of T under every valuation of Γ. The proof includes partial substitution, structural context rules, Unit, strictness and exact-domain axiom interpretation. Theory constraints are hypotheses, not model-certification shortcuts.
2. **Translation soundness:** first establish signature/domain/law and satisfaction preservation for BoundedTheoryInclusionV1, its derived model reduct and any admitted composition/coherence cases. Full GuardedTermMapV1 has the following additional obligation only when selected/admitted: for a validated `F:T→U`, every admitted U-model M and translated valuation ρ induce a specified reduct `F*M` and corresponding valuation ρ′. If t translates to `(e_t,G_t)`, t denotes in the reduct iff `G_t` holds in M, with the corresponding value given by `e_t`. For each admitted formula φ, `F*M,ρ′ ⊨ φ iff M,ρ ⊨ F(φ)`. Establish the sequent/derivation preservation consequence without hoisting conclusion guards. State and prove guarded-map identity/composition and the substitution/translation lemma separately; no bare-expression shortcut or canonical-byte associativity is assumed.
3. **Compiler realization boundary:** later admitted mathematical authority must become exact executable obligations without inventing effects, runtime failure permissions, duplication or resource behavior. No formal native/compiler proof is required by the isolated reference phase, and the first two results cannot be cited as one. Identify the later owning contracts and required vertical evidence.

For term preservation, the carrier identifications and valuation transport are those of the admitted nondependent map fragment; do not generalize the theorem to unsupported dependent or structural adapters. State semantic validity and finite checked derivability separately; semantic equivalence does not provide a decision procedure.

Model certification also requires an independent satisfaction argument and a complete dependency-DAG acyclicity check. Acyclicity alone is not truth. A model may be checked by admitted exhaustive finite semantics or by another exact evidence method, but its own uncertified laws remain unavailable as evidence of its satisfaction.

Finite exhaustive tiny-model evaluation is independent counterexample/test evidence, not a proof of soundness for all admitted models or a replacement for the rule/translation argument. A failing fixture or unresolved required lemma yields a bounded negative/incomplete disposition and blocks semantic adoption of that affected fragment; it does not trigger automatic weaker semantics. Counterexamples may reopen the exact affected clauses. We do not require an impossible guarantee that future reasoning can never find a defect—acceptance is exact evidence under explicit hypotheses/trust and versioned review.

Use hard semantic gates before performance rankings. A candidate failing required expressibility or soundness fixtures cannot win by speed. For surviving candidates, compare trusted surface, canonical growth, checker time, logical/work/storage/charged metrics, diagnostics and migration cost. Report unimplemented/unproved checks honestly; no numerical score can waive a missing correctness obligation.

### SORT-ACCEPT-001 — Entry to implementation

Before semantic adoption of the affected foundational successor, accept the applicable formal/reference validation result, select per-component dispositions, prepare the exact coordinated Charter/Kernel/schema successor payload and approve derived-contract/prior-evidence migration dispositions. The result must cover required soundness obligations, not merely promise to investigate them. Design-direction approval alone authorizes only its separately bounded validation task.

Before replacing or exposing successor machinery, additionally approve the owning executable contract and bounded implementation directive, exact source/base census, selected identity/encoding policy, admitted source/logic profile, executable-domain interface, negative/source-vertical tests and resource conditions. W2-ID consumes the approved selection; it is not the architecture-selection authority.

No broad claim of a formally verified compiler, complete theorem prover, decidable arbitrary equality, universally consistent theory library, or general optimization solver follows from this draft. It specifies what evidence must mean and where it may be used.

## 18. Source basis and reference inventory

### 18.1 User-supplied design inputs

These inputs are design arguments, not installed authority. Later recommendations in this draft are labeled as proposals where they choose details the inputs did not settle.

| Ref | Supplied material | SHA-256 |
|---|---|---|
| U1 | `Pasted markdown(20260907-223735)(1).md` — nondependent working preference; explicit conditions; comparative evaluation | `f37acc7b6dd3bf1b437cb6665892939122f23bc0679fcfaeb5e1acd73c72004d` |
| U2 | `Pasted markdown(20260907-225450).md` — leading partial-Horn hypothesis; long-run fidelity; fixed-instance and guarantee boundaries | `4c193231f1136f3063ed3321339f9a056a96b05c607708fc3180e8710f0cc9db` |
| U3 | `Pasted markdown(20260907-220505).md` and the quoted Codex assessment — design-first candidates, actual-versus-schema distinction, dependent interpretation costs | `6a64ffc4a37434a322fbc4681941b98f10539d1c58ae4cdc5e0a99510ca33d8e` |
| U4 | `Pasted markdown(20260907-213308).md` — declaration/reference/interpretation distinctions and noninjective sort mapping | `9dc4a631e6e48f67bf21264efa5dbe840fb8486884fc058a13497f7eba8bd23e` |

U4's suggestions about reorder-stable keys and law-to-evidence shorthand are not adopted without qualification; §§2, 5, and 8 state the corrected draft choices. U1–U4 filenames/hashes and the historical archive extraction claim below are retained draft.1 provenance, not newly reproduced artifacts. Draft.2 additionally used the two then-current attached discussions and targeted read-only source inspection; it does not claim a complete implementation census.

This finalized review candidate incorporates the subsequent two owner-supplied reviews: `2c64215c-51fd-45e7-bee3-0466da2c655b/pasted-text.txt` (SHA-256 `49349dd5012ca8316b487e3d575aff460d03ea2322c5d0fbaf039f151aa6d559`) and `091e70e2-87f3-4def-b853-1542bb54313a/pasted-text.txt` (SHA-256 `a54f57ad2858c5cac3dced74f1f9b75e2c92f62fc97f0a7402e372067db601a5`). Their bounded context, domain, certification and layered-validation refinements are recorded in §§1.2 and 17.2. They are review input, not new adoption or proof evidence.

This review correction also incorporates the coordinated-set reviews `344b5308-226a-4097-99e4-149a015ff0e3/pasted-text.txt` (SHA-256 `68d82ee1dc343ad5134ea4ae27eddc9990089b7ddd27bc00a4ddf077e62401cf`) and `07270f63-e502-4bb0-b507-24015f74991f/pasted-text.txt` (SHA-256 `32270c51859738db3c8d7192a114d1a0b6914e20403e32a2fda909732fa32836`). The corrected adoption sequence, bounded inclusion minimum, executable-contract ownership and multiple-witness dispositions address B1–B5/H1–H5. The external findings ledger separates documentary closure from still-unestablished validation and implementation evidence.

### 18.2 Reference documents

- **B1:** Reviewed target v0.4.0-draft.5, exact hash in the header. Decisive clauses: TARGET-ENTITY-004/005/006; GEN-001/003/004; SEM-004/005/006/007/010/011; CORE-002/004/008; PIPE-004/005/007/008/009/011; OPT-003/008/009; CHECK-001/002/003/007/008; COST-001/002/003; EVOL-003.
- **B2:** Reviewed roadmap `LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.3-draft.3.md`, SHA-256 `1946a380fffb065179146578d7f5d0857647539cf4e720346d72bb041f9af3c1`; gate registry SHA-256 `bdfafcd38075f45f58aca7c222dfbd927a78a4e854d876db2e3956841bde8906`; profile map SHA-256 `4476159b4681171cfdfdcb382fc24abfc85a4ee57fabebdbbf5ad28e9062a1fb`.
- **B3:** Recovered `semantic-specification-v1.md` and `mastergraph-schema-v1.md` v1.2 material in `Pasted text(20260815-063728).txt`: separate theory sorts/parameters, strict source arity, proposition binding, owner-relative bundles, model-core/certification separation, and parent-to-child inclusion/model reduct. This is recovered document evidence; fuller schema sketches are not claims of full current implementation.
- **B4:** `SEMANTIC_IDENTITY_SUBSTRATE_SPEC.md`, captured in the accepted package; SHA-256 `b7894995c3ef863fb2a59de7abe7db42b21748297c421b5aacee08ba0fbb56c1`.

B1, B2, and B4 bytes were read from the accepted Batch A archive `Loom-Batch-A-r2-final-review.zip`, SHA-256 `e2c560bbfd2eb26be8352461fa89e05eac6619ca63bcd1b4b29eedec0fd71772`. That is draft.1's recorded extraction provenance. For draft.2, the target, roadmap and gate registry were additionally checked against matching live file digests; this does not establish a fresh adoption decision or transfer conformance evidence.

### 18.3 External mathematical references

External references inform the proposed semantics. None is an implementation dependency or independent verification of this specification.

- **R1:** Erik Palmgren and Steven Vickers, *Partial Horn logic and cartesian categories*, Annals of Pure and Applied Logic 145 (2007), 314–353; author-hosted preprint, §2 and the category example. URL: `https://sjvickers.github.io/partialalgebras.pdf`. The relevant contribution is partial definedness, strict equality, contextual substitution, and an empty-carrier-aware formulation. Loom's proposed rules and guarded-map adaptation still require their own soundness review.
- **R2:** Martin E. Bidlingmaier, *Algebraic Semantics of Datalog with Equality*, arXiv:2302.03167v3, §§4.1–4.3. URL: `https://arxiv.org/html/2302.03167v3`. Its distinction between epic partial-Horn and conclusion-variable extensions motivates explicitly stating Loom's own fragment and separating fixed-instance checking from model generation.
- **R3:** Jacques Carette, Russell O'Connor, Yasmine Sharoda, *Building on the Diamonds between Theories: Theory Presentation Combinators*, arXiv:1812.08079. URL: `https://arxiv.org/abs/1812.08079`. Theory composition depends on specified maps; it is not inferred from names alone.
- **R4:** Owen Lynch, Kris Brown, James Fairbanks, Evan Patterson, *GATlab: Modeling and Programming with Generalized Algebraic Theories*, arXiv:2404.04837v3, §§2.3 and 3.2. URL: `https://arxiv.org/html/2404.04837v3`. Dependent and partial-operation presentations are alternatives; readability and implementation tradeoffs do not by themselves decide Loom's foundation.

For the draft.2 baseline, R1 §2 and R2's evaluation/profile discussion were inspected directly. R3's author/version/abstract and R4's published text were checked for background scope; no equivalence theorem is claimed to verify Loom's chosen map profile. Referenced literature is evidence about the design space, not approval of this implementation-free draft.

**Verification status of this deliverable:** finalized prose and coordinated documentary checks only. The review-package inventory binds the exact output files and unchanged adopted predecessors. The current revision uses the already inspected mathematical references and the two supplied final reviews; it adds no claim of fresh mathematical verification. No Rust changes, Cargo tests, kernel prototype, formal soundness proof, conformance transfer, adoption, or Git mutation was performed.
