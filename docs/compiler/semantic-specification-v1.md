# Loom Semantic Kernel Specification v1.2

Status: **normative semantic specification; conformance varies by requirement**  
Depends on:

- [Loom Semantic Charter v1.2](semantic-charter-v1.md)
- [MasterGraph Schema v1.2](mastergraph-schema-v1.md)

This document defines the semantic kernel that Loom's compiler phases and
knowledge importers must preserve. It is not a surface-language reference and
does not promise that every described schema entity is implemented. The
separate conformance audit records implementation status requirement by
requirement.

Normative statements use stable `SEM-*` identities. “Must” and “must not” are
requirements. Examples are explanatory unless their section says otherwise.

## 1. Semantic universes and value spaces

### SEM-VALUE-SPACE-001 — Value spaces are semantic domains

A value space denotes a domain of Loom values. Its identity is mathematical
and target-independent. It is not defined by a Rust host type, machine word,
memory layout, ABI class, or ownership plan.

A concrete value admitted to physical planning must belong to one concrete
value-space identity. Different value spaces may share a physical
representation, and one value space may admit multiple explicit
representations.

### SEM-IDENTITY-001 — Persisted identity is canonical semantic content

Persisted semantic identity consists of a stable declaration key and a separate
canonical semantic-content fingerprint as defined by MasterGraph Schema v1.2.
Arena IDs, insertion order, local paths, source spans, and target data do not
participate.

Semantic equality must not be inferred from compatible physical layouts or
equal source spelling. Imported entities additionally require compatible
qualified provenance.

### SEM-DECLARATION-IDENTITY-001 — Declaration identity preserves source identity

A stable declaration key names one qualified declaration from one structured
source artifact under one normalization contract. Independently declared
entities remain distinct even when their normalized mathematical content is
equal.

### SEM-CONTENT-EQUIVALENCE-001 — Content equality does not merge declarations

A semantic-content fingerprint supports deduplication diagnostics and
candidate equivalence checks. Equal content fingerprints do not merge stable
declaration keys. Linking declarations requires an explicit definitional,
propositional, or isomorphism witness.

### SEM-IDENTITY-CAPABILITY-SEPARATION-001 — Compiler capability is an overlay

Current import support, executable lowering support, compiler capability
version, and implicit-resolution policy do not participate in mathematical
identity. A compiler upgrade may change a support overlay without changing the
declaration key or semantic-content fingerprint.

### SEM-UNIVERSE-001 — Universe metadata is static

Universe parameters distinguish semantic declarations and participate in
stable identity. They never become runtime values or physical layout
components. An unresolved universe expression is admissible for semantic-only
knowledge but blocks executable lowering until a supported concrete
instantiation exists.

### SEM-UNIVERSE-IMAX-001 — Universe expressions preserve Lean `imax`

Persisted universe syntax admits `Zero`, parameters, successor, binary `Max`,
and binary `IMax`. `IMax` is not rewritten to `Max`; it carries Lean's
impredicative function-space behavior when the codomain is `Prop`.

### SEM-UNIVERSE-NONCUMULATIVE-001 — Lean universe checking is non-cumulative

An imported `Sort u` is not silently accepted as `Sort v` merely because
`u < v`. `Max` and `IMax` remain ordered binary syntax unless a versioned
normalization contract explicitly authorizes a canonical rewrite.

### SEM-UNIVERSE-CLOSED-IMPORT-001 — Persisted universes contain no metavariables

Every universe metavariable introduced during Lean elaboration must be solved
before a declaration is persisted. Each universe binder records whether it was
explicitly declared or inferred. Universe expressions remain static metadata.

### SEM-VALUE-EXPR-001 — Value-space expressions are structural

Schema v1.2 admits concrete spaces, value-space parameters, constructor applications,
finite products, finite coproducts, exponentials, and unit. Expression
association is semantic: `(A × B) × C` and `A × (B × C)` are not identical
expressions merely because a later representation could flatten them.

### SEM-STRUCTURAL-ASSOCIATION-001 — Structural constructors preserve binary trees

Product and coproduct expressions are binary. `(A × B) × C` and
`A × (B × C)` have different stable structural identities. Proposition
conjunction is likewise binary in Schema v1.2. Associativity may be expressed
through an explicit witnessed isomorphism or proposition, never by silently
flattening the syntax tree.

### SEM-CANONICAL-COLLECTION-001 — Every sequence declares collection semantics

Every variable-length field declares whether it is `Ordered`, a
`CanonicalSet`, or a `CanonicalMultiset`. Binder lists, operation arguments,
and theory members by ordinal are ordered. Direct dependency edges are
canonical sets. Serialization must not sort, flatten, deduplicate, or
reassociate a field without that field's declared collection contract.

## 1.1 Semantic equality

### SEM-EQUALITY-STRATA-001 — Equality kinds are not interchangeable

Loom distinguishes identical declarations, definitional equality under a
versioned contract, propositionally evidenced equality, and explicit
isomorphism. Physical representation equivalence remains outside MasterGraph.

### SEM-DEFINITIONAL-EQUALITY-001 — Definitional equality is contract-bound

Definitional equality records the normalization contract and external kernel
version that authorize it. Stable keys are computed from canonical elaborated
syntax, not by invoking arbitrary Lean reduction during hashing.

### SEM-ISOMORPHISM-NOT-IDENTITY-001 — Isomorphism does not collapse structure

An explicit isomorphism permits transport and authorized rewrites but does not
make its endpoints identical. Categorical associators relate the two binary
product trees without erasing their association.

## 2. Parameterized value-space constructors

### SEM-CONSTRUCTOR-001 — Constructor application is semantic substitution

A `ValueSpaceConstructor` declares ordered sort parameters and a result
value-space family. Applying it substitutes value-space arguments into those
parameters and produces a `ValueSpaceExpr::Apply` with stable semantic
identity.

Arity mismatch, an unsupported universe substitution, or an argument outside
the constructor's declared domain is a semantic error. The compiler must not
repair the application by boxing or erasing the unmatched parameter.

