# Semantic Kernel v1.3 — local-algebra proposal.1 addendum

Package revision: Foundation-1-R1; scoped corrections only, with old postimages preserved.

Status: PROPOSED, NOT ADOPTED. Exact base D02: Semantic Specification v1.2,
SHA-256 `ac34a4896b7993fc5077fc116b421fbd600d5c0cadcf91198807d9f6363f4ef0`.
The identified clauses below are amended only for the successor profile. All
unlisted clauses remain as written in this base. Rule and argument correspondence
is in REFERENCE_EVIDENCE_MAP.md; no new formal proof or semantic test execution is
claimed here.

## K-01 — sorted partial signature

Amend SEM-THEORY-SORT-001, SEM-OPERATION-001, SEM-OPERATION-ARITY-001,
SEM-OPERATION-CATEGORICAL-REALIZATION-001 and SEM-RELATION-001 as follows.

A presentation has exact declaration-owned sorts, ordered operation argument sorts,
result sorts, ordered relation argument sorts and conditional laws. Each operation
has a positive exact-domain formula in its formal argument context. Sort equality
precedes interpretation; equal carriers do not coerce sorts. Terms are checked
variables, the sealed structural Unit inhabitant, or saturated operations. Nullary
application has zero arguments, introduces/consumes no binder, and returns its
declared sort; unary Unit and nullary are different. Algebraic arity remains
authoritative; Unit-to-result categorical realization is derived. Existing source
curried/tupled conventions remain explicit and unchanged.

The F01–F05 source-signature profile admits theory sort declarations and only
TheorySortRef in operation argument/result and relation argument signatures. It
admits no TheoryParameter or universe parameter. Concrete(ValueSpaceId), Parameter,
Apply, Product, Coproduct and Unit signature variants are not admitted in this
increment. Bool is selected by model interpretation, not a signature expression.
The sealed Unit term and singleton remain logic builtin authority; that does not
admit Unit as a user theory sort, parameter or source-signature carrier. Nullary
operations still have zero arguments and a derived categorical singleton domain.

Operation interpretations are complete specified partial-function graphs. Relation
interpretations are complete fixed extensions, not executable Boolean functions.
Abstract carriers may be empty. Structural Unit is one sealed singleton, not an
arbitrary user sort assumed inhabited. A total nullary operation into an empty
carrier cannot have a model; a nowhere-defined partial one can when its exact domain
is false in that interpretation.

## K-02 — context, formula and substitution

Amend SEM-LAW-001, SEM-LAW-QUANTIFICATION-001, SEM-PROPOSITION-CLOSED-001,
SEM-PROPOSITION-FAMILY-001 and SEM-BOUND-VARIABLE-CANONICALIZATION-001.

LoomPartialHornV1 formulas are True, strict sorted equality, strict relation
application and ordered binary conjunction. Defined(t) abbreviates t=t; it is not
unconditional reflexivity. Sequents have one ordered context and a positive premise
and conclusion. Every stored law is closed by its sole authoritative outer ForAll
binder sequence; its premise/conclusion may be represented by a tagged sequent
record referring to that exact binder owner. Operation domains use the operation's
ordered formal-argument context. A context handle never introduces a second
independent law binder list. Free/out-of-range/foreign-context variables reject.

The experimental context uses absolute V(i). Under n outer-to-inner binders, its
body translation is DeBruijn(n-1-i); beneath d additional checked binders it is
d+n-1-i. Reverse translation checks owner, depth, bounds and sort. This increment
admits only the flat first-order adapter, not arbitrary nested binder import.
Preserve binary association and argument order. Require round-trip and substitution
commutation; names do not authorize renaming or projection matching.

Simultaneous substitution maps every source-context variable to a correctly sorted
term in the target context and requires definedness of every image, including
unused variables. Substitution is capture-avoiding and simultaneous, not iterative
replacement. An empty context has one valuation; a context with an empty carrier
has none. These facts must hold in proof checking and finite evaluation alike.

## K-03 — strict semantics and the exact sixteen-rule checker

Amend SEM-EQUALITY-STRATA-001 and SEM-PROPOSITION-FIRST-ORDER-COMPLETE-001 only
by adding this distinctly versioned profile. Old Equal and the broader proposition
grammar keep their old meanings. A term application denotes exactly when its
arguments denote and their tuple occurs in its complete partial-function graph.
Equality is true only when both operands denote and agree. A relation is true only
when all arguments denote and the tuple belongs to its complete extension.

The admitted reference calculus has exactly the following rule tags. Premises must
refer strictly backward in a finite proof. Except instantiate, every premise has
the exact current context and premise formula. Each proof binds complete exact
theory content, not a name or digest alone.

