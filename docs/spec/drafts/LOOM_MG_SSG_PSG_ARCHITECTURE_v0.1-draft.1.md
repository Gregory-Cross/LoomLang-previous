# Loom’s Mathematical Knowledge Architecture

## MasterGraph, Session Structure Graph, and Program Structure Graph

**Version 0.1-draft.1 — speculative specification for design selection**

**Status: proposed architecture; not adopted, implemented, or formally verified**

Working revision: 12 September 2026; boundary-refinement review and Draft9 import/memory connections retained, with a dated Draft10 working-set clarification; maintained as one evolving draft.

MasterGraph is the mathematical library Loom can draw upon. The Session Structure Graph determines what part of that library is available in a particular environment. The Program Structure Graph records the mathematics a particular program actually selects, introduces, instantiates, and needs to justify its behavior. These are three different responsibilities. Their separation allows the library to become encyclopedic without making every compilation encyclopedic.

This draft specifies that separation, the common semantic vocabulary beneath it, and the checking boundaries between representation, evidence, and executable use. Its long-term horizon includes faithfully retained Lean Mathlib and ecosystem mathematics. Its first implementation horizon remains the separately selected, much smaller Loom profiles. Describing a future capability here does not add it to the current compiler’s admitted language.

The main text is intended to be read in order. It begins with one small example, develops the three scopes and their objects, follows a program through resolution and justification, and only then addresses persistence, queries, and implementation alternatives. The appendices collect the record vocabulary, relationship contracts, design probes, and source references for later lookup.

### How to read decisions in this draft

**Proposed rule** introduces a requirement this draft recommends adopting if the architecture is selected. Ordinary explanatory text defines the concepts and consequences of those rules. **Design alternative** identifies an unresolved choice; it is not a license to mix incompatible options without choosing a profile. **Example** is illustrative mathematical or record notation, not approved Loom source syntax. **Existing boundary** identifies a constraint carried forward from the supplied Foundation documents rather than a new design decision.

The supplied architecture reviews are design inputs, not instructions to implement or adopt every suggestion. The latest review tightens admission timing, dependency coverage, abstraction, and publication without adding another graph. The earlier MasterGraph reassessment supplies implementation-pressure hypotheses, not newly reproduced defects. The Foundation-1-R1 documents supply the current local-algebra, identity, and publication boundaries. New synthesis and options in this document are proposals, not statements attributed to those sources. Exact input identities appear in Appendix E.[^S1][^S2][^S3][^S7][^S8]

This document does not supersede the adopted Foundation payload, change a frozen identity grammar, close a roadmap gate, or authorize a source repair. In particular, it does not expand the current finite-evidence policy, change the predecessor R1/W1 lane, or reopen production execution before its required compiler phases exist. Historical `PROPOSED` labels inside immutable Foundation files must still be interpreted through their later adoption record; this new draft has no such adoption.

### Reading map