### SEM-CONSTRUCTOR-NOT-FUNCTOR-001 — Constructors have no implicit arrow action

Declaring `F<A>` does not define `map`, covariance, or functor laws. An arrow
action is a separate morphism schema interpreted by a separately evidenced
model. `Vector<A>` is therefore a parameterized value-space constructor; a
lawful `Vector` map is additional structure.

## 3. Morphisms and categorical constructions

### SEM-MORPHISM-001 — Morphisms have exact semantic signatures

Every morphism has one exact domain and codomain value-space expression.
Composition `outer ∘ inner` is valid only when the codomain of `inner` is
identical or definitionally equal to the domain of `outer` under the phase's
declared normalization contract. Propositional equality or isomorphism
requires an explicit transport morphism.

Source binding names and physical component counts are not part of morphism
identity. A morphism schema may remain parameterized in `CatGraph`; a morphism
entering `MonoCatModule` must be concretely instantiated.

### SEM-MORPHISM-UNIVERSE-001 — Morphism schemas bind universes explicitly

A parameterized morphism schema declares its ordered universe parameters
independently of its value-space parameters. Universe parameters participate
in declaration identity and substitution but are erased before physical
planning.

### SEM-MORPHISM-INSTANTIATION-001 — Morphism instantiation is total

Instantiating a morphism schema supplies exact universe, value-space, and
evidence substitutions for every declared requirement. Before executable
monomorphization, every universe substitution is closed, every value-space
substitution is concrete, every evidence requirement is resolved, and the
result has one exact semantic signature.

### SEM-MORPHISM-TOTALITY-001 — Totality is an explicit contract

Every morphism states whether it is total, partial with an explicit failure
signature, or currently of unknown totality. Well-formedness alone does not
confer a totality claim, and an unknown morphism cannot be used where totality
is required.

### SEM-MORPHISM-EFFECTS-001 — Effects belong to morphism compatibility

Every morphism carries an effect signature. Composition, substitution, model
interpretation, and optimization preserve the declared ordering and identity
of observable effects. Equal domain and codomain alone do not make two
morphisms interchangeable.

### SEM-MORPHISM-COMPUTABILITY-001 — Executability is explicit

A morphism is classified as executable, noncomputable, or semantic-only.
Noncomputable and semantic-only morphisms remain valid knowledge but may not
cross the executable monomorphization boundary.

### SEM-EVALUATION-ORDER-001 — Evaluation is strict and ordered

Arguments and let-bound expressions are evaluated before their consumers. A
conditional evaluates its condition and exactly one branch. Composition
evaluates the inner morphism before the outer morphism. Status and effect order
must survive elaboration, specialization, optimization, and lowering.

### SEM-PRODUCT-001 — Products preserve component identity and association

A product value contains every component simultaneously. Projections denote
semantic component paths, not byte offsets. Product association remains exact
until an explicit isomorphism or authorized representation mapping changes the
physical organization.

### SEM-COPRODUCT-001 — Coproduct values have exactly one active alternative

A coproduct value is introduced by one variant and eliminated by complete case
analysis. Inactive alternatives have no semantic value. A materialized tag,
variant offsets, padding, and poison rules belong to representation planning,
not to the coproduct's MasterGraph identity.

### SEM-EXPONENTIAL-001 — Callable values inhabit exponentials

An exponential `B^A` denotes morphisms from `A` to `B`. Function/environment
pairs, closure entry signatures, calling conventions, and capture layouts are
physical implementations of callable values and must not redefine exponential
identity.

### SEM-RECURSION-001 — Recursion is explicit and partiality-aware

General recursion is represented explicitly by the categorical recursion
construct admitted by the active compiler phase. A recursive definition does
not acquire a totality claim merely by being well formed. Tail recursion,
ordinary calls, and iteration may have different physical lowerings only when
they preserve the specified effects, statuses, and ownership behavior.

## 4. Algebraic theories and operation symbols

### SEM-THEORY-001 — A theory is a many-sorted specification

An algebraic theory declares ordered universe parameters, theory parameters,
theory sorts, operation symbols, relation symbols, laws, and explicit
extensions. These declarations are static semantic entities. A theory is not
a runtime object and does not prescribe one physical representation for its
models.

### SEM-VALUE-SPACE-PARAMETER-001 — Generic value-space parameters are distinct

A `ValueSpaceParameterId` binds a generic argument of a constructor or
morphism schema. It is not a theory sort and does not become one merely because
the same source binder is later used to build a theory.

### SEM-THEORY-PARAMETER-001 — Theory parameters are explicit context

A `TheoryParameterId` names a value-space-valued parameter available to a
theory declaration but not interpreted as one of the theory's carrier sorts.
Parameters have stable ordinals and exact value-space expressions.

### SEM-THEORY-SORT-001 — Theory sorts have their own identity

A `TheorySortId` names a carrier position interpreted by every admitted model
of the theory. Theory sorts, theory parameters, and generic value-space
parameters are different semantic categories and cannot be substituted for
one another without an explicit mapping.

### SEM-OPERATION-001 — Operation symbols are uninterpreted within a theory

An operation symbol has an exact value-space domain and codomain expressed in
the theory's sorts. It obtains executable meaning only through a compatible
model interpretation. An operation symbol must not be identified with a
primitive or `DefId` globally.

### SEM-OPERATION-ARITY-001 — Operation arity and source convention are preserved

An operation symbol records an ordered argument list, one result, and the
source application convention. A curried source declaration and a tupled
source declaration are not silently identified even when later categorical
realizations use extensionally equivalent morphisms.

### SEM-OPERATION-CATEGORICAL-REALIZATION-001 — Tuple realization is derived

The categorical morphism from an explicitly associated binary product of
operation arguments to the result is derived from the operation signature.
It is not the authoritative operation record. Nullary and unary operations
retain their exact arity rather than being encoded through accidental unit or
singleton-product normalization.

### SEM-RELATION-001 — Relations and predicates remain distinct