| Tag | Required result / side condition |
| --- | --- |
| assume | The exact sequent premise, not an arbitrary assumed proposition. |
| true | True. |
| var | A checked context variable equals itself. |
| unit | The sealed Unit inhabitant equals itself. |
| axiom | Exact declared law or generated domain sequent; sound conditional on model-of-theory. |
| and | Conjunction of the two established conclusions. |
| left | Left component of an established conjunction. |
| right | Right component of an established conjunction. |
| sym | Reverse an established strict equality. |
| trans | Compose established equalities with an exact common middle term. |
| strict | From equality/relation truth derive selected operand/argument definedness. |
| app_strict | From application definedness derive a selected argument's definedness. |
| unit_unique | A defined Unit term equals the sealed inhabitant. |
| cong | Defined left application plus all corresponding argument equalities gives application equality. |
| rel_cong | Established relation plus all corresponding argument equalities gives transported relation. |
| instantiate | Exact-arity sorted simultaneous substitution; every image defined and substituted premise established. |

Unknown rules reject. General reflexivity for partial terms, arbitrary negation,
equality reflection, solver search, or unrestricted axiom trust are not additions.
Weakening, exchange and cut are derived only under the accepted side conditions.

## K-04 — exact domains and cycles

Amend SEM-PROPOSITION-DEPENDENCY-001, SEM-MODEL-TOTALITY-001 and
SEM-MODEL-EVIDENCE-001. Independently generate, for every effective operation f,
two distinct obligations in its exact argument context:

    Domain_f(args) => Defined(f(args))       SUFFICIENCY
    Defined(f(args)) => Domain_f(args)       NECESSITY

Bind direction, operation origin, context, domain formula and model substitution.
Neither direction may disappear because it seems tautological. Independently
generate each instantiated law as well. A complete model maps every required sort,
operation and relation exactly once. Missing mappings are malformed, not permissible
partiality. Every generated obligation must have one effective accepted disposition.

Finite cyclic constraints can be represented as theory content. The selected
automatic AcyclicDomainDependenciesV1 path rejects unsupported cycles; it supplies
no least/greatest fixed point. Representation, automatic inference, supplied proof
and model admission are distinct. This finite-first profile does not admit a new
cyclic proof/model route; one needs a separately reviewed profile.

## K-05 — finite satisfaction authority

Amend SEM-EVIDENCE-QUALITY-001, SEM-EVIDENCE-VERIFICATION-METHOD-001,
SEM-EVIDENCE-TRUST-BASE-001, SEM-EVIDENCE-ASSUMPTIONS-001 and
SEM-PROOF-IRRELEVANCE-001. FiniteExactModelEvidenceV1 means complete exact finite
checking of the regenerated obligation inventory and finite carrier correspondence,
under an admitted versioned checker and policy, with no external assumption leaves.
Every accepted witness proves its whole obligation. Multiple complete witnesses may
support one disposition; fragment union and general evidence DAGs are not admitted.
An axiom derivation is conditional on a model, never evidence that a candidate is one.

Evidence/Authorization binds the method, checker contract, policy and explicitly
identified semantic trust dependencies/assumptions. Actual host, process and run
environment belongs to ValidationReceipt. A platform fact affecting applicability
must be explicit under an admitted trust contract, not an undifferentiated run
fingerprint. Naming a fact does not admit it: this finite profile still has empty
external assumptions, and a new assumption needs separate profile approval.

Stored complete rows and a direct complete validator are potential encodings of
these semantics, but distinct implementation contracts. The accepted Python result
establishes the stored-row reference path only. A prospective direct validator must
independently reconstruct every valuation and strict result, finish every obligation,
and reject any true-premise/false-conclusion case. It must be replayed on load or used
under an explicitly admitted authority-lifetime contract. It cannot persist a Boolean
or hash as a replacement for evidence. A new direct method ID and proof/implementation
validation are required before use; it is not the old SDV1 row method under a new label.

The trust base includes presentation/binder validation, complete carriers, exact
tables, the evaluator, coverage enumerator and checker implementation. Code/table
realization is a separate trust/proof boundary. ModelCore is finalized before claims
and authorization; checker/policy/witness/run data do not enter its identity.

## K-06 — query status and negative evidence