| Question | Start here |
| --- | --- |
| What are the three graphs, and why are they separate? | [The running example](#2-a-running-example-two-lawful-boolean-models) and [scope ownership](#3-the-three-scopes-and-their-lifetimes) |
| What do structures, expressions, and imported mathematics mean? | [Semantic vocabulary](#4-structure-relation-and-sort-organizing-concepts-not-three-unchecked-tags) through [foreign foundations](#6-retaining-foreign-mathematics-without-changing-its-foundation) |
| How does a program obtain a justified mathematical commitment? | [Sessions](#7-constructing-a-session-environment), [resolution](#8-resolution-selection-requires-more-than-discovery), and [PSG sealing](#9-building-and-sealing-the-program-structure-graph) |
| How can knowledge and compiled modules be reused? | [Evidence](#10-evidence-establishes-a-claim-under-assumptions) through [identity and lifetime](#13-identity-and-lifetime-what-changes-when-something-changes) |
| What is stored, recomputed, or left open? | [Publication](#14-storage-and-publication-follow-the-owning-scope), [queries](#15-queries-caches-and-resource-permission), and [design choices](#17-open-implementation-choices-and-how-to-decide-them) |

The revised proposals concentrate on guarantees at the boundaries, not a larger catalogue of mathematical node kinds. In particular, an immutable artifact, a currently admissible proof, and a live permission to use it are deliberately different objects. The choices still needing reviewer selection are summarized in §17.8.

---

## 1. What the architecture is for

A compiler can know the shape of a value without knowing which mathematical interpretation the programmer intends. Two Boolean operations can have identical input and output value spaces while differing completely in meaning. Conversely, two distinct abstract sorts can have the same concrete carrier without becoming interchangeable. Loom needs somewhere to retain those distinctions, together with the evidence and interpretations that make them useful.

A large mathematical corpus creates another problem. It may contain several versions of a theorem, alternative proofs, incompatible assumptions, multiple models of one theory, and mathematics the current compiler cannot execute. A useful corpus cannot discard everything that is not immediately executable. A safe compiler cannot treat everything in the corpus as immediately usable.

The architecture therefore separates three questions. MG asks what material exists in the managed corpus. SSG asks what material the session may consider under its pinned environment. PSG asks what mathematics the program has committed to and what remains necessary to justify that commitment. Evidence admission and execution authorization answer further questions; none follows from graph membership alone.[^S1]

**Proposed rule.** Scope and authority are independent dimensions. A record’s presence in MG, SSG, or PSG does not establish its truth, model satisfaction, proof admission, or executability. Every consumer requires the exact checked guarantee appropriate to its task.

The word *graph* describes navigable relationships, not a commitment to one generic graph object. Declarations have ownership and dependency graphs. Expressions have ordered, binder-aware structure. Proof applications have several premises and a conclusion. Resolution decisions refer to environments, candidate scopes, and policies. These representations may share immutable storage, but they do not share one undifferentiated validation rule.

This is also why the design does not make MasterGraph a compiler execution graph. Surface syntax, categorical program composition, callable topology, effect equations, SSA values, and physical ownership plans retain their existing owners. PSG supplies exact mathematical references to those structures; it does not absorb them.

## 2. A running example: two lawful Boolean models

Suppose the corpus contains a Semigroup presentation with one sort, `Element`, one binary operation, `combine`, and associativity. It also contains two named interpretations over the Boolean value space. In one, `combine` means AND. In the other, it means OR. Both satisfy the presentation, but they are not the same operation and must not be selected interchangeably.

These names are illustrative references to the selected Boolean examples, not new source syntax. The current Foundation already distinguishes the AND and OR models, requires explicit or uniquely eligible selection, and separates mathematical certification from code/table realization.[^S4]

A session initially imports only the named AND model into its implicit-candidate scope. A program asks for a Semigroup operation over its Boolean interpretation. Resolution may select AND after establishing eligibility and uniqueness within that exact scope. PSG retains the selected model and operation as mathematical dependencies. Its justification records why the selection was admissible, including the scope in which alternatives were excluded.

Later, OR is published elsewhere in MG. The existing session does not change. If the user explicitly extends the session to include OR in the relevant candidate scope, the new environment has two eligible models. The old implicit choice is no longer justified for a new resolution request. Existing fixed bindings do not silently turn into OR, and registration order does not decide the ambiguity.

Now suppose a proof of AND’s associativity is replaced by another acceptable proof of the same claim. The selected mathematical model need not change. The justification inventory does change. If the replacement uses an additional axiom, admissibility depends on whether the session’s policy permits that selected proof; the stronger proof must not contaminate an independent weaker proof merely because both are stored.

Finally, suppose an implementation advertised as AND actually computes OR. A model-law check alone cannot reject every such substitution, because OR is also associative. Realization must compare the implementation with the exact selected interpretation. Only after that correspondence and the relevant operational obligations are established may the compiler authorize execution or a transformation that uses the model’s laws.

The remainder of the specification makes these apparently simple behaviors structural rather than conventional.

## 3. The three scopes and their lifetimes

### 3.1 MasterGraph: the versioned corpus

MG owns the managed catalogue of reusable mathematical material. Its contents can include theory presentations, definitions, interpretations, theorem statements, proof artifacts or references, translations, construction specifications, algorithm contracts, and provenance. It may retain material from several foundations and several package revisions at once.

“Contains all of Mathlib” means that the architecture can retain and identify the declarations, expressions, proof material, dependencies, and relevant environment data in selected versioned Mathlib environments. It does not mean enumerating every element of an infinite mathematical object, computing every consequence of its axioms, or admitting all retained content into one consistent theory.

MG may be physically federated across local stores or package repositories. Federation is an implementation option, not a requirement that ordinary compilation use a network service. A local package collection can provide the same abstract corpus interface.

A catalogue snapshot identifies an exact set of package and record versions. Adding a package publishes a new catalogue state. Existing snapshots remain immutable. The provenance of a retained declaration records where it came from; the declaration does not acquire mathematical authority merely because its source was prestigious or its package was signed.

### 3.2 Session Structure Graph: the pinned environment

SSG owns an immutable environment for a compilation or investigation. It binds selected packages, import and visibility rules, supported semantic and translation profiles, resolution policy, and evidence-admission policy. The environment describes what is *available*, not what a relevance algorithm has proved potentially useful.

Availability, implementation support, and eligibility for a particular query are separate views. A theorem may be available but outside the current translation profile. A model may be supported but not eligible for a requested operation. A proof may be checked in its source foundation but rejected by the session’s assumption policy.

SSG membership is also separate from memory residency. An environment can pin a large package without loading all its proof bodies. Loading an already available record does not change the environment identity. Adding a package, changing a visibility rule, or changing an admission policy creates a new revision.

A session can serve several modules or successive interactive requests. Each request identifies the revision it consumes. A research tool may suggest enlarging that environment, but it cannot enlarge the compiler’s scope silently while resolution is in progress.

### 3.3 Program Structure Graph: the program’s mathematical commitment

PSG owns program-local mathematical declarations, exact selected imports, admitted instantiations, and the required dependencies of those selections. It is not a literal subset of SSG. A program can introduce a theory, model, or claim that has never existed in the global corpus. Such content can be used locally without first being published into MG.[^S1]

A sealed program structure artifact has three linked components. Its **mathematical core** describes selected mathematical meaning. Its **justification bundle** contains the evidence, translations, model-admission results, and use relationships supporting that meaning. Its **resolution and validation provenance** binds the relevant environment and checking attempts. These components can have separate roots so that a new proof does not necessarily rename the mathematical program.

Here “contains” means logical inclusion through exact typed references, not necessarily physical containment. Referenced payloads may be inline, separately addressed, bundled, or fetched under the artifact’s declared availability contract. A PSG can bundle a reusable justification for offline validation without changing its original owner. Whether that evidence can be omitted from mathematical-content identity depends on the foundation and consumer: a witness whose selected data affects the result is a semantic dependency (§10.2).

An incomplete builder may contain unresolved obligations. A sealed result must state what guarantee it establishes: a formed mathematical module, a justified module interface, or a complete mathematical-use bundle for a specified compiler consumer. A single `complete` Boolean is insufficient. None of those guarantees automatically constitutes backend authorization.

### 3.4 Reasoning workspaces are not a fourth authority tier

Mutable proof search, e-graphs, conjectures, tentative translations, rankings, and failed candidates belong in separate workspaces. A workspace reads exact snapshots and proposes results. A checker may admit a result for a program, and a separate publication policy may later admit reusable content into MG.

The workspace does not become SSG simply because it belongs to a session. SSG is the declared environment; the workspace is work performed within or against that environment. This separation preserves useful unsuccessful and speculative work without making it part of the program’s mathematical commitment.

**Proposed rule.** The three scopes have distinct construction and publication interfaces. They may share records, but an API must not substitute one scope for another through a runtime flag on a mutable universal graph.

### 3.5 A lifecycle with separate publication points

The following transitions explain ownership; they do not prescribe additional compiler passes. A request may perform several privately before publishing its result.

| Transition | Reads | Produces or may publish | Does not publish implicitly |
| --- | --- | --- | --- |
| Retain or validate a mathematical package | Exact package inputs and dependencies | A new MG package/catalogue root with its named retention or validation guarantee | Session imports, program choices, or executable authority |
| Construct or revise an environment | Exact packages, visibility, profiles, and policies | One SSG revision | New mathematics or previously resolved program bindings |
| Form and justify program mathematics | One SSG revision, local scope, and checked results | A PSG artifact sealed for a named consumer | Global theorems or backend permission |
| Explore a proof or transformation | Pinned facts and a problem | Private candidates or checked results returned to a caller; no scope root | Any MG, SSG, or predecessor-PSG mutation |
| Export a reusable local result | An exact claim, its context, selected evidence, and export rules | A separately checked package candidate, then an MG root if admitted | A context-free version of the original claim |

Shared storage does not collapse these transitions. Publishing bytes makes them retrievable; publishing a root establishes membership in its scope; validating a named guarantee makes a particular consumer entitled to rely on it. A package can be retained without being admitted for proof use.

These are also separate transaction boundaries. A compound command declares whether it coordinates publication or permits independently committed actions with a partial-success report. A later PSG failure does not implicitly roll back an earlier MG import. The exact failure and concurrency contract is developed in §14.2.

<a id="archive-session-runtime-memory"></a>
### 3.6 Memory residency is not another authority scope

The [Draft9 recovery companion](../../research/recovery/lean-import-and-memory-contracts.md#memory-planes)
distinguishes three practical memory planes without adding a fourth graph.
Immutable mathematical archive content includes terms, proof bodies and exact
references. Session working memory includes decoded nodes, indexes, candidate
sets and private search state. Executable runtime memory contains values whose
use is governed by Loom's separate ownership and ABI contracts.

These are not MG, SSG and PSG under new names. SSG can pin nonresident archive
content, PSG can reference a selected proof, and both can use recomputable
indexes. Evicting an index or cold proof body need not change the mathematical
subject. A relying replay nevertheless needs exact recoverable evidence and
its environment/checking policy, or remains unavailable. A dependency index is
not a replacement proof; borrowed archive views retain their backing lifetime.
Sharing one open expression node also does not make binder-dependent operations
context-free. Full identity/collision handling and the selected resource bounds
remain required even with compact DAG storage.

This permits useful archive and cache engineering without first selecting a
universal runtime RC/arena policy. It likewise prevents a storage choice from
granting semantic duplication or changing the program's selected mathematics.

**Draft10 reassessment, 12 September.** A disposable index is not the sole
unpublished copy of a new session-local mathematical result. Before dropping
that copy, account for durable publication, another accepted recoverable support,
or explicit loss of later availability under the chosen retention policy.
Mathematical truth does not change with residency. A relying fresh-check request
may need evidence that an already admitted conclusion-only use does not.
Small exact-claim evidence portfolios can retain different support and cost
alternatives without introducing another MG or mutable truth store.

Scope-sensitive operations use their actual context/support projection; this
does not require every context-independent decoder or closed-term cache to key
on the whole session. Immutable open syntax may be shared while its checked
judgments remain context-bound. These are informative refinements of the
existing query, admission and publication boundaries, not three new allocators
or an implementation mandate. The [incremental-answer companion](specification-suite/compiler/checking-summaries-and-incremental-answers.md)
develops the alternative-support and changed-request examples.

## 4. Structure, Relation, and Sort: organizing concepts, not three unchecked tags

The proposed public vocabulary remains centered on structures, relations, and sorts. It helps avoid a built-in storage class for every mathematical topic. `Monoid`, `MetricSpace`, and `Category` should ordinarily be library presentations or constructions, not new branches in the persistent-store skeleton.

However, three labels do not define a checking kernel. A proof stored as a Structure with a Relation called `proves` is not valid until the relevant proof rules, premises, substitutions, and assumptions are checked. If these labels have enforced special semantics, those semantics are the additional distinctions the schema still needs. If they do not, they are annotations.[^S2]

*Desugaring* must therefore be distinguished from *encoding*. A convenience notation for a theory can desugar to explicit sorts, operation symbols, relation symbols, and laws under a meaning-preserving elaboration. A serialized Lean proof placed in a generic record is an encoding; it does not transfer proof-checking authority to Loom’s partial-Horn checker.

**Proposed rule.** Domain-specific mathematical subjects are expressed using reusable presentations and constructions. The trusted semantic vocabulary retains explicit roles for declarations, binding, expressions, interpretation, judgments, evidence, mappings, and realization. A new mathematical subject usually adds library declarations. A new form of judgment or checking semantics requires a versioned profile extension.

A **SortDeclaration** introduces an abstract domain within an identified theory. A **ValueSpace** supplies semantic values used by an interpretation. A **ModelCore** records how the sorts and symbols are interpreted. The claim that this interpretation satisfies the theory is separate. Two sorts interpreted by Bool remain different sorts; two declarations with equal mathematical content remain different declarations unless an explicit identity rule says otherwise.

An **OperationSymbol** names an abstract operation with ordered arguments, a result sort, and a definedness contract. A **RelationSymbol** names a predicate over ordered arguments. Their concrete interpretations differ from their declarations. In a supported set-based profile, an operation can be represented by a functional relation, but its functionality and exact domain remain obligations. The general categorical substrate is not universally reduced to ordinary set relations by this document.

A **mathematical relation** is also not the same thing as a **storage relationship**. The relation `R(x,y)` within a model belongs to the mathematics. A relationship saying that a package declares an operation or that evidence refers to a claim belongs to the architecture. Keeping the names distinct prevents bookkeeping from masquerading as a theorem.

As a future illustration, a small-category presentation can use ordinary sorts `Object` and `Arrow`, source and target operations, an identity operation, and partial composition defined when endpoints match. That is a useful example of expressive many-sorted mathematics without dependent public sorts. It is not an addition to the current F01–F05 profile, and its full laws and admission proof remain separate work.

## 5. Expressions, contexts, and interpretation

The mathematical graph connects structured objects. It must not flatten their internal meaning into unordered adjacency. Operation arguments retain position and multiplicity. Binders retain scope and identity. Substitution binds an ordered collection of images to an exact context. Two variables displayed as `x` in different binders are not interchangeable.

A theory contains declarations; an expression refers to declarations or bound variables. This outer/inner distinction has a useful precedent in MMT, whose organization separates modules and symbols from expressions containing application, binding, contexts, and substitution. Loom borrows the distinction, not MMT’s identity or equality rules.[^R4]

**Proposed rule.** Expression sharing is valid only under the expression profile’s binding and equality conventions. Textual similarity, shared source spelling, or equal interpreted carriers is insufficient. A persistent expression reference identifies enough context to recover every bound occurrence without consulting a mutable display-name table.

There are two plausible successor encodings. One uses declaration-owned de Bruijn indices and explicit ordered contexts, with sharing only for closed terms or context-compatible fragments. Another uses locally nameless terms, giving free declarations stable identities while using indices for bound occurrences. Either needs capture-avoiding substitution, weakening/renaming, context reconstruction, and equality tests. The choice remains open; neither can reinterpret the current absolute-index/de Bruijn adapter or old equality bytes silently.

Within the selected partial-Horn profile, strict equality, definedness-sensitive Unit behavior, empty carriers, and simultaneous-substitution obligations remain as specified in the Foundation. In particular, deleting an unused variable from a context is not an unrestricted inference rule when its sort might be empty. Nullary operations do not acquire a Unit argument merely because a later categorical representation uses Unit.[^S4]

A domain proposition specifies when an operation is mathematically defined. A program may have evidence sufficient to establish a particular application’s domain without possessing a general executable domain decider. Conversely, code that returns a value on more inputs than the mathematical domain does not extend the authorized source operation. The F05 example remains `p(False)=True` and `p(True)` undefined, even if its chosen implementation could physically return True for either input.

**Design alternative.** A common expression envelope can hold separate foundation-specific payloads, or a richer common abstract syntax can retain several foundations directly. The preferred initial choice is a small common envelope with explicit profile-specific structure. It limits accidental identification of different equality and binder rules. A unifying abstract syntax is worth reconsidering only after lossless round trips and checked interpretation contracts demonstrate an advantage.

## 6. Retaining foreign mathematics without changing its foundation

The long-term MG is not an indefinitely enlarged instance of the five-model checker. It must support **faithful foreign records** and **checked Loom interpretations** as linked but separate representations.

A faithful foreign record binds the source environment, package revision, declaration kind, elaborated statement, binder and universe structure, dependencies, and proof body or exact resolvable reference. A Loom interpretation exists only where a supported bridge establishes what is preserved. The absence of that bridge does not prevent lawful corpus retention or discovery. It does prevent a claim of Loom applicability.

Lean’s `Sort u` denotes a universe form; Loom’s theory sort is an abstract domain declaration. The importer must preserve `LeanUniverseExpression` and `LoomTheorySortDeclaration` as different concepts. Their shared spelling does not select a translation.[^R7]

A second discriminating example is inverse at zero. Mathlib’s `GroupWithZero` supplies a total inverse and an `inv_zero` law. A Loom presentation with inverse undefined at zero has a different domain. A bridge may relate them on nonzero arguments, but it cannot claim identical total operations or erase the nonzero condition.[^R8]

Two further importer probes distinguish logical meaning from execution. Lean’s `implemented_by` can select a runtime replacement without checking its equivalence to the logical definition; ordinary kernel reasoning and native-code-dependent checking must therefore be distinguished. An AND definition with an OR replacement must not acquire Loom executable correspondence merely from checking the logical declaration. Any checking route that executes replacement code must retain its additional trust dependencies.[^R13]

Lean’s plain `partial` modifier permits functions without a termination proof and treats them opaquely in the logic. It does not by itself establish a Loom `ExactDomain` proposition. Faithful import preserves that distinction and requires a separate domain and realization bridge for executable Loom use. This example concerns plain `partial`, not every distinct Lean fixpoint mechanism.[^R14]

**Proposed rule.** Native checking, translation correctness, policy admission, and executable realization are separate capabilities. No import step may promote a claim across one of these boundaries solely because the preceding step succeeded.

Relevant elaboration data must also be distinguished from theorem dependencies. Lean modules can affect environments through extension data as well as declarations. A retained proof dependency package and a package sufficient to reproduce source elaboration may therefore have different closures. The importer must state which one it promises rather than assuming a declaration list reproduces every source-level effect.[^R9]

The default compiler consumes immutable imported results; it does not execute arbitrary Lean build code while resolving an MG reference. Import/build/check tooling belongs in an isolated host boundary with a specified trust model. Lean’s proof-validation guidance notes both structural trust in some `.olean` rechecking paths and the ability of tactics or metaprograms to perform host actions. Merely running a checker is not a complete untrusted-import sandbox.[^R6]

**Design alternative.** Native proof rechecking is the preferred first interoperability route because it preserves a clear source-foundation boundary. Translation to a common proof kernel is a possible later alternative, but it adds an encoding-soundness obligation and must not silently enlarge the trusted base. Opaque archival retention is permitted for unsupported foundations, provided it cannot enter semantic-use indexes as checked content.

“All ecosystem mathematics” is consequently an extensibility and corpus-coverage goal. It is not an obligation to load every package into one SSG, establish their joint consistency, execute every definition, or finish a universal importer before the first usable Loom compiler.

## 7. Constructing a session environment

Session construction begins with an explicit environment request. The request identifies package versions, import scopes, semantic profiles, translation capabilities, model-resolution rules, and evidence-admission policy. Resolution of package references produces an immutable environment manifest.

**Proposed rule.** The SSG denotes a pinned external mathematical environment independent of physical loading. Its semantics are not defined by whichever records happen to be in a process cache, a search index page, or a remote service’s latest catalogue.

Program-local declarations complicate this picture without requiring a circular identity. The SSG supplies the external environment. A module-local visibility/context record supplies locally declared models, explicit mathematical parameters, and lexical bindings. A resolution request combines the SSG with the exact local context it needs. It does not require the already finalized whole PSG root in order to resolve the declarations from which that root will later be built.

This refines the two reviews’ scope model: local inputs can participate in the effective resolution universe without being globally published or incorporated into a self-referential SSG/PSG hash. An interactive tool that deliberately adds reusable session-local material publishes a separate immutable session overlay revision before dependent requests use it.

Visibility, support, and admission policy are independently identified inputs. A source package’s own manifest may describe required profiles, but it cannot admit a new checker or axiom into the session by declaring it acceptable. Trust admission is controlled outside the imported payload.

Import aliases and lexical shadowing follow explicit language rules. In particular, a same-spelled name never substitutes for an already bound declaration. The mathematical interface of a previously compiled module is not rerun through the importer’s preferred name resolution merely because the session has changed.

A session update creates a new revision. Long-running operations either finish against their original revision or explicitly restart; they do not observe a mixture of old and new candidate sets. Operational cancellation is allowed, but it is not a mathematical refutation of work already checked.

### 7.1 Updating the environment is not reinterpreting a module

Three operations must be distinguishable to both the API and the user:

| Requested operation | What remains fixed | What may change |
| --- | --- | --- |
| Continue a pinned request | Environment, source inputs, resolution scope, and checking policy | Search progress and residency under that request |
| Re-admit an existing mathematical module | Its fixed declarations, selected operations, and abstract interface | Whether its evidence and dependencies are acceptable under the explicitly supplied new policy |
| Re-elaborate source in a new environment | Only the supplied source and explicit source commitments | Implicit choices, resulting mathematics, and the new PSG |

Importing a fixed AND module into a session also containing OR uses the second operation, not the third. Its original implicit-selection history can be validated under the original scope; a consumer need not pretend AND is the unique current choice merely to use an export that explicitly commits to AND. If policy additionally requires fresh elaboration, that is a different request and may encounter ambiguity.

Combining two session manifests is similarly not an unordered union of trusted facts. A composition request must resolve package versions, namespace conflicts, capability requirements, and admission policy explicitly, then create a new SSG. No general rule that all policies form a safe intersection is assumed. Keeping two named environments separate is a valid alternative.

**Design alternative.** One session can expose a single flat package environment, or several named immutable environments used by different modules. This draft recommends permitting the latter through explicit references while keeping each individual request bound to one resolved environment. Implicit precedence among incompatible environments is not selected.

### 7.2 Policy epochs and the boundary of current admission

A policy epoch identifies an immutable admission policy and its controlled checker/trust configuration, not a wall-clock timestamp or a store generation. At request acquisition, the caller supplies or the admission service samples one exact epoch. Supplying an epoch does not authorize it: the owning boundary checks it against externally controlled policy for the requested historical or current-use claim. Semantic decisions bind that epoch together with the SSG and local inputs. The acquisition record also names the requested publication/use boundary and its conflict rule. A lower-level helper never reads an ambient changing “latest policy.”

**Proposed rule.** Admission is snapshot-scoped. An operation requiring current admission acquires authority at a named boundary, under an explicit epoch and consumer contract. A change of epoch cannot reinterpret already selected mathematical content. It can require a new admission operation or prevent a pending publication/use.

The leading initial profile distinguishes two requests. A **pinned historical result** may finish against P0 and retain a receipt scoped to P0; it does not thereby become currently admitted. A **current-admitted publication** additionally requires that its acquired admission epoch is still accepted at the publication boundary. The initial conflict rule is conservative: if the epoch changed, publication returns an admission conflict; the checked mathematical result may be retained without the stronger publication claim. Re-admission under the new epoch is a separately recorded attempt over the same fixed mathematics, not hidden re-elaboration.

Thus, if evidence E passes under P0 and P1 withdraws its checker before a current-admitted publication, the request does not silently finish under P1 or substitute OR for fixed AND. The P0 result remains identifiable, but the pending stronger publication fails. An alternative proof may permit new admission of that same AND result under P1. It does not repair a uniqueness claim for a different candidate universe by changing the already bound module.

Checking that the epoch is acceptable and committing the promised publication must form one guarded boundary; a separate “check current, then publish later” sequence leaves the same race unresolved. Exact mechanism remains open. Independent mathematical-result retention can still use its separately declared boundary. This draft adds no policy engine and does not require changes to current Foundation publication APIs.

A later invocation acquires its own operational authority where its consumer requires it; the earlier publication receipt is not that authority. The snapshot-scoped initial rule permits an already acquired invocation to finish within its declared lifetime, without implicit mid-invocation revocation. Expiry, cancellation points, and actions that must acquire again belong to that consumer's contract. **Design alternative:** revocable capabilities may interrupt pending or active uses, but must specify the revocation linearization point, permitted completion, cancellation/cleanup, and treatment of prior publications. They must not be partially implemented through sporadic policy polling.

## 8. Resolution: selection requires more than discovery

A discovery query asks for promising material. It may rank approximate matches, use lexical or structural similarity, and return an incomplete list. A resolution query asks whether a precise semantic request can select a particular admissible object. These interfaces must be distinct.

Implicit model selection is this chapter’s initial complete-resolution case. Other query classes state their own guarantees: finding one admissible proof need not establish a unique proof, and an explicit translation request need not enumerate every translation. The finite-model policy below is not a universal policy for every mathematical query.

For a resolution request, the relevant inputs are the pinned SSG, lexical visibility, local mathematical parameters, requested signature or claim, candidate-generation profile, duplicate-candidate rule, evidence policy, and the exact program context where it matters. A naked `resolve(theory)` interface hides too much.

The first implicit-resolution profile should range over an explicitly finite, complete universe of registered candidate declarations, together with exact local registrations admitted by the owning language profile. Registration is not eligibility for the query. Derived reducts and arbitrary constructed models do not enter that set automatically. An explicit request can designate a supported construction without pretending the result was the unique implicit choice.

**Design alternative: query-directed finite generation.** A later profile could generate candidates only for a declared request grammar. A product-shaped request might recursively ask for exact component interpretations under finite branching and a well-founded decrease. The profile must establish coverage for that grammar, duplicate handling, and the obligations of combining results. Its honest claim is completeness for this request under these generation rules, not for every constructible model. A timeout yields an interrupted or unestablished result; an arbitrary search depth cannot silently become a semantic completeness bound. This is an alternative to evaluate, not an extension of the initial registered-candidate policy.

This choice matters because a finite library of construction rules can generate infinitely many model expressions. A product constructor, an opposite constructor, and a starting model already permit unbounded nesting. An index complete for declared models is not thereby complete for constructible models. Modular-implicits research similarly identifies termination and uniqueness as coupled obligations; ignoring a nonterminating branch does not establish unique resolution.[^R10]

**Proposed rule.** A resolution profile defines its candidate universe and a sound completeness condition. A search cutoff cannot be reported as uniqueness or absence in a larger universe. Future generated-candidate profiles require their own termination/completeness and coherence contracts.

A useful result vocabulary separates `SelectedUnique`, `Ambiguous`, `NoEligibleCandidate`, `NotEstablished`, `UnsupportedProfile`, malformed-input rejection, and operational interruption. Exact API names remain open, but their meanings do not. Ambiguity can be witnessed by two distinct eligible candidates without enumerating every candidate. Absence and uniqueness require completion of the relevant eligibility analysis or another admitted completeness argument.

Eligibility itself can depend on proof search. If one candidate is accepted and another candidate’s required obligation remains unresolved, the implementation cannot infer that the second is ineligible. It must either report that uniqueness is not established or use a policy whose finite, already-admitted candidate universe legitimately excludes such unresolved registrations. That policy restriction must be explicit; timeout is not a substitute.

Two proofs supporting the same exact model do not automatically create two model candidates. Conversely, two distinct named models with equal carrier and operation content need not collapse into one candidate. The initial duplicate rule follows exact declaration identity and explicit aliases, not unproved extensional equality. Stronger candidate quotienting remains a separate profile choice.

**Example.** Adding a second eligible Boolean model to a new SSG invalidates a cached unique implicit selection. Adding a second acceptable proof of the already selected model need not introduce model ambiguity. Both changes may alter some roots, but they change different guarantees.

A selected result includes a resolution justification. For explicit selection this need not prove uniqueness. For implicit selection it binds the scope and completeness basis as well as the chosen declaration. The justification may retain a complete validated candidate-index commitment rather than every rejected candidate’s full body. The index construction must actually establish the relevant coverage; its digest alone cannot do so.

### 8.1 Pin the eligibility question, not merely the model list

A finite model list is insufficient if eligibility can consult an unpinned stream of newly published proofs, changing policies, or newly discovered translations. The query also binds the evidence basis and checking methods it may use. Fetching an already pinned proof is a residency change; accepting a proof from outside that basis is an explicit input change.

There are two useful eligibility profiles. **Inventory-bounded eligibility** uses exact evidence or live-admission registrations supplied by the request. **Derivation-enabled eligibility** also permits construction of new proofs using specified rules and fixed premises. The latter can be mathematically useful without enlarging the model-candidate universe, but it may not decide every candidate. Neither profile may equate failure to find a proof with proof of ineligibility. The selected Foundation evidence method remains unchanged; this distinction does not admit a new method into it.

A later attempt can finish a previously interrupted check against the same pinned inputs. That improves the available result, not the mathematical scope. Conversely, adding a new external proof for a competing model can change eligibility in a new request revision even when the model inventory is unchanged. Such a proof is a real dependency of selection, not merely a search annotation.

### 8.2 Separate established results from attempt outcomes

| Result or outcome | What it establishes |
| --- | --- |
| Explicitly selected | This exact candidate is eligible for the requested capability; no uniqueness claim |
| Selected uniquely | One eligible candidate and a complete exclusion argument for every other candidate class in the declared universe |
| Ambiguous | At least two distinct eligible candidate classes; the remaining search may be unfinished |
| No eligible candidate | Complete policy-specific exclusion within the declared universe, not nonexistence of any mathematical model |
| Not established | The requested guarantee has not been obtained; unresolved obligations remain |
| Unavailable dependency or interrupted attempt | Required work could not finish; missing bytes and exhausted resources are not negative mathematical evidence |
| Unsupported or malformed request | The input is outside the admitted profile or violates its formation rules |

A malformed authority input fails validation; it is not an ineligible candidate that a resolver may silently skip. Likewise, a missing proof body does not demonstrate a false law. If an attempt already established ambiguity before being cancelled, its checked ambiguity witness may remain available even though the operational receipt records interruption. A result and a receipt describe different facts. Profiles must specify publication and error precedence without rewriting established mathematics to fit one catch-all status enum.

## 9. Building and sealing the Program Structure Graph

PSG construction starts with program-local mathematical declarations and requirements derived from source. Some requirements can be resolved immediately; others depend on exact local binding, specialization, or evidence. A transaction-private builder accumulates those records without claiming that all obligations have already been discharged.

A supported builder may alternate formation, resolution, and instantiation. This is not an additional mandatory compiler pass. The existing pipeline owns when each capability is needed; the graph architecture owns what the corresponding mathematical artifact means.

**Proposed rule.** Sealing a PSG requires an explicitly named guarantee and a complete dependency projection for that guarantee. An unresolved builder and a consumer-ready mathematical artifact must not share an unchecked public constructor merely because their record layouts match.

The mathematical core includes local declarations, fixed selected models and operations, exact instantiations, and their semantic dependency closure. The justification bundle retains the selected derivations and applicability records. The provenance envelope binds SSG revisions, relevant resolution scopes, checker implementations, and run results without forcing those operational facts into every mathematical identity.

“Required dependency closure” is always qualified. The **semantic closure** follows definitions, statements, interpretations, and other references required to understand selected mathematical meaning. The **proof closure** follows the selected evidence and its assumptions. The **resolution closure** binds the environment and complete candidate scope needed to justify selection. The **execution correspondence closure** links to separately owned implementation and operational obligations. The **build-reproduction closure** may contain additional tool/environment data. A single unqualified `depends_on` traversal cannot serve all five purposes.[^S1]

The required closure must be sound and complete for the selected guarantee. An exact reachable closure for fixed roots and a fixed projection is different from the globally smallest proof or mathematical basis capable of supporting the program. The former is a tractable graph obligation under an admitted finite record profile; ordinary compilation must not depend on solving the latter minimization problem. Broader packages can instead advertise a checked conservative superset, with explicit limits on extra content (§9.2).

A branch-local fact such as “this argument is nonzero here” remains attached to its exact binder, branch, and relevant state. PSG can preserve its mathematical formulation and link it to compiler-owned use authorization. It must not copy an affine or linear permission into the reusable theorem database. The usage audit remains the owner of consuming capabilities.

When a candidate transformation is considered, its mathematical dependencies and required justifications are built privately. Rejection or interruption does not modify the predecessor PSG. An accepted transformation publishes a new artifact linked to the exact source correspondence; successful candidate formation alone does not prove preservation of the original program.

### 9.1 What a seal promises

A seal is an immutable, independently checkable description of a guarantee, not an immortal process capability. It binds the exact mathematical subject, guarantee profile and consumer, required obligation inventory, selected discharges, explicitly permitted residual parameters or hypotheses, dependency projections, and applicable authority-lifetime requirements. The checker reconstructs the required inventory; a producer cannot omit an obligation and seal its own shorter list.

| Illustrative guarantee | May remain unresolved or abstract | What the consumer may rely on |
| --- | --- | --- |
| Formed mathematical module | Explicit proof obligations and unavailable realizations | Well-formed declarations and exact references, not satisfaction |
| Justified conditional interface | Named parameters and hypotheses declared by the interface | The checked conditional claim, not its premises as established facts |
| Closed mathematical-use bundle for consumer C | No obligation required by C; unrelated capabilities can remain absent | Exactly C’s mathematical-use preconditions, subject to live admission checks |

These names illustrate contracts, not a new universal three-level hierarchy. Different consumers can require incomparable guarantees. A semantic-only model query need not possess an executable realization; executable erasure cannot use that omission to bypass realization. A module-interface seal with an abstract model parameter cannot be relabelled as a closed use seal. Instantiation supplies exact arguments and establishes the remaining obligations in a new checked result.

“Closed” here means no residual mathematical obligation in C’s named inventory at sealing, not that every future use is automatically authorized. Actual use additionally acquires the admission required at C’s named boundary under §7.2, checks reference lifetime, and establishes any call-, branch-, or state-specific authority against the exact subject. “Current” never denotes an ambient policy lookup. When C is an executable consumer, its owning compiler phases remain required. A serialized seal cannot replace those live capabilities.

Partial progress may be retained privately or published under a separately named weaker guarantee. It cannot be exposed as the requested stronger seal. A failed upgrade preserves the earlier artifact and any still-valid capabilities; it does not retroactively make an incomplete stronger artifact usable.

### 9.2 Dependency projections are a checkable interface

An advertised projection needs three independently justified responsibilities: deriving the right roots, extracting every required direct dependency, and constructing the promised closure. Correct traversal alone cannot establish either of the first two.

First, a checker reconstructs required roots from the exact consumer request, validated export/program inventory, and guarantee profile. If a request covers exports f and g, a producer cannot submit only f and certify its own shorter request. An explicitly f-only query is legitimate, but establishes a different guarantee. Roots are derived separately for each advertised projection; an offline proof package and an executable-use bundle need not start from the same records.

Second, each admitted record/profile specifies a direct-dependency extractor whose adequacy is part of that profile's trusted checking boundary. It covers the relevant bodies, binders, substitutions, interpretations, translation applications, selected evidence, and implicit-resolution justifications, including ownership/context and admitted recursive-group dependencies. Payload fields cannot hide references merely because a generic adjacency index omits them. The extractor version and its relation to the record schema must be bound and reviewed; independently walking the same incomplete index is not a second adequacy check. Unknown record kinds block the affected projection rather than behaving as leaves. A checked abstract summary is usable only under its own abstraction and reconstruction contract.

Third, closure construction establishes one of two distinct guarantees:

| Slice guarantee | Required inclusion | Treatment of extra content |
| --- | --- | --- |
| `ExactReachableSlice` | All records reachable from the consumer-derived roots under the admitted projection | Every included record must be a root or reachable from one; disconnected components reject |
| `ConservativeDependencySuperset` | All of that required reachable closure | Only explicitly permitted extra content may remain; no claim of exact program need |

For an exact slice, independent traversal or a rooted reachability witness establishes both directions of the set equality. Checking only that every included record's outgoing dependencies are present does not reject a disconnected, internally closed component. Exactness is relative to the selected evidence and projection, not a claim that no shorter proof or different mathematical presentation exists. Physical bundle padding and separately classified archive content are not automatically members of the certified slice.

This yields a useful future **dependency-slice certificate** binding the consumer request, exact reasoning/interface-view identity and authoritative inventory, reconstructed roots, record/extractor/guarantee profiles, exact result membership, and the required coverage/reachability witnesses. A simple implementation enumerates and independently reconstructs these facts; a compact witness must establish the same guarantee. Negative-resolution coverage may use an admitted exact candidate-scope summary, but not an unverified assertion that no other candidate exists. A certificate producer supplies evidence, not its own authority to decide what the consumer requested.

Superset content does not silently become an additional premise, eligible model, client-visible reduction rule, or admitted proof. Its validation, retention, and resource treatment must be declared. Traversing opaque implementation storage must also respect the consumer view in §12.3: physical availability does not expand that consumer's mathematical dependency projection. These contracts could support a small offline PSG package without copying a broad SSG; their encodings and checkers remain proposed successor work.

## 10. Evidence establishes a claim under assumptions

A claim is an exact judgment about an exact subject under a named foundation or logic profile, context, interpretation, and substitution. An obligation is a claim that a particular operation or consumer needs established. The same formula text can identify different claims when its model, binder, domain, or assumptions differ.

An evidence artifact supplies proof or replay material for a claim. Its mathematical content is distinct from the record of a checker run. A validation receipt records what implementation checked which inputs and with what outcome. Admission applies an independently selected policy to the checked evidence and its trust dependencies. None of these responsibilities is replaced by a `verified` property stored on the claim.

These guarantees do not form one universal ranking. Native-checked foreign evidence may lack any Loom interpretation, while a well-formed Loom interpretation may have no accepted satisfaction evidence. A reusable mathematical theorem may have no executable realization at all. APIs therefore expose the particular guarantees established under identified profiles, not an ordinal trust level that silently implies every lower or higher capability.

**Proposed rule.** Admission is evaluated over the selected complete evidence or derivation, not the union of all evidence associated with a statement. Adding a proof that depends on an extra axiom cannot make an independent proof acquire that axiom. Combining premises within one derivation, however, must account for the actual dependencies of those premises.

Here “assumptions” needs two precise readings. The local hypotheses in a judgment such as `Γ ⊢ P` belong to that claim: `Γ, A ⊢ P` is a different conditional claim unless an admitted rule discharges or relates the extra hypothesis. A proof of the *same* claim may additionally rely on different foundational axioms, translation rules, or checker trust dependencies. Those are dependencies of its selected evidence and admission. Storing another proof changes neither the first claim’s context nor the first proof’s dependency closure. A meaningful theory or interpretation choice is not erased merely by calling it a trust dependency.

The architecture therefore distinguishes two forms of support. A derivation application with premises A and B needs both. Two independent evidence artifacts for C are alternatives. The canonical representation must preserve this distinction, for example by using a `DerivationApplication` record containing a rule reference, ordered premise slots, context, substitution, and conclusion. A graph path labelled `supports` is insufficient.

The exact permitted proof language is profile-specific. For the initial local finite method, each obligation retains the complete-witness requirements already selected. This broader architecture does not authorize fragment unions, arbitrary evidence DAGs, unchecked imported leaves, or model certification by deriving the model’s own asserted axioms.[^S4]

Logical assumptions and operational capabilities are distinct. In a logic where ordinary hypotheses admit contraction, the same mathematical premise can be reused. That does not license duplication of a consumed closure, a one-use permission, or a state-sensitive authorization. A proof application can reference the mathematical statement associated with such a use, but the compiler’s usage/effect context must still establish the operational permission.

Contradiction is scoped. A catalogue may contain a conditional theorem under assumptions that another session refuses, or a false candidate interpretation together with a counterexample. This is not permission to combine every stored assertion into one theory and infer arbitrary results. A counterexample to model satisfaction identifies that model and obligation; it does not by itself establish inconsistency of the abstract theory.

**Design alternative.** Evidence can be stored inline with small claims or in a separately addressed proof store. The recommended design makes it separately addressable logically, while allowing inline physical storage for small artifacts. Large proof bodies should be fetchable without requiring every catalogue or SSG operation to decode them. A proof reference whose body is unavailable cannot satisfy a request that promises independent replay.

### 10.1 Choosing among acceptable proofs

Every successful admission records the exact selected evidence. A profile can require caller selection, use a deterministic policy, or permit any admissible proof while recording the choice. These alternatives have different reproducibility and search costs. A first completed proof is not necessarily the proof with weakest assumptions, least cost, or longest-lived dependencies. None of those optimality claims follows from acceptance.

The leading hypothesis for reproducible compiler use is explicit evidence when supplied, otherwise a declared deterministic selection policy over an identified finite evidence inventory. Research queries may instead return any checked witness with exact provenance. This preference does not require enumerating every possible proof, and it does not change Foundation’s complete-witness method. Derivation-enabled search needs its own completion and reproducibility statement.

If the selected checker later loses admission, trying an alternative proof is a new admission operation. Success can retain the same mathematical core while replacing its justification envelope. It must not silently rewrite the old receipt or pretend the first proof is still admitted.

### 10.2 When evidence also carries selected mathematics

“Evidence-only” is a property of an admitted semantic use, not a storage label. Alternative justifications of an already fixed result can be separated from mathematical identity where the foundation and consumer justify that separation. MG must not assume universal proof irrelevance across all foundations it may retain.

For example, a future constructive package might contain a chosen x and evidence of `x² = 1`. A consumer that extracts x distinguishes a package choosing 1 from one choosing −1 even though both establish existence of a solution. Proof terms can also be semantically observable as indices, transport data, or construction parameters in some profiles. This illustration does not add such elimination or proof-relevant constructs to the current finite profile.

**Proposed rule.** Omitting replaced evidence from mathematical identity requires a profile-specific account of which observations the consumer can make and why they remain unchanged. When selected witness data or an admitted proof term affects the construction, its relevant content belongs in the semantic dependency projection, even if physically stored in an evidence record. The same record may participate in both semantic and proof projections; the projections need not be disjoint.

Classification must follow the checked term/interface and foundation rules, not a producer's claim that a payload is unobservable. Changing a pure justification may preserve the mathematical core while changing admission and provenance. Changing an extracted witness requires a new semantic result unless the profile supplies an applicable equality or abstraction argument. A formation or caching shortcut cannot infer such an argument from equal conclusion text.

## 11. Translation and transport preserve specified judgments

A theory inclusion, a theory interpretation, a model homomorphism, a reduct, and an implementation correspondence are different kinds of mapping. Their directions, preservation claims, and consumers differ. They must not be represented as interchangeable `MapsTo` edges.

A translation specification identifies source and target presentations and profiles, context/binder mapping, symbol interpretation, and the judgments it preserves. A checked translation additionally carries or refers to evidence for those obligations. A translation application binds the exact chosen path and substitution used for a particular claim.

For partial theories, preserving an operation name and arity is insufficient. Domain sufficiency, domain necessity where claimed, strictness, equality, source assumptions, and the mapped conclusion must be handled explicitly. Adding a guard to a translated premise can change what is proved; the resulting guarded theorem must not be presented as the original unguarded claim. Any admitted weakening or strengthening follows the selected translation contract, not the convenience of a search engine.

**Proposed rule.** Two individually valid translation paths are not interchangeable unless they produce the required same interpretation or a separately checked coherence result authorizes their interchangeable use. The default is explicit path selection. Implicit path choice requires an admitted coherence rule, not shortest-path, insertion-order, or lowest-hash selection.

MMT’s treatment of implicit morphisms provides a relevant precedent for treating path behavior as part of a module system rather than incidental graph traversal. This draft does not import its precise comparison or coherence algorithm.[^R5]

The equality vocabulary must likewise distinguish declaration identity, canonical structural equality, definitional equality under a profile, propositional equality under assumptions, witnessed isomorphism, specified equivalence, operational correspondence, and approximate relation. These relations can support different transports. None automatically merges persistent declarations.

Canonical structural equality is not a universal decision procedure for mathematical equivalence. Definitionally equal expressions may require profile-specific checking. Isomorphic models can remain different declarations and realizations. An approximate match can suggest a candidate but cannot authorize an exact rewrite.

The first Loom implementation retains the selected single-parent inclusion and explicit reduct policy. Existing predecessor MG4 diamond behavior remains under its own version. A general coherence engine is not silently required by the new vocabulary, nor is older richer behavior deleted by the narrower successor profile.

**Design alternative.** Later implicit transport may require strict equality of composed mappings, checked propositional coherence, or a more expressive path-sensitive mechanism. Strict comparison is simplest and most predictable but rejects some legitimate equivalent presentations. Propositional coherence admits more mathematics but expands proof obligations and possible search. Path-sensitive use preserves more distinctions but can burden users. Select among them only for a concrete admitted consumer.

## 12. Mathematical interfaces for separately compiled modules

A reusable module needs a mathematical interface in addition to any eventual native ABI. The interface states exported mathematical declarations and claims, exact fixed dependencies, and explicit abstract requirements. It allows another compilation to understand the module’s mathematical commitments without rerunning hidden implicit selection in the consumer’s environment.

**Proposed rule.** A fixed selected model or operation in an exported module remains fixed when imported. A consumer may instantiate only requirements explicitly declared abstract by the interface, and must discharge their exact obligations. An available alternative model in the consumer’s SSG does not reinterpret the imported implementation.

For example, a module whose export implements conjunction remains a conjunction module even when the importing environment also contains OR. A module explicitly parameterized by a lawful binary operation can accept different interpretations at separate instantiations, subject to its source and generic contracts. The architecture can describe that distinction now without admitting arbitrary theory parameters in the initial finite profile.

An interface must specify what is observable. If client reasoning can unfold a definition, its body and applicable reduction rules are semantic dependencies. If the implementation is intentionally opaque, clients use its declared specification and admitted realization claims instead. Hiding a body cannot leave clients relying on an unavailable proof or an unstated reduction rule.

There are two useful packaging levels. A **reference-closed interface** identifies exact resolvable external dependencies and the guarantees a resolver must supply. A **self-contained validation package** includes the complete selected content and evidence required for its advertised offline validation procedure. Both can be legitimate artifacts. The first must not claim to be self-contained, and the second must fail its completeness check when a required proof body is absent.

The mathematical interface is not the native ABI. Different mathematical specializations can share a native layout. Conversely, the same mathematical interface can have multiple backend implementations. The build envelope connects the selected mathematical artifact with target, runtime, backend, and output identities under compiler-owned contracts.

**Example: importing two kinds of interface.** The following is illustrative interface notation, not new source syntax. Both exports combine two inputs; no empty-reduction behavior is being assumed.

| Interface field | FixedAndModule | ParameterizedCombineModule |
| --- | --- | --- |
| Export | Combine two Bool values | Combine two values of A |
| Fixed mathematics | Exact AND model and operation | Exact algorithm/interface declaration |
| Abstract requirements | None | A and an explicit model of the declared Semigroup presentation |
| Consumer action | Preserve AND; check the required evidence and implementation correspondence | Supply exact arguments/model and check obligations before forming the instantiated export |
| Effect of importing OR | No reinterpretation | OR can be an explicit argument where admitted by the module profile |

The producer seals an export interface. The consumer either retains its fixed references or checks a declared instantiation, then records the result in its own PSG. Selected evidence supplies the proof projection; any original implicit choices retain their original resolution provenance. Reproducing source elaboration or machine code requires the separate build projection. None of these actions means “run the producer’s hidden model search again in my session.”

An abstract interface specifies an ordered, jointly constrained mathematical parameter context, not merely independent certificates for each argument. Later parameters and cross-laws may refer to earlier arguments. Instantiation reconstructs the full context and simultaneous substitution, checks each argument's formation and satisfaction, then checks required sharing equations, maps, and joint laws. Two lawful Boolean models can separately satisfy their theories yet fail a requirement that their chosen operations agree. Independent AND and OR associativity proofs cannot discharge that sharing equation. These are later module-profile obligations, not permission to add theory parameters to F01–F05.

**Design alternative.** Interfaces can include complete implementation-bound evidence, or abstract certified contracts with implementation evidence distributed separately. The preferred first profile is exact fixed dependencies and explicit bundled or resolvable evidence. Rich representation independence and abstract model parameters need additional source-language and linking rules; they remain later profiles rather than accidental omissions.

### 12.1 Reusing an instantiation or creating fresh mathematics

Fixed versus abstract dependencies does not settle the identity of an abstract module’s results. Under an **applicative** rule, the exact module and exact arguments can determine the identities of corresponding result declarations. Under a **generative** rule, separate instantiations create distinct abstract declarations even when the arguments and machine representations coincide. An explicit sharing equation or checked mapping can relate those results only under its own contract.

Both options remain open. Applicative instantiation favors reuse and predictable specialization; generative instantiation protects intentional abstraction and fresh semantic domains. A mixed source language would need an explicit distinction, not a cache-dependent choice. Generativity would bind a stable declaration-owned instantiation identity, not a timestamp, arena address, or incidental build scheduling order. Replaying the same declared application must remain reproducible.

The discriminating example is two instantiations over the same Bool model that export an abstract sort. Can a value or proof from one cross into the other? The answer must follow the selected module contract. Shared implementation bytes, equal carrier cardinality, and separate compilation cannot answer that semantic question for us.

Mathematical declaration identity, runtime instance identity, and permission to share or duplicate ownership are independent. Applicative instantiation cannot automatically intern mutable or linear runtime state. Generative mathematical identity cannot be minted from allocation order. Either rule still requires the joint parameter obligations above and the compiler's ordinary usage/effect/ownership guarantees.

### 12.2 Offline availability is a separate promise

An exact reference can identify missing content without making it available. A reference-closed artifact declares its resolver requirements and returns an explicit availability failure if they cannot be met. A self-contained artifact binds an exact validation procedure and includes its required semantic records, selected evidence, and any resolution-completeness material. A proof package is not automatically sufficient to reproduce source elaboration or native code generation.

A store can additionally offer a retention commitment for specified roots and projections, or an exporter can copy them into a portable bundle. These are storage promises, not proofs of mathematical validity or policy admission. Deleting externally retained bytes may defeat later replay without changing the immutable claim. Retention leases versus owned export bundles remain a deployment choice; offline validation must never depend on an unrecorded “latest” service response.

### 12.3 Opaque interfaces in a shared store

Opacity is an enforced reasoning interface, not a consequence of failing to fetch a body. Suppose a producer represents an abstract sort T using Bool. A shared store may hold that implementation and its correspondence while a client is permitted to know only the exported abstract interface. Retrieving those bytes cannot authorize the client to conclude `T = Bool`.

| Permission | What it controls |
| --- | --- |
| Name visibility | Whether a declaration can be named through a particular scope |
| Unfolding and reasoning | Which definitions, equations, and observations a consumer may use |
| Physical byte access | Which stored payloads a process can retrieve |
| Correspondence use | Which implementation/interface relationships may justify that consumer's operation |

These permissions need not imply four stores or a general access-control system. They must be explicit inputs to checking and query reuse. The **producer-validation view** may inspect hidden implementation details to establish conformance. The **client-reasoning view** exposes only the interface's admitted observations and equations. A privileged checker can return a checked interface guarantee; it cannot return a hidden reduction rule as if it were client authority. Caches, dependency extractors, and exported evidence must preserve the view/profile distinction even when they share one process or backing record.

This is semantic abstraction, not a promise of secrecy or side-channel resistance. A client may physically read the implementation while remaining unable to use its hidden equations in admitted reasoning. Conversely, hiding bytes without a valid interface/correspondence check does not establish representation independence. Export validation reconstructs the client-visible dependency projection so that a proof or summary cannot leak an unadmitted hidden assumption across the boundary.

**Design alternative.** A future abstract-module profile can separate `MathematicalInterfaceIdentity` (exported declarations, abstract requirements, observable equations, and generativity/ownership origin where semantically relevant), `ImplementationBindingIdentity` (exact implementation and checked correspondence to that interface), and `BuildArtifactIdentity` (target/runtime/backend realization). Two implementations could then satisfy one mathematical interface without becoming the same implementation. Equal-looking signatures do not automatically identify independently declared abstract types. Simply omitting a body from a hash is insufficient: the client view must enforce that omission semantically. Exact implementation-bound interfaces remain a viable simpler initial profile. This identity factorization and the applicative/generative choice remain open until module contracts are selected.

## 13. Identity and lifetime: what changes when something changes

The architecture distinguishes content, declaration, evidence, authorization, package, environment, program, and execution identities because these objects change for different reasons. A single hash of “everything relevant” cannot support both exact provenance and fine-grained reuse without unnecessary coupling.

Mathematical content identity binds the exact canonical representation under a versioned schema. It does not assert that no different representation denotes equivalent mathematics. Declaration identity binds the relevant origin/owner and content relationship according to its profile. An optional lineage identifier may connect successive revisions for navigation, but it cannot substitute for exact version identity.

Evidence identity binds a particular proof or witness. Admission and use identities bind the selected evidence, policy, trust requirements, context, and requested capability. SSG identity binds a particular environment. PSG mathematical identity binds selected meaning and semantic dependencies; its outer justification envelope binds the environment and evidence that justified that selection. Execution receipts bind actual runs and are not ingredients of mathematical content merely because they occurred during validation.

**Proposed rule.** Do not embed the entire MG catalogue root in every imported mathematical record, or the entire SSG root in every program-local declaration. Bind the relevant aggregate roots in the outer environment/authorization envelope and the actual semantic dependencies in the local record. An unrelated catalogue addition must not rename an existing pinned session or local model.

Loading an already pinned record changes residency, not semantic identity. Adding a second eligible candidate creates a new environment and affects implicit selection. Replacing one proof with another may change justification without changing mathematical meaning, subject to the observability rule in §10.2. Changing a selected witness value or operation changes the affected meaning unless an admitted abstraction/equality rule establishes otherwise. Changing a genuinely nonsemantic display label may leave semantic content unchanged, but a qualified declaration name or owner is not presumed cosmetic.

Persistent semantic references bind the expected kind, schema/profile, exact subject, and semantically relevant owner or context. A live reference capability additionally binds the resolver/store generation and validated lifetime that permit access in one execution. Reloading the same persistent reference creates a new live handle, not a new mathematical subject. Process generations and residency epochs stay outside mathematical canonical bytes unless a separately selected schema gives them semantic meaning. Local arena positions are lookup handles, never serialized corpus truth.

Four lifetimes must therefore remain distinct:

| Lifetime | Question at its owning boundary |
| --- | --- |
| Content availability | Are the exact required bytes still retrievable under the retention promise? |
| Checked-result reuse | Does this result still establish the named guarantee under its exact checking/dependency contract? |
| Evidence admission | Does the explicitly acquired policy epoch permit this selected evidence for this consumer? |
| Operational use | Does this invocation retain the required call-, branch-, state-, and ownership-specific permission? |

A store generation answers none of the latter three by itself. Losing bytes can prevent replay without refuting a claim. Losing checker admission can prevent use without changing fixed mathematical meaning. A preserved checked result need not retain a consumed operational capability. Lifetimes are composed at the consumer boundary, not collapsed into one permanent `valid` bit.

Recursive groups need a noncircular encoding. A containing group can bind member bodies using local ordinals and external exact references, then derive member identities from the finalized group. A member must not require its own eventual whole-snapshot hash in its canonical payload. Context ownership follows the same discipline: use admitted local binding coordinates inside a declaration or group, not a self-referential owner hash.

**Design alternative.** Fine-grained content addressing maximizes potential sharing but increases reference and accounting overhead. Coarser declaration/group chunks simplify loading and amortize metadata but can invalidate more content. The preferred hypothesis is small stable declarations with chunked expression/proof payloads where measurements justify them. Chunk boundaries are a physical choice unless the canonical schema deliberately makes them semantic.

Digest equality does not establish semantic admission. A matching digest must still resolve to the expected schema and binding; where the identity contract requires full-content equality, an unequal-content collision rejects. Authentication of a publisher, integrity of bytes, mathematical checking, and consumer admission remain distinct checks.

## 14. Storage and publication follow the owning scope

The leading storage design is shared immutable records with separate MG, SSG, and PSG roots, plus derived indexes and separately addressable proof bodies. It can be implemented initially with files and Rust data structures. It does not require a distributed service, a generic graph database, or a particular content-addressing format.

Raw bytes enter an untrusted decoding boundary. Successful decoding produces records, not checked model authority. Structural validation reconstructs owner/content relationships, exact references, group membership, and required indexes. Profile-specific checking establishes further semantic guarantees. Public constructors must not let weaker generic validation produce the same trusted wrapper as a stronger semantic check.

This rule applies equally to persistence, builders, imports, test fixtures, and any restoration path. Deliberately incomplete fixture constructors belong outside production authority construction unless their result has a distinct non-authoritative type. A derived `Deserialize` implementation is not an admission procedure.

**Proposed rule.** Each publication transaction resolves the supported base-plus-staged dependency closure within one private view, validates the guarantee it promises, and changes only the roots and authoritative records within its declared publication scope. Rechecking an unchanged base is permitted and may be required when no trusted-lifetime contract exists. Avoiding that work requires a reviewed reuse or incremental-validation contract. Revalidation alone is not a new semantic publication.

A package import transaction can publish a catalogue package. A session transaction can publish an environment. A program transaction can publish a program mathematical artifact. None of these publications implicitly performs the others. A locally established result can enter PSG without entering MG; global publication requires its own explicit scope, closed dependencies, and admission decision.

Supported batches must be independent of caller insertion order. A theory and its dependent model can be staged together if the profile admits that batch. Their temporary typed references resolve against the private batch. Unsupported recursive formation rejects explicitly; ordinary cycles of references are not solved by repeatedly guessing IDs.

The system distinguishes recursive declarations, recursive query computations, cyclic mathematical constraints, and circular self-certification. Each needs its own semantics. An acyclic proof dependency check does not establish that a theory has a model, and allowing a recursive declaration does not license self-certification.

Derived indexes are accelerators. Their result sets and scope must be reconstructible from authoritative records or justified by an admitted incremental-update contract. A reverse index does not make a mathematical relation injective. A fast search index does not become a complete eligibility index simply because both contain model IDs.

Before its commit, every failed publication transaction leaves the prior roots within its declared scope unchanged. This is a transaction-local guarantee, not implicit rollback of an entire compound command. Staged orphan content may exist physically if it is unreachable and cannot be consumed as published authority; that is different from publishing a partially validated model. Reclamation follows a storage policy that preserves all promised live/offline dependencies.

For durable file storage, a profile must specify crash behavior and publication markers separately from in-memory transaction semantics. Per-file atomic replacement does not make a multi-file install atomic. Readers must never infer a complete committed root from a partially written set. The precise journal, root-switch, or database-transaction mechanism remains open until the persistence profile is selected.

### 14.1 Concurrent publication and local-to-global export

A prepared transaction binds its base roots and the exact read dependencies whose unchanged meaning it relies on. Publication either checks those preconditions and commits once, or returns a conflict without claiming a semantic failure. Retrying against a newer base is a new validation attempt. A fine-grained conflict detector may allow disjoint updates, but only if it accounts for negative dependencies such as candidate-scope completeness; different written records do not by themselves prove independence. This is a proposed persistence requirement, not an assertion that current storage already implements it.

Promotion from local mathematics to reusable corpus content is a checked export, not a move between containers. Export reconstructs free declarations, context and assumptions, classifies operational dependencies, and applies the admitted abstraction and identity rules. A branch proof of `P(x)` can at most support the appropriate conditional or abstracted claim after checking; it cannot publish unconditional `P(x)` with its branch removed. In an empty-carrier-capable logic, deleting an unused binder also needs its actual rule. Consumable permissions remain with their compiler owner.

A reusable exported declaration may retain its original local origin or receive a distinct published declaration linked by a checked mapping. Both options are viable; neither a public name nor a signature automatically makes the old and new declarations identical. The first export profile must select this rule before downstream caches depend on it.

### 14.2 Compound commands and partial success

A command that imports a package into MG, constructs an SSG, and then fails to seal a PSG has crossed potentially different publication boundaries. The command contract declares those boundaries before it executes. It cannot promise whole-command rollback while exposing intermediate authoritative roots to independent readers.

The leading initial design uses **independent commits with explicit partial-success reporting**. A failed PSG transaction preserves its predecessor PSG; an already committed MG import and SSG revision remain published. The result identifies each requested action, whether it committed, its exact root and guarantee, any admission epoch/conflict, and the failed or interrupted action. Unattempted actions are not reported as failed mathematical judgments. Nothing deletes a valid shared MG publication merely to simulate rollback after other readers may have acquired it.

**Design alternative: coordinated publication.** A compound operation can promise all-or-nothing visibility of a named group of roots if it keeps them private until a checked coordinated commit. It must specify the commit point, reader visibility, conflict and policy-epoch checks, and crash/recovery contract; several independent atomic file replacements do not suffice. Bytes staged before that point may require reclamation, but cannot be exposed as the promised committed roots.

No implicit cross-scope atomicity is assumed. Nor does permission to import or compile automatically authorize publishing local discoveries into MG. A retry binds its previously committed outcomes so it neither duplicates an already completed action nor silently substitutes a newer package or policy. Exact retry/idempotency protocol remains a deployment choice, not a new semantic identity grammar.

## 15. Queries, caches, and resource permission

A query result carries the guarantee it established, not just a value. A successful exact lookup, a discovered candidate, a complete negative answer, and a partially explored search are different outputs. Explanation views are generated from these checked records and never become a parallel source of decisions.

Demand-driven compiler queries provide an implementation precedent for tracking dependencies between computations. The Rust compiler development guide describes that architecture, but it does not choose Loom’s input semantics or make omitted dependencies safe.[^R11]

For Loom, cache keys must include the inputs that can affect the claim: exact subject, profile, local context, applicable substitution, policy, and the relevant candidate scope. A cache of successful implicit selection depends on negative information as well as the selected model. Deleting a candidate, adding a competing model, changing a translation capability, or changing admission policy may invalidate it even when the chosen operation’s bytes remain unchanged.

That dependency information is not one interchangeable graph:

| Structure | Meaning |
| --- | --- |
| Artifact dependency projection | What a mathematical artifact or named guarantee depends on: the semantic, proof, resolution, correspondence, or build-reproduction relation from §9 |
| Query validation trace | Which input observations and subcomputations justify reuse of this particular algorithmic result, including controlling conditions and required read order |
| Build provenance | Which implementations, tools, configurations, and operational inputs actually produced an artifact or receipt |

A resolver might inspect A, read policy X, reject A for this request, then select B. Those observations matter to query reuse, but A's entire mathematical body does not thereby join B's semantic closure. If exclusion of A supports a uniqueness guarantee, its required exclusion evidence or admitted scope summary belongs in the resolution projection. Conversely, using a checked summary can justify semantic dependencies that the current query never reads individually. A build-reproduction projection selects inputs needed by a declared reproduction procedure; a provenance record describes an actual production history and need not be that exact closure.

**Proposed rule.** Canonical dependency sets may be order-independent where the projection schema allows. Query-replay traces retain the control/ordering information required by their reuse algorithm. One is not reconstructed by assuming it has the other's semantics. A changed controlling observation prevents replay of dependent old branch reads until the query is re-executed or an admitted trace-validation method establishes their applicability. Conservatively recomputing the whole query is always a valid baseline. Rust's incremental-query account provides a concrete example of why dependency-read order can matter; its algorithm and fingerprint policy are not adopted here.[^R15]

Exploratory reads must not automatically inflate PSG's mathematical closure. Equally, deleting them from a trace to shrink a package cannot manufacture cache validity. The owning query binds its implementation/reuse schema, exact observations, completeness basis, and reasoning view; a client cannot reuse a producer-only unfolding result (§12.3). Trace compaction needs its own checked preservation rule, not a generic conversion to an unordered set.

**Proposed rule.** A reused result must retain or reconstruct the dependency and completeness guarantee required by its consumer. Reusing a digest or a past success flag is insufficient. Unknown freshness, missing scope data, or unavailable required proof material blocks that reuse rather than producing an authoritative best guess.

Index maintenance can eventually avoid full rescans, but the incremental algorithm must account for insertions, deletions, policy changes, and additions that invalidate prior negative results. Completed cold and warm results must agree under the selected semantic and evidence-selection contract. A cold attempt can be interrupted where reuse permits a warm attempt to finish; that difference belongs to operational receipts, not a claim that the underlying mathematics changed. Reuse must still meet every declared admission limit and lifetime rule. Cache speed does not prove completeness.

Resource permission is separate from the mathematical answer. Corpus ingestion, SSG construction, PSG formation, proof search, and validation are different owning requests. Child work charges its actual parent request or an explicitly reconciled reservation. A compilation is not charged for unrelated concurrent catalogue publication, but neither may its child queries restart budgets to hide aggregate work.

The resource contract covers untrusted lengths, allocations, canonical encoding and comparison, record visits, reference resolution, proof fetching, inference applications, generated candidates, resident/temporary/peak storage, and publication. Checks precede the events they authorize. Bounded traversal alone is insufficient if allocating a declared count or recursively destroying rejected input can exceed the host’s memory or stack constraints.

Logical admission limits, physical performed work, and observed timing have separate identities and semantics. The current Foundation’s single owning attempt and no-false-from-exhaustion rules remain controlling for its selected uses. This draft does not change its ceilings or treat shared/cached objects as free.[^S6]

A search interruption can leave checked intermediate facts in a private workspace. It cannot convert those facts into an incompletely certified model. A completed false evaluation is not an interrupted proof search. Fatal host termination may leave no final receipt; the system must not synthesize a successful semantic outcome afterward.

### 15.1 Historical replay and current admission

A sealed artifact can remain reproducible under its recorded checker environment while failing a later current-admission policy because that checker has lost approval. These answers must be separate. Historical replay reports what the pinned procedure established under its recorded trust assumptions. Current admission acquires an explicit policy epoch at the named boundary and rechecks or rejects affected evidence as that policy requires; publication/use obeys §7.2 rather than consulting a newer policy midway through validation.

No silent network update alters a pinned compilation. A new policy epoch triggers a new admission decision. Immutable historical proof bytes are not rewritten, and loss of checker admission is not itself a proof that the mathematical statement is false. Conversely, replaying a known-buggy checker does not establish truth merely because its old output is reproduced.

### 15.2 Optional checked environment-change stability

The [consumer-relative research account](../../research/recovery/consumer-relative-abstractions-and-plans.md#7-give-semantic-queries-change-sensitivity-contracts) develops a query/change sensitivity table rather than one global invalidation rule. Adding a proof can preserve a proof-insensitive proposition while changing a canonical evidence choice; enlarging the problem's feasible set can improve its optimum and invalidate an old exact answer. Monotonic knowledge growth about a fixed problem is not the same as changing that problem. The query, access view, evidence policy and admission boundary determine the relevant comparison.

Exact-input revalidation remains the initial reference behavior. A later result-specific **CheckedEnvironmentStability** artifact could justify reuse across a defined class of environment changes. It would bind the exact query/result and guarantee, old and new input views or checked change description, relevant dependency/extractor profiles, permitted change class, and evidence that this particular guarantee is preserved. A producer's assertion that a change is “unrelated” is not such evidence.

| Query or artifact | Candidate stability condition; not a universal rule |
| --- | --- |
| Exact declaration lookup | Unrelated registrations do not affect the exact declaration/content binding or the requested access view |
| Explicit model selection | A new competing model does not affect the fixed choice, provided its selected evidence, interface, and required admission remain valid |
| Implicit unique selection | A new eligible competitor defeats the original uniqueness guarantee; negative dependencies cannot be dropped |
| Fixed imported module | New models do not reinterpret it; evidence admission and dependency availability may still need fresh checks |

This could avoid invalidating every small result whenever an aggregate SSG root changes. Rust's projection-query pattern illustrates the narrower-input principle, not the soundness of this proposed Loom artifact.[^R16] Loom would still need exact reconstruction, collision handling, negative-dependency coverage, and view/admission contracts.

Preserving mathematical output is weaker than preserving every guarantee on the old result. A stability artifact cannot renew an admission epoch, restore a missing proof body, replay invalidated conditional reads, or duplicate an operational permission unless its selected contract actually covers that obligation. Reuse in a new request records the new request binding while retaining original provenance. If stability cannot be established within budget, fall back to exact revalidation or report interruption; do not guess freshness. This is optional sophistication, not an initial implementation requirement.

## 16. Powerful future reasoning without enlarging the trusted core

MG becomes more useful when it stores reusable construction and transport specifications, not only finished models. A product, opposite, restriction, quotient, completion, free construction, or localization can describe its required inputs, side conditions, output presentation, induced maps, and universal-property claims. A supported application creates a candidate and discharges the specified obligations; the name of the construction does not establish existence or executability.[^S2]

Quotients illustrate why these obligations matter. A lifted operation must be compatible with the equivalence relation. Lean’s quotient API requires a proof that a representative-level function respects that relation. For Loom, a construction or repair that depends on which representative happened to be chosen must remain unestablished or reject unless the required compatibility is proved.[^R12]

Algorithm contracts provide a complementary capability. They identify an exact problem interface, required properties, result relation, domain, operational conditions, and separately justified cost bounds. SRE can propose a structural match. MAE can propose an algorithm or transformation. The program’s authorization depends on the actual obligations, not on a classifier’s confidence or a suggestive mathematical label.

An obligation planner may return alternative plans: prove a law directly, transport a theorem through a checked correspondence, choose a different algorithm, or ask for an explicit model. Plans can be ranked heuristically. Only completed admitted obligations justify their use. A plan’s estimated cost is not a proof of algorithmic complexity or a promise of termination.

Reasoning engines may use e-graphs, rule evaluation, SMT, theorem-prover interfaces, or learned search in isolated workspaces. This draft selects no engine. A proposed engine must export enough exact subject and justification information for its admitted checking route, and must obey the request’s resource and cancellation boundary. It cannot install a new trusted rule by writing one into MG.

The system can also describe its own schema and checker contracts as mathematical or documentary content. This supports queries such as which claims depend on a particular rule version. Self-description does not confer admission on the described implementation. The trust root remains an explicitly controlled boundary rather than a theorem that cites itself.

A practical first user-facing feature is a textual explanation of why an operation was selected or rejected. For F05 on True, it should identify the model, operation, actual argument, exact domain, and the false domain obligation. For an underconstrained model choice, it should expose the eligible alternatives or explain why uniqueness could not be established. Such explanations use the same records as the decision; an attractive visualization is optional.

### 16.1 From retained mathematics to useful checked work

An optional [justification and algorithm planning workspace](../../research/recovery/consumer-relative-abstractions-and-plans.md#5-use-derived-justification-hypergraphs-for-planning) can organize joint premises as AND dependencies and alternative derivations as OR choices. Ordered premise occurrences, usage constraints, recursion and shared work prevent treating it as an arbitrary Boolean circuit or an additive cost tree. An unsupported cycle cannot justify itself. This structure is derived privately from exact available inputs; it is not a fourth graph authority or a new mandatory persistent MG record.

Typed plans can compose recognition, reduction, quotient, solution and witness reconstruction. Each edge carries its actual relation and residual obligations. A feasible answer to a minimization relaxation is not by itself a lower bound on the original optimum; an exact or certified bound needs the appropriate direction and coverage. Recognition and constructive reformulation remain equally legitimate routes. Estimates may guide plan ranking. An exact best-plan claim additionally identifies its candidate space, objective and completeness justification; minimizing an estimated score exactly does not establish the fastest actual execution. Neither heuristic ranking nor exact selection substitutes for the contracts required to consume the selected result. These are research options developed in the same account, not a selected planner implementation.

The [CORE9 research companion](../../research/recovery/recovery-to-target-design.md)
develops these proposed capabilities without enlarging the Foundation selection
or making this graph draft governing. The paired books teach the running
examples; the companion owns research alternatives, not duplicate language rules.

Retaining mathematics can be useful before executable admission. A retained
presentation can answer which operations, domains and law premises a proposed
interpretation must address. A separately justified reduct can answer which
obligations remain after forgetting an operation. Each result names its exact
presentation, mapping and query guarantee. Retention alone proves no laws; a
native query is not automatically a translated Loom theorem. Unsupported
translation should preserve the object and independently available capabilities.

Structural recognition and constructive reformulation are both first-class
research routes. Recognition establishes a property of an existing subject;
construction produces a new subject with checked correspondence. A sufficient
recognizer can decline a true property. Sorting a sequence cannot pretend to
prove that the original was sorted, especially where order or effects matter.

Keep three alternative sets distinct: justifications for one fixed
claim/model/context; distinct eligible models affecting semantic resolution;
and realizations of one selected operation under a fixed observation contract.
Another proof of AND does not introduce OR. Selecting faster code does not
authorize replacing AND by OR.

A prospective shared optimizer/editor *change description* can identify exact
before/after subjects, affected relationships, correspondence and residual
obligations. Each consumer reconstructs its own dependencies and permissions.
An editor repair is not an optimization proof; invalidation is not refutation
of an old theorem. Full recomputation remains the reference behavior. This is a
shared responsibility pattern, not a selected universal record or new pass.

A sorted slice carries the selected order and source/value correspondence; a
borrowed view additionally needs state and lifetime conditions. A reverse index
is an aid, not the mathematical relation itself. Boundary summaries state what
their consumer needs: all completions, optimum value, a chosen witness, or a
specified observation projection. Complete boundary tables are a useful
reference. Proved pointwise dominance can justify discarding a minimization
candidate without preserving every solution or observation.

Learned parameterized compositions may refer to shared subconstructions rather
than obligatorily expanding them. Their modular checking contract must bind
parameters, premises, evaluation, failure and usage behavior. Compressed
description, cheaper checking and faster execution are separate claims.
Learning such a composition need not install a new trusted inference rule;
workspace publication still follows §14's separate admission boundaries.

The first comparison remains reference recomputation versus checked reuse on
the same request and observation contract. The companion's finite arithmetic
probes illustrate one summary algebra, not a graph implementation or arbitrary
program equivalence. Residual-obligation encoding, reusable witness lifetime,
publication policy and catalogue granularity remain alternatives.

## 17. Open implementation choices and how to decide them

The logical separation is a proposed decision. Its physical realization remains open. The purpose of the following alternatives is to make a later selection evidential rather than aesthetic.

### 17.1 One store, several stores, or federation

A single shared immutable store with independent roots minimizes duplicated serialization and can preserve existing mechanisms. Separate mathematical and proof stores give proof bodies independent retention and fetch behavior. Federation allows multiple package repositories and trust domains but adds availability, package-selection, and failure semantics.

The leading hypothesis is shared record interfaces and independent roots, initially local, with proof bodies separately addressable. This is not a commitment to one physical database. Compare offline PSG replay, large-scope/small-use sessions, and old-reader lifetimes before choosing a deployment architecture.

### 17.2 Record-specific APIs or a schema-driven generic graph

Typed record-specific APIs make construction guarantees explicit but can become repetitive. A schema-driven engine reduces repetition but risks a generic path that admits records without their semantic checker. An embedded common envelope with closed per-profile record families offers a compromise.

This draft favors the compromise: shared encoding and traversal machinery, sealed semantic constructors, and explicit registered profile implementations. New mathematical theories should not require storage code, but genuinely new checking rules do require controlled implementation and admission. Merely loading a schema description cannot activate a checker.

### 17.3 Native foreign records or one universal mathematical representation

Native records maximize fidelity and minimize premature translation. A common representation improves cross-library queries but can conceal changes in binding, equality, partiality, or assumptions. Dual representation retains native content and derives common discovery indexes or checked Loom views separately.

Dual representation is the leading proposal. Compare lossless round trips and the inverse-at-zero, Lean-Sort, runtime-replacement, and plain-partial counterexamples before increasing the common representation’s authority. Searchable similarity projections can be lossy when explicitly labelled; semantic translations cannot silently be so.

### 17.4 Finite registered resolution or generated implicit candidates

Finite registered resolution is predictable and permits explicit completeness checks. Generated resolution is more powerful but can introduce unbounded search, alias-equivalence questions, and coherence obligations. Explicit construction requests capture much of the utility without redefining implicit uniqueness.

The first profile should keep implicit candidates finite and explicitly registered. A later query-directed finite-generation profile (§8) could establish completeness for a supported request grammar using finite branching and well-founded progress. Broader generation may instead return a weaker clearly qualified result. An arbitrary depth bound must not select meaning from the prefix it happened to explore. Product-shaped completeness does not transfer automatically to all constructions.

### 17.5 Full checking, checked reuse, or proof-producing queries

Full reconstruction is a strong reference path but can repeat expensive work. Reusing live sealed authority can be efficient under a reviewed lifetime and invalidation contract. A proof-producing query can allow a relatively small checker to validate a result from a more complex engine, but only if its certificate genuinely establishes the required completeness and semantics.

Retain complete reconstruction as the baseline against which alternatives are compared. Admit reuse incrementally by consumer. The existing finite method does not acquire a new persisted-trust shortcut from this discussion. Measure cold and warm costs separately, including proof and index material required to justify reuse.

Slice certificates must cover consumer-root derivation, extractor adequacy, and exact reachability or an explicitly named superset (§9.2). Query traces preserve their distinct replay semantics. Checked environment-change stability (§15.2) is a further optional alternative, not a prerequisite for the initial exact-input baseline.

### 17.6 Compact expression sharing

Closed-term sharing is easiest to validate. Context-indexed sharing can save more space but makes binder/context equality a critical dependency. Storing entire declaration-local trees avoids some reference complexity but may repeat substantial data.

The choice remains open pending exact workloads. Required tests include same-spelled variables under different binders, substitution into shared fragments, recursive groups, and reloading without the original arena. No performance result is claimed for any option.

### 17.7 Read-only explanations or editable semantic views

Read-only explanations can be derived from existing authority and are the preferred first interface. Editable optics or graph views require additional frame, identity, snapshot, and revalidation rules. A lawful lens does not automatically preserve the proofs attached to its focus.

Defer write-through semantic editing until there is an actual consumer. A setter must produce a private candidate, not mutate a published record. Navigation convenience cannot bypass the publication contract.

### 17.8 Decision register for the next review

The status here is local to this speculative draft. **Proposed rule** means a boundary this text recommends; **leading hypothesis** is a preferred option still needing comparative evidence; **open** deliberately leaves multiple options. None is an adoption decision. A profile must choose a coherent combination before implementing authority-bearing behavior.

| ID | Question | Present disposition and alternatives | What would discriminate the options? |
| --- | --- | --- | --- |
| D1 | Scope organization and publication | Proposed rule: distinct MG/SSG/PSG owners and roots; shared storage allowed. Leading compound-command rule: independent commits with explicit partial success; coordinated publication remains an explicit alternative | Unrelated catalogue changes, local-only declarations, PSG failure after MG commit, and concurrent readers |
| D2 | Physical storage | Leading hypothesis: shared immutable interfaces, separate roots and addressable proofs; separate stores or federation remain viable | Broad-scope/small-use workload, offline replay, retention failures, and old-reader lifetime |
| D3a | Binding representation | Open: exact binder-coordinate, free-reference, context and equality conventions; §5 retains index-based and locally nameless candidates | Capture-avoiding substitution, empty-carrier contexts, and repeated binders |
| D3b | Sharing granularity | Open: declaration-local trees, closed-term sharing, or context-indexed sharing; this composes with the binding choice | Storage cost, reload without an arena, and rejected cross-context reuse |
| D4 | Foreign representation | Leading hypothesis: faithful native payload plus checked views; richer common representation remains open | Lossless retention; Sort, inverse-at-zero, runtime-replacement, and plain-partial bridge failures |
| D5 | Resolution universe | Proposed initial rule: finite registered candidates. Query-directed finite generation is a named later alternative with request-specific completeness; other queries declare their own guarantees | Unresolved competitors and unbounded constructions cannot prove absence/uniqueness; bounded grammar coverage must be established |
| D6 | Evidence, admission epochs, and proof choice | Proposed boundary: snapshot-scoped admission with named acquisition/publication/use points. Leading rule: current-admitted publication conflicts on epoch change; explicit revocation remains an alternative. Pinned finite evidence choice initially; erasure is profile/consumer-specific | Checker withdrawal between preparation and publication; alternative justifications versus changed selected witness data; no ambient latest policy |
| D7 | Checking strategy and dependency guarantees | Baseline: independent reconstruction. Slice/reuse candidates require consumer roots, adequate extractors, exact-versus-superset guarantees, and distinct query traces. Environment-change stability is optional | Wrong roots, disconnected slices, hidden payload references, conditional replay, policy/view changes, and cold/warm agreement |
| D8 | Abstract modules, opacity, and instantiation | Proposed boundaries: joint parameter obligations and enforced client/producer views. Open: applicative/generative identity and interface/implementation/build identity factorization; neither implies runtime sharing | Same-argument instantiations, individually lawful but jointly invalid models, opaque-body access, and linear runtime instances |
| D9 | Local-to-global declaration identity | Open: retain exact local origin or publish a distinct declaration with checked correspondence | Replay, private dependencies, aliasing, and downstream cache identity |
| D10 | Offline availability | Open: owned self-contained export, externally retained dependencies, or both as distinct artifact profiles | Remove a required proof/index body; verify the precise promise fails without a false semantic result |

The next proposed experiment exercises D5–D7 together with admission/sealing and one D8 opacity boundary. Appendix C.1 defines one bounded scenario and perturbation matrix; it is prepared for separate authorization, not executed or made a compiler gate. D8 and D9 identity choices stay open until a concrete source/module use case selects their behavior. The table is a review agenda, not a new gate framework.

## 18. Evolution from the existing compiler

The architecture should be evaluated before new persistence and local-selection APIs become difficult to change, but it must not halt the current compiler repair stream. A demonstrated defect in a currently used boundary still receives a bounded repair under its existing authority. Broader restructuring requires separately selected scope.

The first design checkpoint fixes ownership, identity dependencies, supported transaction batches, query outcomes, and the admitted initial record/profile vocabulary. It compares the existing bundle architecture with the shared-record/separate-root proposal on the design probes in Appendix C. Existing MG1–MG4 identity and canonicalization facilities are candidates to retain or adapt, not evidence that every successor capability already exists.

The first implementation checkpoint remains local. W2-ID can establish exact record/reference shapes, decoding, lifetime, and formation-level guarantees under the selected encoding contract. It cannot mint satisfaction, translation soundness, or executable use. W2-ALG supplies the selected interpretation, certification, selection, inclusion/reduct, and realization capabilities. W2-GEN preserves their semantics through actual admitted substitution and erasure.[^S4][^S5]

Global catalogue selection, broad Lean ingestion, admitted general transports, and research engines can follow their owning integration work. A local program with no global imports may use an empty external SSG plus its local mathematical scope. The logical three-way model does not require three servers, three materialized copies, or three additional compiler passes.

Migration preserves exact predecessor records and their original checking scopes. An old checked artifact is either reused under a demonstrated compatible contract, rechecked into a new version, retained as historical material, or explicitly rejected for the requested use. Matching names, current test totals, or new schema descriptions do not transfer authority.

A minimal successor demonstration should establish the three-scope invariants with the selected Boolean examples, show that local declarations never require global publication, and seal a program dependency bundle that can be revalidated offline at its advertised level. A faithful foreign declaration outside Loom’s executable fragment can be used as a representation-only probe without requiring the complete importer to be finished.

This draft does not add a new registry gate or reopen adopted W0 evidence. It proposes decisions for future owning contracts. A measured benefit, an exact compatibility story, and discriminating negative tests—not the attractiveness of a new vocabulary—justify replacement of an existing component.

---

## Appendix A. Proposed record vocabulary

This appendix is a logical inventory, not a final wire-format enum or an instruction to allocate one node per row. Small values can be embedded; expressions and proofs can use specialized shared structures. Each implemented profile chooses a closed set of understood kinds and validation rules. Unknown kinds may be retained opaquely through a separate envelope, but cannot enter admitted semantic queries as understood content.

| Record family | Meaning and minimum binding | Typical owning scope |
|---|---|---|
| Foundation / LogicProfile | Exact syntax, judgments, equality, partiality, and checking-contract version | Reusable declaration in MG or an explicit local profile reference; admission external |
| Declaration / DeclarationGroup | Exact owner, origin, kind, content relationship, and admitted recursive-member structure | MG package or PSG local module |
| TheoryPresentation | Sort and symbol declarations, laws, inclusion references, and profile | MG or PSG |
| SortDeclaration | Abstract theory-owned domain; not its interpreted ValueSpace | Within a theory |
| OperationSymbol / RelationSymbol | Ordered signature; operation domain or predicate role; exact declaration origin | Within a theory |
| Context / Binder / Substitution | Ordered scoped variables and assumptions; exact instantiation images | Declaration-, claim-, or program-owned; often embedded |
| Expression / Term | Profile-tagged references, literals, applications, binding, and other admitted forms | Owned expression structure; not necessarily a globally named node |
| Formula / Judgment | Exact logical form, context/profile, and judgment role | Theory, claim, or derivation |
| ValueSpace / SemanticCarrier | Semantic domain and element identities where represented; no physical layout | MG or PSG interpretation |
| Morphism / MathematicalRelation | Defined semantic operation or predicate, under its own profile | MG or PSG |
| Interpretation / ModelCore | Complete exact symbol-to-semantics bindings for an identified presentation | MG or PSG; satisfaction separate |
| InterpretationBinding | Interpretation, source symbol, target semantics, and relevant signature/domain | Owned by one interpretation |
| Claim / InstantiatedObligation | Judgment with exact subject, context, interpretation, substitution, and assumptions | MG reusable claim or PSG use obligation |
| EvidenceArtifact / DerivationApplication | Proof/replay payload or rule application with ordered premises and conclusion | Separate evidence interface, referenced by MG or PSG |
| Translation / MappingApplication | Classified source/target mapping, chosen path, and preservation obligations | MG reusable specification or PSG application |
| ConstructionSpecification / ConstructionApplication | Required inputs, side conditions, output contract, induced maps; exact application | MG specification or PSG/local result |
| AlgorithmContract | Problem interface, requirements, result relation, operational and optional cost claims | MG reusable specification; PSG selected application |
| RealizationSpecification / CheckedRealization | Claimed or checked relation between exact semantics and implementation identity | MG reusable relationship or PSG/compiler use; physical authority remains external |
| ForeignDeclaration / ForeignEnvironment | Faithful native payload, origin/profile, dependencies, and checking references | MG; optional session/program references |
| PackageManifest / CorpusSnapshot | Exact published inventory and dependency roots | MG |
| EnvironmentSnapshot / SessionOverlay | Pinned package scope, profiles, visibility, and policy references | SSG |
| LocalResolutionScope | Lexical/local declarations and explicit mathematical parameters | PSG construction or explicit session overlay |
| ResolutionJustification | Query, exact candidate scope/profile, selected result, and completeness basis | SSG/PSG request result |
| EligibilityEvidenceBasis | Exact admissible evidence/registration inventory or declared derivation rules and fixed premises | Resolution request bound to SSG and local inputs |
| ProgramMathematicalModule / ExportInterface | Local mathematics, fixed dependencies, ordered jointly constrained parameters, and admitted client observations | PSG |
| InterfaceView / ImplementationBinding | Client-reasoning versus producer-validation permission; exact implementation/interface correspondence | Module/checker boundary; physical byte access is separate |
| ProgramJustificationBundle | Selected evidence, translations, and mathematical-use dependencies | PSG, with compiler-owned operational references |
| ProgramSeal / GuaranteeProfile | Exact subject and consumer, reconstructed obligations/discharges, explicit residuals, projections and lifetime requirements | PSG validation boundary; not a permanent live capability |
| DependencyProjection / SliceWitness | Consumer-derived roots, adequate versioned extractors, and exact-reachable or explicit-superset coverage | Schema/profile contract and proposed package-validation interface |
| QueryValidationTrace | Exact observations, subcomputations, control/read-order information, reasoning view, and reuse contract | Query engine; not a substitute for mathematical dependency projections |
| CheckedEnvironmentStability | Optional result-specific preservation guarantee for a checked class of environment changes | Future reuse checker; not an initial requirement or renewed operational permission |
| AdmissionEpoch / EvidenceAdmission / UseAuthorization | Immutable policy identity versus exact acquired capability, subject, evidence, context, and publication/use lifetime | Scoped admission/consumer layer, not unqualified mathematical content |
| PersistentSemanticRef / LiveReferenceCapability | Stable typed semantic subject versus execution-local resolver generation and access lifetime | Semantic record versus live resolver; distinct encodings and guarantees |
| RetentionCommitment / ExportManifest | Exact promised dependency availability and validation projection | Storage/export interface; no mathematical admission |
| ValidationReceipt / ExecutionReceipt | Actual checked inputs, implementation/run/configuration, outcome and resource provenance | Evidence/provenance interface |
| Candidate / SearchPlan / DiscoveryAnnotation | Tentative results, rankings, hypotheses, alternatives, and unfinished work | Reasoning workspace or explicitly non-authoritative catalogue annotation |

A public `Structure` view can present a theory, interpretation, construction, or related mathematical object without erasing which one it is. A `Relation` view can expose mathematical predicates without conflating them with bookkeeping links. `Sort` remains a concrete semantic declaration role. These views are useful presentation abstractions, not alternate unchecked constructors.

## Appendix B. Relationships and their checking contracts

Relationships are typed projections of records or explicitly owned records themselves. There is one authoritative source for a relationship. Storing its reverse or an index entry does not create a second independent truth. For every enabled relationship, the schema specifies endpoint kinds, arity, order, multiplicity, owner, validation rule, dependency projection, and permitted consumers.

| Family | Representative relationship | Required qualification |
|---|---|---|
| Declaration ownership | `declares`, `owned_by`, `member_of_group` | Exact containing declaration/group and member coordinate; no inferred ownership from display names |
| Packaging | `imports`, `exports`, `requires_package` | Exact revision, dependency semantics, visibility mode, and interface |
| Interface observations | `may_unfold`, `exposes_equation`, `validates_implementation` | Exact consumer view; hidden byte access does not authorize a client equation |
| Expression structure | `argument(i)`, `binds(i)`, `references`, `has_body` | Position, multiplicity, binder scope, expression profile; generally fields rather than independent graph assertions |
| Signature and domain | `input_sort(i)`, `result_sort`, `defined_when` | Ordered sort references and exact proposition/context; not an automatic executable predicate |
| Interpretation | `interprets_sort`, `interprets_operation`, `interprets_relation` | Ternary binding through one identified interpretation, not a bare symbol-to-object edge |
| Logical application | `uses_rule`, `premise(i)`, `substitution`, `concludes` | One explicit derivation application; joint premises cannot be confused with alternative proofs |
| Evidence | `evidence_for`, `counterexample_to` | Exact claim, foundation, assumptions and admitted checking semantics; a label alone proves nothing |
| Mathematical mapping | `includes`, `translates`, `restricts`, `is_reduct_of`, `maps_model` | Classified mapping record, direction, exact path, signature/domain/law obligations |
| Equality and transport | `definitionally_equal`, `proves_equal`, `witnesses_isomorphism`, `transports_along` | Named equality or relation profile and witness; no automatic persistent-node merging |
| Construction | `construction_input(i)`, `constructs`, `induces_map` | Construction application, exact parameters, side conditions and output guarantee |
| Realization | `realizes`, `corresponds_on_domain` | Exact model/operation, implementation identity, domain, and operational obligations |
| Selection and use | `selected_for`, `requires_obligation`, `authorized_at` | Exact query/use, environment/local scope, consumer and capability lifetime |
| Seal and discharge | `sealed_for`, `discharges`, `retains_parameter` | Reconstructed required inventory and explicit consumer guarantee; residual assumptions are not established premises |
| Dependency | `semantic_dependency`, `proof_dependency`, `resolution_dependency`, `build_dependency` | Consumer roots and adequate extractors; exact versus superset closure; no universal unqualified traversal |
| Query execution | `observed_input`, `called_query`, `controlled_by` | Trace-specific control/order and reuse guarantees; not automatic PSG mathematics |
| Provenance | `originates_in`, `checked_by`, `recorded_by` | Source or execution relationship, not mathematical entailment |
| Discovery | `similar_to`, `candidate_alignment`, `ranked_for` | Explicitly non-authoritative; cannot establish equality, completeness or uniqueness |

A logical edge can be materialized as a typed hyperedge record. For example, `InterpretationBinding(I, s, v)` is owned by interpretation I and maps source symbol s to semantics v. A theorem application identifies its context and substitution as well as its premises. Reducing these records to binary display edges is harmless for visualization only if authoritative reconstruction preserves the full record.

Some mathematical relations have inverses, symmetry, or transitivity. Storage links do not inherit those properties from suggestive names. Conversely, a reconstructed reverse ownership index is a query aid, not a new mathematical inverse. Cardinality constraints follow the record family: one operation interpretation is functional on its domain; a general mathematical relation need not be.

## Appendix C. Design probes before implementation selection

The following are proposed experiments, not executed tests. They are selected to distinguish architectures that can look equally convincing on five happy-path models. The catalogue retains focused cases for later profiles; C.1 is the one bounded combined experiment proposed next, rather than a request to implement every row.

| Probe | Required observation |
|---|---|
| Add unrelated content to MG | Old pinned SSG and PSG remain unchanged |
| Import a broad scope and use one model | Logical availability is broad; program closure and resident data need not duplicate it |
| Fetch a previously unloaded pinned record | No semantic scope change |
| Add OR beside formerly unique AND | New implicit selection becomes ambiguous or is re-established under an explicit policy; no incidental choice |
| Add an alternative proof of AND | No duplicate model candidate merely from alternative evidence |
| Leave another candidate’s eligibility unresolved | No unsupported uniqueness claim |
| Allow indefinitely nested model constructions | Search cutoff cannot masquerade as a complete candidate universe |
| Define a local theory and its model in one transaction | Supported batch resolves privately without global publication or insertion-order dependence |
| Alter declaration/content binding and rehash both | Semantic reconstruction rejects the inconsistent relationship |
| Alter recursive group membership | Independent decoding reconstructs the authoritative membership |
| Reuse same-spelled variables from different binders | No accidental substitution or expression sharing |
| Map two distinct sorts to Bool | Sorts remain noninterchangeable |
| Substitute a lawful OR implementation for selected AND | Realization rejects despite independent monoid laws |
| Use F05 on True | Exact-domain rejection persists even if implementation returns a value |
| Retain a foreign theorem outside Loom’s fragment | Faithful representation remains possible; translation/admission is unavailable rather than fabricated |
| Identify Lean Sort with Loom theory Sort by spelling | Representation/bridge rejects the conflation |
| Map total inverse-at-zero to partial inverse blindly | Domain-preservation check rejects |
| Import logical AND with a Lean OR runtime replacement | Logical checking alone cannot establish executable correspondence; native-code-dependent checking retains its extra trust boundary |
| Treat Lean plain `partial` as Loom `ExactDomain` evidence | Faithful retention remains possible; exact domain/realization requires a separate checked bridge |
| Connect theories through two different valid paths | Explicit path or admitted coherence required |
| Import a module fixed to model M1 into a session with M2 | Fixed mathematical meaning remains M1 |
| Export a branch-local claim or consume token | Assumptions and operational scope do not disappear |
| Add a stronger-assumption alternative proof | Independent weaker evidence remains separately admissible |
| Change checker admission policy | Historical replay and current acceptance produce separately scoped answers |
| Reload offline after proof-body deletion | Self-contained-validation promise fails explicitly |
| Fail after a private candidate mutation | Predecessor roots remain exact within that transaction; retained capabilities still obey their own admission/use lifetimes |
| Declare enormous decoded lengths or deeply nested payloads | Rejection precedes unsafe allocation/traversal/destruction resource events |
| Exhaust a child query’s budget | Aggregate request cannot be evaded; no false semantic answer |
| Run cold and warm resolution with insertion/deletion | Completed guarantees agree; interruptions and actual work are reported separately; invalidation dependencies are complete |
| Load an unknown profile or checker description | Opaque retention is not semantic admission or checker activation |
| Keep models fixed but add outside evidence for a competitor | Old inputs do not silently change; a revised request can change eligibility or ambiguity |
| Finish a derivation within an already pinned rule/premise basis | Search progress can establish a new result without changing the model universe; prior interruption was not ineligibility |
| Seal a conditional interface, then request closed executable use | Abstract requirements cannot be relabelled as discharged obligations |
| Omit a required dependency or use an unknown record as a leaf | Projection reconstruction rejects the incomplete slice |
| Withdraw the checker for one of two alternative proofs | New proof selection creates new admission; old receipts are preserved |
| Instantiate one abstract module twice with the same arguments | Identity and permitted cross-use follow the chosen applicative/generative rule, not build scheduling |
| Supply independently lawful models with a false joint sharing equation | Instantiation rejects the unsatisfied cross-argument obligation |
| Replace a witness whose chosen value is observed | Relevant mathematical identity changes or an admitted abstraction/equality argument is required |
| Reload the same semantic package in two processes | Persistent mathematical identity agrees; live handles may differ |
| Compare full-base checking with checked reuse | Equal completed guarantees and unchanged unrelated publications; work may differ |
| Publish two updates whose writes differ but whose selection scopes overlap | Conflict handling respects negative read dependencies |
| Export a branch fact with an unused possibly empty-sort binder | Export must preserve or validly abstract its full context, not drop it as irrelevant |

The comparison should report semantic behavior and rejection precedence alongside memory, decoding, checking, lookup, and reconstruction costs. No proposal is selected solely because it runs faster on a success path or because a diagram contains fewer boxes.

### C.1 One combined boundary experiment, prepared but not executed

**Purpose and scope.** Compare full independent reconstruction with a checked-slice/reuse candidate on the same small, fixed mathematical request. Exercise D5–D7, the seal/admission boundary, and a shared-store opacity case. This is an external design experiment for separate authorization, not a compiler implementation, source-syntax proposal, new gate, or claim about the live W1 lane. The experiment contract must pin fixture bytes, checker variants, expected guarantees, finite resource bounds, and output schema before execution. No harness has been implemented or run for this revision.

**Baseline fixture.** MG contains exact package revisions declaring AND and OR, two justifications E1 and E2 of the same fixed AND claim, and the selected F05 partial operation. The fixture profile must establish that the selected consumer cannot observe or extract data from E1/E2: they justify an already fixed interpretation, and no witness-derived value, index, or transport enters the construction. SSG0 admits only AND in the relevant finite implicit-candidate scope, pins both proofs, and selects E1 under policy epoch P0. For the withdrawal case, E1 and E2 have distinct identified checker dependencies so that P1 can withdraw E1's checker without withdrawing E2's. This is a hypothetical admission profile, not a change to Foundation's current evidence method.

The illustrative program exports f with an explicit fixed AND binding and g whose separate implicit request resolves to AND in SSG0. A branch-local conditional use of F05 retains its exact argument/domain hypothesis; the closed positive instance supplies False, while True cannot acquire a closed use guarantee. A producer-validation view also knows that an abstract T is represented using Bool; the client interface does not export that equation. These are mathematical fixture records, not newly admitted Loom source constructs.

The requested artifacts are a PSG mathematical core, selected justification and P0 admission record, an exact client-reasoning dependency slice covering both requested exports, and a self-contained package for a named offline validation procedure. Hidden implementation/correspondence material belongs to a separately identified producer-validation projection; the package declares both memberships and never promotes producer-only records into the client slice. The fixture includes a conditional query whose first observation chooses which later dependency can be read, and a disconnected closed component available for slice tampering. Full reconstruction derives roots from the consumer request, not from the candidate certificate. A separate payload-reference mutation checks extractor adequacy rather than just traversal of an existing edge index.

Each perturbation starts from the baseline or from the explicitly named prepared/committed state below. Do not accumulate unrelated mutations between cases. Compare results under the same guarantee/profile; an interrupted run is not an equivalence result.

For a later prototype of the guarded publication boundary, place the epoch-change injection on both sides of the selected check/commit linearization point, not only before preparation. A withdrawal ordered before commit must prevent the current-admitted publication. A withdrawal ordered after a valid commit does not erase that historical publication; later use acquires its required authority anew. This tests the absence of a check-then-publish race without inventing an already implemented synchronization mechanism.

| Perturbation | Proposed discriminating expectation |
| --- | --- |
| Publish unrelated MG content after SSG0 is acquired | Pinned inputs and existing mathematical identity are unchanged |
| Create SSG1 admitting OR to the relevant candidate scope | New implicit resolution for g is ambiguous; existing f and the already fixed SSG0 module remain AND |
| Select E2 instead of E1 with the same fixed claim and permitted observations | Justification/admission records change; this evidence-only replacement need not change mathematical identity |
| Withdraw E1's checker after P0 preparation but before current-admitted publication | Guarded epoch check reports admission conflict; P0 checked result survives only under its named guarantee. A separate P1/E2 re-admission can retain fixed mathematics |
| Certify only f when the consumer requested f and g | Independent consumer-root reconstruction rejects, even if f's closure is complete |
| Append the disconnected closed component to an exact slice | Exact-reachability validation rejects; an explicitly requested superset profile may permit separately classified extras without admitting them as premises |
| Hide a required reference in an operation/body/context payload omitted from the candidate edge index | Admitted record reconstruction/extractor check detects the missing dependency; a second traversal of the bad index is insufficient |
| Remove required selected offline evidence | Self-contained validation fails for availability/completeness, not mathematical falsity; silent fallback to unbundled E2 is forbidden |
| Change the controlling condition of the cached query | Old branch-dependent reads are not replayed as valid; re-execution or an admitted trace check establishes the new path |
| Give the client physical access to the hidden T implementation record | Access does not authorize unfolding or a producer-only cached reduction; an allowed abstract client observation still works |
| Cancel after a checked subresult but before the requested seal/publication | The subresult and interrupted receipt remain distinguishable; no stronger seal or live permission is manufactured |
| Commit the requested MG import, then fail PSG construction | Independent-commit mode reports the exact MG success and PSG failure; coordinated mode instead keeps all promised roots private until its group commit |

**Expected report.** Bind all inputs, request/consumer views, root derivations, direct-dependency profile, slice memberships, chosen evidence, policy epochs, query traces, and actual commit points. Compare full and candidate results for the same named guarantee, not merely matching root hashes. Record completed, rejected, conflicting, unavailable, and interrupted outcomes separately. Include observations needed to verify that hidden data and extra archive content did not enter client reasoning. Report actual performed work and peak resources under preregistered bounds; resource exhaustion cannot be converted into a negative semantic result.

**Stopping boundary.** A semantic disagreement or a producer-controlled expected-root oracle blocks selection of the candidate design. Missing experimental evidence remains unestablished. Success could inform a later owning contract; it would not adopt this specification, authorize a database/module API, certify a Lean importer, or advance the compiler. Query-directed generation, proof-relevant foundations, and applicative/generative selection remain outside this first experiment.

## Appendix D. Narrative specification style and later target reformatting

This draft uses an explanatory specification rather than a gate ledger as its reading spine. Three published sources informed that choice. The Haskell 2010 Report progresses from an introduction through language constructs and modules, then provides a consolidated syntax reference. WebAssembly separates abstract structure, validation, execution, and concrete formats, with embedding concerns kept distinct. The Rust Reference uses explicit definitions, cross-links, notes, examples, and rule identifiers, although it explicitly targets reference use rather than sequential introduction.[^R1][^R2][^R3]

For Loom, the proposed chapter pattern is: explain the problem, define the objects, state their required behavior, demonstrate one ordinary use, show a discriminating failure, and then discuss rationale or unresolved alternatives. Definitions should appear before the architecture relies on them. A negative example should explain which guarantee failed, not merely announce `REJECTED`.

Normative precision need not require all-caps obligation lists. A paragraph can clearly require exact identity or forbid implicit policy changes. Stable anchors and a generated conformance index preserve reviewability without forcing the reader to learn every gate code first. Tables belong where they compare real alternatives or provide an inventory, not in place of the argument connecting the concepts.

A future target rewrite should keep three complementary views. The narrative specification explains and defines the language/compiler contract. A machine-readable obligation index binds exact clauses and tests. A dated implementation/evidence ledger records what the current source establishes. None should silently substitute for another.

Reformatting the target is not permission to drop qualifications. Map every existing TARGET requirement and any split sub-obligations to exact new sections, preserve conditional triggers and negative requirements, and identify real semantic changes separately. Moving text can change current parser/digest behavior even when its intended meaning is unchanged; that tooling migration requires an explicit comparison and versioned acceptance, not a claim that formatting is automatically nonsemantic.

The rewrite should not continuously interleave “not implemented yet” and historical gate receipts into the conceptual chapters. Put dated status in the implementation ledger and link it from the relevant section. Conversely, examples in the narrative must identify unsupported or future syntax rather than making the language appear more complete than it is.

This draft is an experiment in that structure, not a mechanically equivalent rewrite of the existing 185 requirements. It introduces proposed architecture and leaves identified choices open. No conformance transfer follows from its readability.

## Appendix E. Sources, provenance, and scope of research

### Supplied design sources

[^S1]: **Scope-separation review**, especially §§1–8 and §§10–11. Develops the MG/SSG/PSG scope distinction, separate reasoning workspaces, faithful foreign content, logical availability versus residency, and separate program closures. Re-delivered as attachment `6e9b1241-b658-4e6e-8e8b-19d9699524d3/pasted-text.txt`; verified SHA-256 for this iteration: `bf0c56c7c55431c5f4b43743b667376a6c4f79da0859d865f283a184ebc1d0fe`. This identifies the delivered copy, not the original author's differently wrapped input bytes.

[^S2]: **Additional architecture and node/edge review**, especially §§1–6. Supplies the encoding/desugaring distinction, generative-resolution issue, coherence, separate-compilation interfaces, local scopes, evidence-alternative discipline, and proposed record/edge families. Re-delivered as attachment `6ab9849c-1ce2-48bf-9602-50076887da47/pasted-text.txt`; verified SHA-256: `9ccf2b969a3b607ba9b36acb89dd1e550562f2031fbecbb1cfd4dc09fcd59787`.

[^S3]: **MasterGraph design reassessment**, especially MGR-01–MGR-08 and §5. Its validation, staging, overlay, and repeated-work observations are attributed source-assessment findings, not probes rerun for this draft. The original draft cited supplied bytes `89bf0a71e9637632a6e647e79607118dd1fa88469230a0bd5848af60ef12c1eb`. The current repository edition, `docs/audits/MASTERGRAPH_DESIGN_REASSESSMENT_2026-09.md`, has SHA-256 `eaf3ddacdcc9fb3a3db4cd40339c688d35c8d02186b7c125e803020f6063245e`; these are distinct file revisions, not interchangeable hashes.

[^S4]: **Local Static Algebra and Checked Theory Interpretation**, Foundation-1-R1 postimage, `LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md`, especially LA-01–LA-11 and LA-14. The exact finite profile, interpretation/certification/realization separation, domain rules, and gate ownership remain predecessor constraints rather than new claims of implementation. SHA-256: `33e809537aca9376ad02854e79ec313152f465f52548d47c620c3eb468b28928`.

[^S5]: **MasterGraph schema v1.3 — local-algebra proposal.1 addendum**, Foundation-1-R1 postimage, especially S-01–S-05. Defines the existing successor record responsibilities, identity separation, and unresolved wire-format boundary. SHA-256: `1ca063cb2b33146953418265f04d5cf57d1a6db67bdf8b75e3e81bded1b755ca`.

[^S6]: **MasterGraph storage v1.3 — local-algebra proposal.1 addendum**, Foundation-1-R1 postimage, especially ST-01–ST-05. Defines reconstruction, lifetime, whole-request accounting, and atomic failure requirements. SHA-256: `ba2368ebff1c16f5d0ce8b75cb10bf0bc04f56f3cff77241de8be9ff7c6da38d`.

[^S7]: **Broader MasterGraph architecture review**, supplied as attachment `023f5bea-09d1-4679-af3b-25fe30afd2e0/pasted-text.txt`. Develops contextual evidence, compositional knowledge, query completeness, isolated reasoning engines, and comparative architecture candidates. Verified SHA-256: `38c79a132ec847fa571f3ae26ba6f185fe86a01e42f29d3c17f9bd2f3d0464f0`. Its external comparisons are review suggestions, not new Loom dependencies.

[^S8]: **Boundary-refinement review: Keep the architecture**, supplied as attachment `2c658a06-3d41-4b98-981b-1583d600cec6/pasted-text.txt`, SHA-256 `2c802229602f4373fe4cde8d54cb702c84079f371181652a20b5974009b6bdc2`. Reviews the 115,308-byte draft with SHA-256 `c4d7d967bf542eb06299ff9ab49c94e1f214bd604ab34c6e9d3ba76c73a3f77e`. Its ten sections are incorporated in §§7.2/13 (epochs/lifetimes), 9.2 (roots/extractors/slices), 15 (query traces), 12.3 (opacity), 10.2 (observable evidence), 6 and Appendix C (Lean cases), 8/15.2/17 (optional generation/stability), 12/12.1 (joint arguments/runtime identity), 3.5/14.2 (transaction scope), and Appendix C.1 (combined experiment). The review reports no executed design probes or live-repository audit.

The author’s original draft handoff, attachment `083db8a7-e22e-4edb-b32f-a250c6d72569/pasted-text.txt`, was read during the preceding iteration (SHA-256 `a279be6188a2edc698fb135f5c66a686eb4a8db69df1312264bbefad927a3d4a`). It explains intent, not independent validation. That iteration began at SHA-256 `9406c71b62fed528bab752d9c3dab72de4f488de65f432ef0d00212bf710efa1` and produced the `c4d7d967…3a3f77e` bytes reviewed by S8. For this boundary-refinement pass, those complete reviewed bytes were preserved in an external evidence snapshot before the working document was moved from Downloads to `docs/spec/drafts/LOOM_MG_SSG_PSG_ARCHITECTURE_v0.1-draft.1.md`. The repository holds one evolving draft; its filename is not an immutable content identity.

Foundation source references S4–S6 were checked against the installed files in `C:/Users/gregg/Loom-release-repair`. The routing record `docs/audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json` has SHA-256 `9d0b7610d88ca5d8c72c6f5614fa0d01d6257acc2bcc545a3ecd11758b708eab`. It records documentary successor authority, `implementation_authorized=false`, no conformance claim, and no old-evidence transfer. It does not adopt this architecture draft.

### Primary external references consulted

The following primary references support specific comparisons and explanatory claims. They are not adopted Loom dependencies or proof of Loom’s proposed soundness. Their web pages were checked during the 9 September 2026 iteration; these are live documentation URLs, not a pinned executable toolchain. No compiler dependency was selected or installed.

[^R1]: [Haskell 2010 Language Report](https://www.haskell.org/onlinereport/haskell2010/), contents and organization. Used only as a structural model for progression, modules, and a separate syntax reference.

[^R2]: [WebAssembly Core Specification](https://webassembly.github.io/spec/core/), document structure, and [specification family](https://webassembly.github.io/spec/). Used for separating abstract structure, validation, execution, concrete representation, and embedding. No WebAssembly numeric or execution semantics are imported into Loom.

[^R3]: [The Rust Reference — Introduction](https://doc.rust-lang.org/reference/introduction.html), particularly its conventions and account of reference-oriented organization, rule links, examples, and notes. Used for presentation ideas, not as a claim that the Reference is a sequential tutorial.

[^R4]: [MMT — The MMT Language](https://uniformal.github.io/doc/language/), structural levels versus objects. Used for the distinction between declarations/modules and binder-aware expressions, not to select MMT as Loom’s kernel.

[^R5]: [MMT — Includes and Implicit Morphisms](https://uniformal.github.io/doc/language/implicit.html). Used as an architectural comparison for explicit module-morphism paths and implicit behavior; Loom’s coherence profile remains to be selected.

[^R6]: [Lean Language Reference — Validating a Lean Proof](https://lean-lang.org/doc/reference/latest/ValidatingProofs/). Used for the distinction between intended statement, checked proof, transitive assumptions, structural `.olean` trust, and execution of untrusted metaprograms. No Lean checking workflow was executed for this draft.

[^R7]: [Lean Language Reference — Universes](https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/). Used to distinguish Lean `Sort u` from a Loom theory sort.

[^R8]: [Mathlib.Algebra.GroupWithZero.Defs](https://leanprover-community.github.io/mathlib4_docs/Mathlib/Algebra/GroupWithZero/Defs.html), `GroupWithZero` and `inv_zero`. Used for the total-inverse-at-zero example. It does not assert an already implemented Loom translation.

[^R9]: [Lean Language Reference — Elaboration and Compilation](https://lean-lang.org/doc/reference/latest/Elaboration-and-Compilation/) and [Source Files and Modules](https://lean-lang.org/doc/reference/latest/Source-Files-and-Modules/). The former specifically describes persistent environment extensions and module initialization; the latter describes imports and visibility. They support the distinction between reproducing elaboration and retaining a selected proof dependency closure.

[^R10]: Leo White, Frédéric Bour, and Jeremy Yallop, [Modular implicits](https://arxiv.org/html/1512.01895), especially §2.2.2 on uniqueness and termination. Used as a precedent for the coupling of generated search and complete implicit resolution, not as Loom’s selected resolution algorithm.

[^R11]: [Rust Compiler Development Guide — Queries: demand-driven compilation](https://rustc-dev-guide.rust-lang.org/query.html). Used as an implementation precedent for dependency-aware queries, not proof that a particular Loom cache captures every dependency.

[^R12]: [Lean Language Reference — Quotients](https://lean-lang.org/doc/reference/latest/The-Type-System/Quotients/), especially lifted functions and respect for the equivalence relation. Used for the quotient-operation compatibility example. No quotient execution profile is admitted by this draft.

[^R13]: [Lean.Compiler.ImplementedByAttr](https://lean-lang.org/doc/api/Lean/Compiler/ImplementedByAttr.html). Documents runtime replacement, the lack of an equivalence check, and the additional concern for native-code-dependent proof checking. Used only to formulate the logical-definition/runtime-correspondence importer probe.

[^R14]: [Lean Language Reference — Recursive Definitions, Partial Functions](https://lean-lang.org/doc/reference/latest/Definitions/Recursive-Definitions/). Documents plain `partial` opacity and absence of a required termination proof. The mismatch with Loom `ExactDomain` is this draft's bridge-design conclusion, not a claim that Lean promises such a domain.

[^R15]: [Rust Compiler Development Guide — Incremental compilation](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html), especially “The query DAG.” Documents ordered reads and conditional-query invalidation. Used as a warning against unordered replay, not a selected Loom algorithm.

[^R16]: [Rust Compiler Development Guide — Incremental compilation in detail](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html), especially “The projection query pattern.” Supports the narrow-dependency comparison; checked environment-change stability is a proposed Loom extension, not a rustc guarantee.

### Verification limits

The preceding iteration read the original architecture reviews and handoff; this pass read the complete reviewed draft and S8, verified their input hashes, rechecked the identified Foundation contract bytes, and consulted the new primary references R13–R16. Document verification covers headings, tables, links, footnotes, decision/probe consistency, and the revised semantic boundaries. A separate bounded read-only review supplied contract-interaction feedback. The installed Foundation routing verifier passed again for 41 local records; that verifies the existing documentary route, not the soundness or adoption of this proposal. No source-level MasterGraph probe, Rust build, Lean proof check, benchmark, decoder proof, or compiler conformance suite was executed. The unrelated private compiler lane's Cargo edit/review matrices were not run for this docs-only change and no compiler gate completion is claimed. Proposed mechanisms and the Appendix C.1 experiment remain unexecuted.

The adopted Foundation payload remains `b40bcac60d2207711a314f4f5c0403575bc50940a12ef2d0c2d1dbd727e006b2`. This draft is a separate design artifact, not a new payload under that identity. The authorized change is this draft's documentary revision and relocation into the repository. Compiler source, adopted contracts, routing, historical evidence, and the overall language/compiler specification rewrite remain outside this edit scope.