A mathematical relation is proposition-valued and need not be decidable. A
computable predicate is an executable morphism producing a Boolean value. A
decidable relation requires explicit evidence connecting the mathematical
relation to the predicate. The importer and compiler must not collapse these
categories.

### SEM-THEORY-MORPHISM-001 — Theory morphisms map complete signatures

A theory morphism explicitly maps source sorts, operations, relations, and
laws into a target theory and must preserve every substituted signature.
Unmapped or multiply mapped declarations reject the morphism.

### SEM-THEORY-EXTENSION-001 — Theory extension is an explicit inclusion

A theory extension records its child, parent, inclusion morphism, and imported
field origin where applicable. Inheritance is not modeled by copying parent
members into the child's authoritative declaration.

### SEM-THEORY-FLATTENING-001 — Flattened inherited views are derived

A flattened view may accelerate lookup and model validation, but it is derived
from the extension graph. It does not replace origin identity or participate
as independent authoritative theory content.

### SEM-THEORY-MORPHISM-VARIANCE-001 — Extension inclusions have fixed direction

If a child extends a parent, the signature inclusion is `parent -> child`.
The induced reduct on models runs contravariantly from a child model to its
parent model. Importers and validators may not reverse this convention.

### SEM-THEORY-EXTENSION-COHERENCE-001 — Inheritance diamonds commute

Two extension paths from a child to the same ancestor must induce identical
sort, operation, relation, and law mappings or carry an explicit reviewed
coherence witness. An incoherent diamond rejects theory extraction.

## 5. Quantified laws and propositions

### SEM-LAW-001 — A law names one proposition

A law records its theory, ordinal, name, and one proposition identity. Its
quantifiers live only in the proposition expression; the law does not carry a
second binder list. A law must not be represented as a runtime nullary Boolean
function.

### SEM-PROPOSITION-CLOSED-001 — Persisted propositions are closed

Every local variable in a persisted proposition is bound by an enclosing
quantifier, and every referenced theory sort, operation, relation, or external
declaration is valid in the proposition's declared context. Free import
metavariables and out-of-scope de Bruijn indices reject the transaction.

### SEM-LAW-QUANTIFICATION-001 — Quantification has one authority

`PropositionExpr::ForAll` is the sole authoritative binder structure for a
law. Import, hashing, substitution, and validation must not duplicate or
reconstruct a separate law-variable context.

### SEM-PROPOSITION-DEPENDENCY-001 — Proposition dependencies are explicit

A proposition records tagged direct semantic dependencies on propositions,
families, operations, relations, value spaces, morphisms, theories, and
imported declarations. Dependency order is canonicalized for stable identity
when the relation is semantically unordered. Missing or cyclic dependencies
are handled by an explicit proposition-system rule; they are never silently
discarded during import.

Tests and finite enumeration may support `TestedOnly` evidence. They do not
alter the proposition or imply formal verification.

### SEM-PROPOSITION-FIRST-ORDER-COMPLETE-001 — First-order logic is closed in scope

The authoritative proposition grammar contains `True`, `False`, equality,
relations, binary conjunction, binary disjunction, implication, equivalence,
universal quantification, and existential quantification. It is complete for
the declared first-order fragment without claiming dependent proposition
families or arbitrary higher-order proof terms.

### SEM-NEGATION-NORMALIZATION-001 — Negation has one canonical form

Negation is normalized as implication to `False`. The canonical encoder never
stores both an explicit `Not` form and an implication-to-false form for the
same proposition.

### SEM-PROPOSITION-FAMILY-001 — Parameterized propositions are authoritative

A proposition family declares ordered universe, value-space, and term
parameters plus a closed body relative to those binders. Instantiation is
exact substitution; a concrete `Proposition` is not used as a placeholder for
a parameterized family.

### SEM-EVIDENCE-SCHEMA-001 — Parameterized correctness uses evidence schemas

An evidence schema binds the same parameter classes required by its
proposition family and names the proof declaration. Generic decision
correctness and structural inverse laws reference evidence schemas rather than
concrete `EvidenceId` records.

### SEM-ALPHA-EQUIVALENCE-001 — Binder names do not affect content identity

Renaming a quantified variable without changing scope or occurrences preserves
the proposition's semantic-content fingerprint. Display names remain
diagnostic provenance only.

### SEM-BOUND-VARIABLE-CANONICALIZATION-001 — Bound variables use de Bruijn indices

Canonical proposition terms use de Bruijn indices. Batched binders extend
scope left-to-right, and index zero refers to the innermost binder. Invalid or
out-of-scope indices reject the transaction.

## 6. Models and resolution

### SEM-MODEL-TOTALITY-001 — A model is a complete compatible interpretation

An admitted model must interpret every theory sort, operation, and relation
exactly once and bind evidence for every law exactly once. Substituting the
sort interpretations into each theory signature must yield the exact signature
of its operation or relation interpretation.

Extra, missing, duplicate, or incompatible mappings reject the model
transaction. Partial models may be represented only by a separately named
future schema entity; they must not inhabit `AlgebraicModel`.

### SEM-MODEL-EVIDENCE-001 — Evidence discharges the interpreted law

Every law evidence binding must refer to evidence whose proposition is the
law's proposition under the same model substitution. Evidence for a textually
similar or layout-compatible model does not discharge the law.

### SEM-MODEL-RESOLUTION-001 — Implicit resolution is unique and policy-bound

Implicit model resolution succeeds only when exactly one eligible canonical
model matches the requested theory, concrete sort interpretations, and active
evidence policy. No candidate is an error; multiple candidates are an
ambiguity error. Explicit named selection must still satisfy the same theory,
sort, signature, and evidence checks.

Model and evidence identity participate in specialization identity even when
two selected implementations share a native ABI.

### SEM-MODEL-HOMOMORPHISM-001 — Model homomorphisms preserve interpretation

A model homomorphism is an explicitly evidenced family of morphisms between
corresponding sort interpretations that preserves every required operation
and relation. Each preservation witness records the generated commuting or
relation proposition and its evidence; it is not a reused theory-law binding.
A raw carrier morphism does not acquire this meaning automatically.