Fixed-interpretation evaluation binds one complete candidate and valuation; it does
not assert theory satisfaction. An admitted-model query additionally binds current
certification authority and its complete content. Failed positive derivation is
NotEstablished, not False. False requires an independently established counterclaim,
complete finite evaluation, certified decision procedure, or separately admitted
negative-evidence contract. The selected minimum uses exact finite evaluation only.
This does not add arbitrary negation to positive Horn. AdmissionRejected and
ExecutionInterrupted also confer neither falsity nor authorization.

Both query subjects bind the exact theory, interpretation, ordered context, queried
formula, valuation and result. A tagged CandidateInterpretation subject cannot be
relabeled AdmittedModel without validating the exact current CertifiedLocalModelAuthority,
applicable policy and lifetime. Current means valid for the selected immutable
content/snapshot/policy, not the newest registry object. Full model recertification
per query is a method choice, not universal query semantics. A reused authority
must have independently validated construction and resolution/lifetime rules;
stale handles, caller flags, unchecked hashes and receipt Booleans are insufficient.
A false sequent counterexample additionally requires its premise true; it does not
establish global inconsistency or infeasibility of an unrelated fixed instance.

## K-07 — inclusion, reduct and resolution

Amend SEM-THEORY-MORPHISM-001, SEM-THEORY-EXTENSION-001,
SEM-THEORY-FLATTENING-001, SEM-THEORY-MORPHISM-VARIANCE-001,
SEM-THEORY-EXTENSION-COHERENCE-001, SEM-MODEL-RESOLUTION-001 and
SEM-RESOLUTION-POLICY-OVERLAY-001 only for the W2-local successor profile.

BoundedTheoryInclusionV1 admits a single-parent, total, injective-over-parent-owned,
exact stable-identity
parent-to-child mapping of sorts, operations, relations and laws. It preserves
inherited origin, signature, domain and law exactly under substitution. Reconstruct
the authoritative extension graph; flattened views are checked derived data.
General guarded maps, multiple-parent/diamond admission, witness transport and
conflict resolution are not provided in this profile. Old MG4 coherent diamonds,
records, evidence and decoding remain valid under their original scope.

A certified child supports a derived parent interpretation by exact projection.
Ordinary child certification checks extension consistency and the inherited
obligations of its effective child theory; it does not eagerly create parent
reduct authorities. When an explicit reduct authorization is requested, the
successor policy requires fresh complete parent recertification under the exact
parent policy. No child-only member leaks, no witness relabeling and no named
parent declaration is minted. The two selected reducts are explicit-path-only;
they do not enter implicit candidate registration. Equal core bytes do not merge
declarations or authority. Explicit eligible-model choice or exactly one eligible
candidate is required; names, registration order and pointer equality do not resolve
ambiguity.

## K-08 — specialization, erasure and executable use

At SEM-MODEL-RESOLUTION-001, replace the broad statement that evidence identity
participates in specialization with this scoped distinction: selected theory,
model interpretation, operation, semantic substitution and relevant semantic
assumptions participate in semantic meaning; alternative valid proof/checker/run
identities belong to authorization, not mathematical specialization identity.
Changing the selected operation changes semantic binding. Different admissible
witnesses for the same fact must not accidentally rename that binding.

Transient branch/state validity, ordinary invocation arguments and domain-discharge
proofs belong to scoped use authorization, not StableSemanticSpecializationIdentity.
An actual compile-time semantic specialization parameter remains in that identity;
an ordinary call argument does not. Only a named assumption that selects or changes
semantic meaning enters specialization identity. Optimizations must not specialize
shared code on a branch fact while hiding that determining assumption as transient.

Amend SEM-EVIDENCE-ERASURE-001, SEM-MONOMORPHIZATION-001, SEM-PHASE-MONO-001
and SEM-IMPORT-EXECUTION-SEPARATION-001 by requiring the exact semantic transfer
table in the local-algebra contract. Preserve SEM-MORPHISM-TOTALITY-001,
SEM-PARTIALITY-001 and SEM-OPTIMIZATION-AUTHORITY-001: mathematical undefinedness
is not an operational failure effect, and a law is not automatically rewrite
permission. A separately checked realization plus effect/usage/representation/LIR
and backend gates is required before executable use. No phase is skipped here.

## K-09 — unchanged kernel boundaries

SEM-IDENTITY-001, SEM-CANONICAL-COLLECTION-001,
SEM-STABLE-HASH-CYCLE-001, SEM-MASTERGRAPH-TRANSACTION-001,
SEM-PHASE-TRANSACTION-001 and SEM-FAIL-CLOSED-001 remain binding. New domains
must obey full-byte collision checks, recursive-group identity discipline,
independent reconstruction and atomic abort. No arena ID, physical pointer,
display-name lookup or successful historical receipt substitutes for those checks.