### SEM-SEMANTIC-ISOMORPHISM-001 — Isomorphisms carry inverse evidence

Isomorphisms are typed as value-space, model, or theory isomorphisms. Each
records the appropriate forward and inverse maps plus evidence or evidence
schemas for both inverse laws. An isomorphism authorizes explicit transports
but does not merge declaration identities or erase binary structural
association.

### SEM-HOMOMORPHISM-PRESERVATION-WITNESS-001 — Preservation diagrams are dedicated

Operation and relation preservation use dedicated generated propositions.
Relation preservation additionally states whether it is forward-preserving,
reflecting, or equivalent. These witnesses cannot be substituted by arbitrary
law evidence from the interpreted theory.

### SEM-ISOMORPHISM-TYPING-001 — Isomorphism categories are not conflated

Value-space associators use morphism schemas, model isomorphisms use model
homomorphisms, and theory isomorphisms use theory morphisms. Equality witnesses
carry a tagged isomorphism category and validators reject cross-category IDs.

## 7. Evidence and erasure

### SEM-EVIDENCE-QUALITY-001 — Evidence quality is structured

Evidence quality is not one vague or linearly ordered label. Every evidence
record names its verification method, checker identity, environment
fingerprint, assumption dependencies, and checked artifact where applicable.
An explicit build policy decides which combinations it accepts and checks
every required law independently.

### SEM-EVIDENCE-VERIFICATION-METHOD-001 — Verification method is exact

Evidence records distinguish assumption, testing, trusted builtin status,
Loom certificate checking, Lean kernel checking, and an external independent
checker. Importing a theorem declaration does not upgrade it to a stronger
verification method than the checker that actually accepted it.

### SEM-EVIDENCE-TRUST-BASE-001 — The trust payload is method-specific

Assumed, tested, trusted-builtin, Lean-kernel, Loom-certificate, and external
independent evidence carry different required payloads. A checker is required
only for methods that actually run one. Host paths, timestamps, and process
identities remain execution provenance.

### SEM-EVIDENCE-ASSUMPTIONS-001 — Assumption dependencies are explicit

Every transitive imported axiom or admitted assumption on which evidence
depends is recorded canonically. A build policy may reject such dependencies,
but it may not hide or silently discharge them.

### SEM-PROOF-IRRELEVANCE-001 — Proof identity does not redefine propositions

Multiple proof terms may establish the same proposition and retain separate
provenance. They do not create different proposition identities, model
interpretations, or runtime values solely because their proof terms differ.

### SEM-EVIDENCE-ERASURE-001 — Static evidence has no runtime representation

Statically resolved evidence may authorize operation selection,
specialization, and rewrites. Before callable materialization and physical
representation planning, all static evidence graph values must be erased or
replaced by their selected concrete operation.

Static evidence contributes no runtime parameter, capture, stack slot,
representation component, ownership atom, dictionary field, or ABI value.
Stable optimizer metadata may retain evidence identity when it is not program
observable.

### SEM-PROOF-ERASURE-001 — Proof values never enter ordinary execution

Schema v1.2 classifies proof evidence as always erased. No theorem, law,
`EvidenceId`, or proof term receives a representation, ownership atom, ABI
position, or LIR value. A future reflective proof feature requires a separately
versioned schema and cannot arise from ordinary evidence resolution.

### SEM-DYNAMIC-EVIDENCE-001 — Dynamic evidence is explicitly materialized

When a program explicitly requests unresolved runtime evidence, the compiler
may derive a runtime dictionary from an eligible theory/model interface. The
dictionary is an ordinary concrete runtime value with an explicit schema,
storage plan, ownership profile, and drop behavior.

The dictionary contains executable operations and distinguished values, not
raw laws or proof objects unless a separately specified reflective feature
requires them. Static erasure and dynamic materialization are distinct
transactions.

### SEM-MODEL-RUNTIME-DISPATCH-001 — Runtime dictionaries dispatch models

When dynamic model selection is explicitly requested, the runtime value is a
derived dictionary of concrete operations and distinguished values. It is not
a reified proof or raw `ModelId`. The dictionary follows ordinary ABI,
representation, ownership, and drop rules after its semantic schema is fixed.

## 8. Parameterization and monomorphization

### SEM-CAT-PARAMETERIZATION-001 — CatGraph may express parameterized meaning

`CatGraph` may retain sort parameters, value-space constructor applications,
morphism schemas, and evidence requirements. It need not invent physical
layouts for them.

### SEM-MONOMORPHIZATION-001 — MonoCatModule contains concrete semantic values

The `CatGraph -> MonoCatModule` specialization boundary must resolve every
runtime value to a concrete value-space identity and every callable to an exact
semantic signature. Static model and evidence choices required by a
specialization must be deterministic and recorded.

A missing signature, unresolved sort argument, unresolved universe parameter
needed for execution, or unclassifiable concrete carrier fails before
representation planning. There is no implicit dynamic-layout fallback.

### SEM-VECTOR-CONCRETION-001 — Vector element semantics precede layout

`Vector<A>` may exist in parameterized semantic form. A concrete vector
entering current physical planning must have a concrete element value space
whose representation classifier supplies fixed size, alignment, stride,
component paths, ownership behavior, and drop behavior required by the
selected vector implementation.

The element's semantic identity is not reconstructed from its stride or
component layout.

### SEM-DECLARATION-GROUP-001 — Mutual declarations have group identity

Mutually recursive and mutually inductive declarations are normalized and
hashed as one ordered declaration group. References between members use member
ordinals; external references use stable declaration keys. This prevents
circular stable-key construction.

### SEM-RECURSIVE-IDENTITY-001 — Recursion preserves member provenance

A recursive member's persistent identity is the declaration-group key plus
its stable member ordinal. Flattening, unfolding, or allocating snapshot-local
arena IDs must not erase its group membership or source declaration identity.

### SEM-OWNED-DECLARATION-BUNDLE-001 — Owned declarations hash as bundles

A theory's sorts, operations, relations, and laws use owner-relative member
identities derived from the theory key, member kind, and ordinal. Canonical
theory content encodes those child records by relative ordinal rather than
recursively embedding child declaration keys.

### SEM-STABLE-HASH-CYCLE-001 — Canonical hashing terminates on cycles

The declaration dependency graph is condensed into strongly connected
components before hashing. References within a component use stable member
ordinals; outbound references use completed bundle keys. A model core is
identified before its separate certification binds evidence, preventing the
model/evidence cycle from defining identity recursively.

### SEM-SCHEMA-FIRST-ORDER-BOUNDARY-001 — Schema v1.2 is first-order

Schema v1.2 authoritatively models first-order many-sorted algebra with
explicit parameters and universe metadata. It does not claim dependent sorts,
higher inductive types, quotient normalization, arbitrary higher-order
unification, or a complete dependent term language.

### SEM-INDEXED-SORT-DEFERRED-001 — Indexed and dependent sorts are deferred

Declarations requiring a carrier sort indexed by runtime terms may remain in
the lossless normalized import layer and receive `SemanticOnly` or
`Unsupported` support. They must not be approximated as ordinary unindexed
theory sorts.

## 9. Runtime reifiability

### SEM-RUNTIME-REIFIABILITY-001 — Reifiability is explicit and monotone by phase

Every MasterGraph entity has an explicit `SemanticReifiability`. A `Never`
entity cannot become a runtime value. An `AfterConcreteInstantiation` entity
may become `ConcreteRuntimeValue` only through a validated specialization.

Reification produces a compilation-session mapping to a concrete semantic
carrier and then to a representation plan. It does not mutate the MasterGraph
entity into a target-specific record.

### SEM-IMPORT-EXECUTION-SEPARATION-001 — Semantic import does not grant execution

`ImportSupport::SemanticOnly` allows graph storage, queries, dependencies, and
evidence provenance but prohibits executable lowering. `Executable` still
requires successful concrete specialization and representation
classification. `Unsupported` records a stable diagnostic reason and creates
no approximate executable entity.

Import support is a compiler-capability overlay keyed by declaration and
capability version. It is not canonical mathematical content.

### SEM-RESOLUTION-POLICY-OVERLAY-001 — Canonical model choice is contextual policy

Whether a model participates in implicit lookup is recorded in a resolution
policy overlay keyed by model declaration and scope/build policy. It is not
part of the model's stable mathematical content.

## 10. Effects, failure, and partiality

### SEM-EFFECT-001 — Observable effects are part of morphism compatibility

Effect identity includes every behavior the active language contract makes
observable, including allocation, mutation, I/O, traps, status production,
and ownership timing where applicable. A rewrite or model substitution must
preserve the required effect signature, not merely input/output value spaces.

### SEM-PARTIALITY-001 — Failure is explicit

An operation that may fail has explicit partiality or status semantics. A
compiler pass must not turn a status-producing operation into a total morphism
or reorder failure relative to other observable behavior without accepted
operational evidence.

Unsupported semantic construction, compilation-resource exhaustion, runtime
operation failure, and fatal representation invariant violation are distinct
failure categories. Diagnostics must preserve that distinction.

### SEM-OPTIMIZATION-AUTHORITY-001 — Extensional laws do not authorize operational change

Algebraic evidence authorizes only the semantic rewrite covered by its exact
model and law. Allocation-changing fusion, reassociation with observable
rounding or traps, ownership-timing changes, and failure-order changes require
additional implementation-specific operational evidence.

## 11. Representation and ownership boundary

### SEM-REPRESENTATION-BOUNDARY-001 — Physical planning follows semantic concretion

Representation classification consumes concrete, semantically validated
values. It determines target-specific components, size, alignment, passing
mode, storage, callable ABI, and layout fingerprints. None of those properties
defines MasterGraph identity.

Classification must fail closed when the selected compiler path does not
support the concrete carrier. It must not silently box, flatten, narrow,
widen, or reinterpret a value.

### SEM-OWNERSHIP-BOUNDARY-001 — Ownership plans are derived physical obligations

Ownership atoms, cleanup sets, borrow roots, retain/release operations,
publication capabilities, and drop glue belong to representation and lowering
state after semantic concretion. They must not be persisted as mathematical
facts in MasterGraph.

Compiler validations may prove that a selected representation implements a
semantic capability. The proof and plan remain attached to the compilation
artifact, not to every model of the semantic value space.

## 12. Compiler phase contracts

### SEM-PHASE-SURFACE-001 — SurfaceGraph contains source-oriented structure

`SurfaceGraph` records parsed source constructs, names, patterns, and source
provenance. It may be incomplete or ambiguous only where the binding phase has
an explicit diagnostic contract.

### SEM-PHASE-BOUND-001 — BoundGraph resolves lexical identity

Every bound name denotes one stable binder under lexical scope, imports, and
shadowing rules. Later phases do not rediscover identity by string lookup.

### SEM-PHASE-CAT-001 — CatGraph is point-free and target-independent

Categorical elaboration removes source variable references and expresses data
flow through typed morphisms and categorical constructions. `CatGraph` may
remain parameterized but contains no target layout or ownership atom.

### SEM-PHASE-MONO-001 — MonoCatModule establishes concrete semantic signatures

Every executable node and definition in a valid `MonoCatModule` has a concrete
semantic signature and resolved specialization identity. Static evidence may
remain temporarily as compiler metadata only until the explicit erasure
validator runs.

### SEM-PHASE-LIR-001 — LIR contains represented SSA operations

Only evidence-erased, representation-classified, ownership-planned values may
enter LIR. LIR carries explicit control flow, statuses, logical memory
operations, and ownership actions. Backend legalization and preflight validate
target-specific storage and ABI constraints before emission.

### SEM-PHASE-TRANSACTION-001 — Phase failure preserves the prior valid artifact

Every phase boundary is transactional. A failed elaboration,
specialization, evidence resolution, representation classification, ownership
plan, legalization, or backend compilation must not publish a partially
modified predecessor or successor artifact.

## 13. Lean import semantics

### SEM-LEAN-PROP-001 — Lean Prop imports to propositions and static evidence

Lean `Sort 0`/`Prop` declarations map to proposition and static-evidence
entities when their normalized form is supported. They do not receive runtime
layouts and are not translated to Boolean-returning Loom functions by default.

### SEM-LEAN-UNIVERSE-001 — Lean universes remain erased semantic metadata

Lean `Type u` maps to a universe-parameterized value-space sort. Universe
binders and expressions participate in imported declaration identity and
dependency checking. They never become runtime parameters.

The importer must not reject generic `Semigroup`, `Monoid`, or `Group` merely
because they quantify over `Type u`. Executable compilation nevertheless
requires a supported concrete instantiation.

### SEM-LEAN-BINDER-001 — Lean binder modes survive normalization

Explicit, implicit, strict-implicit, and instance binders retain their modes,
ordinals, types, and parameter roles. Output and semi-output class parameters
are not collapsed into ordinary explicit arguments.

### SEM-LEAN-NAME-STRUCTURE-001 — Lean names preserve segment kinds

Lean declaration and module names are ordered sequences of string or numeric
segments. Display strings are derived diagnostics and cannot serve as
canonical identity because numeric and textual components are distinct.

### SEM-LEAN-DECLARATION-KIND-001 — Declaration kind is preserved

Axiom, theorem, definition, abbreviation, opaque declaration, inductive,
constructor, recursor, projection, instance, and quotient primitive remain
distinct normalized declaration kinds. Semantic extraction may map them into
different MasterGraph categories but may not erase the source distinction.

### SEM-LEAN-TRANSPARENCY-001 — Transparency is contract-bound

Reducibility, opacity, and the active Lean transparency/reduction contract are
preserved wherever they affect definitional equality or declaration
dependencies. No importer-global Boolean defines arbitrary equality.

### SEM-LEAN-EXECUTION-STATUS-001 — Execution status is independent

Safe, noncomputable, partial, unsafe, and meta declarations retain separate
execution dispositions. Semantic importability does not grant executable
eligibility, and a runtime compiler path fails closed on an unsupported
disposition.

### SEM-LEAN-INSTANCE-METADATA-001 — Instance search metadata is preserved

Normalized Lean instances retain priority, scope, default-instance status, and
input/output/semi-output parameter roles. These fields describe Lean
elaboration-time search and participate in normalized import fidelity.

### SEM-LEAN-INSTANCE-NOT-LOOM-COHERENCE-001 — Lean search does not choose Loom models

Importing a Lean instance does not automatically mark a Loom model canonical.
A separate versioned extraction policy chooses named, explicit-only,
canonical, or semantic-only disposition under Loom's ambiguity rules.

### SEM-LEAN-PARENT-INSTANCE-001 — Parent recovery remains explicit

Lean parent-class instance paths and inherited field origins are preserved.
Extraction validates their theory-morphism direction and diamond coherence
rather than treating a flattened structure record as authoritative.

### SEM-LEAN-NORMALIZATION-001 — Lean import uses lossless normalized records

The importer pipeline is:

```text
Lean environment/export
    -> parsed declarations
    -> normalized Lean declaration records
    -> validated MasterGraph transaction
```

Generating Loom source and reparsing it is not the normative import path.
Stable qualified names, structured source artifacts, universe parameters,
binder modes, declaration kinds, declared types and bodies, attributes,
recursive groups, theorem statements, execution status, quotient primitives,
and direct dependency edges must survive normalization.

### SEM-LEAN-NORMAL-FORM-001 — Normalization is versioned and lossless in scope

The normalized declaration fingerprint binds the exact supported core
expression tree, binary universe association, declaration group, and ordered
binders under a named normalization contract. Normalization may resolve
notation and environment references but may not approximate an unsupported
construct into a simpler executable one.

### SEM-LEAN-CLASS-EXTRACTION-001 — Class extraction is field-total

Every semantically relevant normalized class field receives exactly one
disposition: represented, statically erased, semantic-only, or unsupported.
Successful extraction cannot silently omit a carrier, operation, relation,
law, inherited origin, dependency, or execution qualifier.

### SEM-DECIDABILITY-BRIDGE-001 — Decisions bridge propositions to execution

A decision procedure is an executable morphism over concrete arguments plus
static evidence connecting its Boolean result to a proposition family. Static
resolution selects the decider, erases correctness proofs, and may inline or
directly call the concrete operation. Only explicitly dynamic selection may
place the decider callable in a runtime model dictionary.

### SEM-LEAN-DECIDABLE-001 — Lean Decidable imports as a decision bridge

Lean `Decidable p` is normalized as the explicit computational mechanism for
deciding `p`, not as the proposition itself. Any imported executable control
flow depending on `p` must route through a supported materialized or
specialized decider with accepted correctness evidence.

### SEM-PROP-NOT-BOOL-001 — Prop is never silently cast to Bool

`Prop` is erased semantic content; `Bool` is a concrete value space. The
importer, semantic graph, and lowerer may not branch on a proof term or silently
reinterpret a proposition as a Boolean.

### SEM-QUOTIENT-DEFERRED-001 — Quotient normalization is deferred

Schema v1.2 has no authoritative quotient value-space expression. A
declaration whose extracted meaning requires `Quot`, quotient construction, or
respectful quotient elimination receives `SemanticOnly` with reason
`QuotientNormalizationDeferred`; executable lowering is prohibited.

### SEM-LEAN-QUOTIENT-PRESERVATION-001 — Lean quotient primitives remain lossless

`Quot`, `Quot.mk`, `Quot.lift`, `Quot.ind`, and their proof dependencies remain
in the normalized Lean declaration IR and provenance graph. Deferral must not
discard them or identify a quotient with its representative space.

### SEM-LEAN-INDUCTIVE-DEFERRED-001 — General inductive normalization is deferred

The normalized IR preserves inductives, constructors, recursors, and mutual
groups. Schema v1.2 does not normalize general recursive or inductive value
spaces for MasterGraph execution; extraction records a semantic-only or
unsupported reason without discarding dependencies.

### SEM-LEAN-SUPPORT-001 — Unsupported constructs have explicit eligibility

Each imported declaration receives `Executable`, `SemanticOnly`, or
`Unsupported { reason }` independently of its successful parsing. Unsupported
dependent or higher-order constructs must not be approximated as simpler Loom
declarations.

The first pilot uses controlled universe-polymorphic `Semigroup` and `Monoid`
fixtures, followed by a real Mathlib `Semigroup` reality check. `Group`,
`Functor`, and quotient-heavy structures are deferred until that narrower
transaction and round-trip path succeeds.

## 14. Fail-closed diagnostics and provenance

### SEM-FAIL-CLOSED-001 — Missing semantic proof is not a default

Unknown identities, dangling references, ambiguous models, incomplete model
mappings, unresolved executable parameters, incompatible signatures, and
unsupported representations are errors at the boundary that requires the
missing invariant. No phase may guess an identity or physical fallback.

### SEM-PROVENANCE-001 — Imported semantic identity has reproducible provenance

Imported entities record ecosystem, qualified declaration name, structured
source artifact identity, normalized declaration fingerprint, normalization
contract, declaration-group membership, and direct dependencies. The source
artifact binds package name/version, module, source content, Lean version, and
checked environment. Absolute local paths, timestamps, and importer process
details are attempt provenance and do not affect semantic identity.

### SEM-MASTERGRAPH-TRANSACTION-001 — Graph updates are atomic

A MasterGraph update validates stable keys, references, proposition scopes,
model totality, evidence compatibility, provenance, and typed edges before
publication. Failure leaves the graph root and all indexes unchanged.

Incremental reuse is legal only when the entity's stable declaration key,
content fingerprint, and complete normalized dependency identity match. A
stale or tampered record fails closed.

### SEM-MASTERGRAPH-SNAPSHOT-001 — Immutable snapshots are authoritative

The semantic authority is an immutable typed arena-backed snapshot. Local IDs
are snapshot-local references only. Cross-snapshot identity uses stable
declaration keys and semantic-content fingerprints. Readers may retain an old
snapshot while a validated transaction atomically publishes a new root.

### SEM-MASTERGRAPH-QUERY-LAYER-001 — Query engines are derived services

An optional incremental query engine may parse, normalize, analyze, and
prepare transaction deltas. Its tracked, input, or interned IDs are
process-local and may not enter persisted MasterGraph identity. Every prepared
delta passes the ordinary non-query transaction validator before publication.

## 15. Normative requirement index

| Requirement | Subject |
| --- | --- |
| `SEM-VALUE-SPACE-001` | value-space meaning |
| `SEM-IDENTITY-001` | stable semantic identity |
| `SEM-DECLARATION-IDENTITY-001` | source-qualified declaration identity |
| `SEM-CONTENT-EQUIVALENCE-001` | content equivalence without merging |
| `SEM-IDENTITY-CAPABILITY-SEPARATION-001` | capability overlays |
| `SEM-UNIVERSE-001` | static universe metadata |
| `SEM-UNIVERSE-IMAX-001` | Lean `imax` preservation |
| `SEM-UNIVERSE-NONCUMULATIVE-001` | non-cumulative universes |
| `SEM-UNIVERSE-CLOSED-IMPORT-001` | closed imported universe expressions |
| `SEM-VALUE-EXPR-001` | structural value-space expressions |
| `SEM-STRUCTURAL-ASSOCIATION-001` | binary structural association |
| `SEM-CANONICAL-COLLECTION-001` | sequence collection semantics |
| `SEM-EQUALITY-STRATA-001` | semantic equality kinds |
| `SEM-DEFINITIONAL-EQUALITY-001` | contract-bound definitional equality |
| `SEM-ISOMORPHISM-NOT-IDENTITY-001` | isomorphism versus identity |
| `SEM-CONSTRUCTOR-001` | constructor application |
| `SEM-CONSTRUCTOR-NOT-FUNCTOR-001` | no implicit functor action |
| `SEM-MORPHISM-001` | exact morphism signatures |
| `SEM-MORPHISM-UNIVERSE-001` | morphism universe binders |
| `SEM-MORPHISM-INSTANTIATION-001` | total morphism-schema substitution |
| `SEM-MORPHISM-TOTALITY-001` | explicit totality contract |
| `SEM-MORPHISM-EFFECTS-001` | morphism effect compatibility |
| `SEM-MORPHISM-COMPUTABILITY-001` | executable disposition |
| `SEM-EVALUATION-ORDER-001` | strict evaluation |
| `SEM-PRODUCT-001` | product semantics |
| `SEM-COPRODUCT-001` | coproduct semantics |
| `SEM-EXPONENTIAL-001` | callable/exponential semantics |
| `SEM-RECURSION-001` | recursion and totality |
| `SEM-THEORY-001` | algebraic theories |
| `SEM-VALUE-SPACE-PARAMETER-001` | generic value-space parameters |
| `SEM-THEORY-PARAMETER-001` | theory parameters |
| `SEM-THEORY-SORT-001` | theory carrier sorts |
| `SEM-OPERATION-001` | operation symbols |
| `SEM-OPERATION-ARITY-001` | authoritative operation arity |
| `SEM-OPERATION-CATEGORICAL-REALIZATION-001` | derived tuple realization |
| `SEM-RELATION-001` | relations versus predicates |
| `SEM-THEORY-MORPHISM-001` | complete theory mappings |
| `SEM-THEORY-EXTENSION-001` | explicit theory inheritance |
| `SEM-THEORY-FLATTENING-001` | derived inherited views |
| `SEM-THEORY-MORPHISM-VARIANCE-001` | extension/reduct direction |
| `SEM-THEORY-EXTENSION-COHERENCE-001` | coherent inheritance diamonds |
| `SEM-LAW-001` | quantified laws |
| `SEM-PROPOSITION-CLOSED-001` | closed propositions |
| `SEM-LAW-QUANTIFICATION-001` | single quantifier authority |
| `SEM-PROPOSITION-DEPENDENCY-001` | proposition dependencies |
| `SEM-PROPOSITION-FIRST-ORDER-COMPLETE-001` | first-order logical connectives |
| `SEM-NEGATION-NORMALIZATION-001` | canonical negation form |
| `SEM-PROPOSITION-FAMILY-001` | parameterized propositions |
| `SEM-EVIDENCE-SCHEMA-001` | parameterized proof declarations |
| `SEM-ALPHA-EQUIVALENCE-001` | binder-name irrelevance |
| `SEM-BOUND-VARIABLE-CANONICALIZATION-001` | de Bruijn canonicalization |
| `SEM-MODEL-TOTALITY-001` | total model interpretations |
| `SEM-MODEL-EVIDENCE-001` | evidence/model compatibility |
| `SEM-MODEL-RESOLUTION-001` | deterministic model resolution |
| `SEM-MODEL-HOMOMORPHISM-001` | structure-preserving model maps |
| `SEM-SEMANTIC-ISOMORPHISM-001` | witnessed inverse model maps |
| `SEM-HOMOMORPHISM-PRESERVATION-WITNESS-001` | generated preservation diagrams |
| `SEM-ISOMORPHISM-TYPING-001` | typed isomorphism categories |
| `SEM-EVIDENCE-QUALITY-001` | evidence trust status |
| `SEM-EVIDENCE-VERIFICATION-METHOD-001` | exact verification method |
| `SEM-EVIDENCE-TRUST-BASE-001` | reproducible checker trust base |
| `SEM-EVIDENCE-ASSUMPTIONS-001` | explicit axiom dependencies |
| `SEM-PROOF-IRRELEVANCE-001` | proof/proposition identity separation |
| `SEM-EVIDENCE-ERASURE-001` | static erasure |
| `SEM-PROOF-ERASURE-001` | no ordinary proof runtime values |
| `SEM-DYNAMIC-EVIDENCE-001` | runtime dictionaries |
| `SEM-MODEL-RUNTIME-DISPATCH-001` | dictionary-backed model dispatch |
| `SEM-CAT-PARAMETERIZATION-001` | parameterized CatGraph |
| `SEM-MONOMORPHIZATION-001` | concrete MonoCatModule |
| `SEM-VECTOR-CONCRETION-001` | concrete vector elements |
| `SEM-DECLARATION-GROUP-001` | mutual declaration groups |
| `SEM-RECURSIVE-IDENTITY-001` | recursive member identity |
| `SEM-OWNED-DECLARATION-BUNDLE-001` | owner-relative member keys |
| `SEM-STABLE-HASH-CYCLE-001` | terminating cyclic identity hashing |
| `SEM-SCHEMA-FIRST-ORDER-BOUNDARY-001` | first-order schema scope |
| `SEM-INDEXED-SORT-DEFERRED-001` | indexed-sort deferral |
| `SEM-RUNTIME-REIFIABILITY-001` | explicit reifiability |
| `SEM-IMPORT-EXECUTION-SEPARATION-001` | import versus execution |
| `SEM-RESOLUTION-POLICY-OVERLAY-001` | contextual implicit-model policy |
| `SEM-EFFECT-001` | observable effect identity |
| `SEM-PARTIALITY-001` | explicit failure semantics |
| `SEM-OPTIMIZATION-AUTHORITY-001` | operational rewrite authority |
| `SEM-REPRESENTATION-BOUNDARY-001` | semantic/physical boundary |
| `SEM-OWNERSHIP-BOUNDARY-001` | ownership layer boundary |
| `SEM-PHASE-SURFACE-001` | SurfaceGraph contract |
| `SEM-PHASE-BOUND-001` | BoundGraph contract |
| `SEM-PHASE-CAT-001` | CatGraph contract |
| `SEM-PHASE-MONO-001` | MonoCatModule contract |
| `SEM-PHASE-LIR-001` | LIR contract |
| `SEM-PHASE-TRANSACTION-001` | transactional phase failure |
| `SEM-LEAN-PROP-001` | Lean propositions |
| `SEM-LEAN-UNIVERSE-001` | Lean universe metadata |
| `SEM-LEAN-BINDER-001` | Lean binder modes and roles |
| `SEM-LEAN-NAME-STRUCTURE-001` | structured Lean names |
| `SEM-LEAN-DECLARATION-KIND-001` | normalized declaration categories |
| `SEM-LEAN-TRANSPARENCY-001` | reduction-policy fidelity |
| `SEM-LEAN-EXECUTION-STATUS-001` | execution eligibility status |
| `SEM-LEAN-INSTANCE-METADATA-001` | Lean search metadata |
| `SEM-LEAN-INSTANCE-NOT-LOOM-COHERENCE-001` | search/coherence separation |
| `SEM-LEAN-PARENT-INSTANCE-001` | explicit parent-class recovery |
| `SEM-LEAN-NORMALIZATION-001` | normalized import pipeline |
| `SEM-LEAN-NORMAL-FORM-001` | versioned lossless normal form |
| `SEM-LEAN-CLASS-EXTRACTION-001` | field-total class extraction |
| `SEM-DECIDABILITY-BRIDGE-001` | executable proposition decisions |
| `SEM-LEAN-DECIDABLE-001` | Lean Decidable mapping |
| `SEM-PROP-NOT-BOOL-001` | proposition/Boolean separation |
| `SEM-QUOTIENT-DEFERRED-001` | deferred quotient normalization |
| `SEM-LEAN-QUOTIENT-PRESERVATION-001` | lossless quotient import |
| `SEM-LEAN-INDUCTIVE-DEFERRED-001` | deferred inductive normalization |
| `SEM-LEAN-SUPPORT-001` | import eligibility |
| `SEM-FAIL-CLOSED-001` | fail-closed semantics |
| `SEM-PROVENANCE-001` | stable import provenance |
| `SEM-MASTERGRAPH-TRANSACTION-001` | atomic graph updates |
| `SEM-MASTERGRAPH-SNAPSHOT-001` | immutable semantic authority |
| `SEM-MASTERGRAPH-QUERY-LAYER-001` | non-authoritative incremental queries |
