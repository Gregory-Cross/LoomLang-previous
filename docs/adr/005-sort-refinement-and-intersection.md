# ADR 005: Sort refinement and intersection

Registry identity: ADL-RESEARCH-006. Status: ResearchOnly; decision state: Open. The owner's direction of 2026-10-03 is a recorded preference, not a selected language rule: no redesign; a later, declared and named refinement of a theory sort with explicit conversions; no intersection former for value spaces. No semantic amendment, compiler change, schedule or phase advancement is authorized here, and nothing is proposed before the Foundation preview.

## Question and governing constraints

Should a program be able to name the part of a sort on which several conditions hold, such as orders that are pending and have a positive total, so that a signature can require it? If so, at which level: theory sorts or executable value spaces? The owner's "intersection structs or sorts" names these two levels; Loom has no universal type to intersect. Scope: T07 adoption of any such rule and T04/T05 implementation relying on it. Existing sort, value-space and identity contracts remain governing.

Exact source pins and clauses are in [the registry](../architecture-decisions.toml): `target` TARGET-SEM-002, TARGET-ENTITY-001, TARGET-ENTITY-005, TARGET-ENTITY-008. Value spaces, sorts, theories and models are distinct categories with their own identities (TARGET-SEM-002). The value-space expression language has seven forms and no intersection (TARGET-ENTITY-001). Theory sorts are owner-bound declarations, distinct from executable value spaces and generic parameters (TARGET-ENTITY-005). Equal content fingerprints do not merge declarations (TARGET-ENTITY-008).

The [Sorts and partial theories draft](../compiler/LOOM_SORTS_AND_PARTIAL_THEORIES_v0.1.1-review.1.md) (SHA-256 `6a458e42fea9dcd0662e5448b0b0d9704c2dc4969439176237022fa3ce90250d`) is the governing route for sorts, but it is not a retained suite input, so the registry cannot pin it. Its clauses are cited here for the reader. Its checked logic combines atoms only by `And` (SORT-LOGIC-001), a relation denotes a subset of its carrier product (SORT-LOGIC-002), and every operation has an exact domain carrying both generated obligations (SORT-DOM-001).

## Alternatives and a decision-sensitive case

| Unselected option | What must be specified | Consequence |
|---|---|---|
| Declared refinement sort (owner preference) | A sort R; a total inclusion ι: R → S; a partial restriction ρ: S ⇀ R whose exact domain is the conjunction φ; laws ρ(ι(r)) = r, φ(ι(r)), and φ(s) ⇒ ι(ρ(s)) = s; a surface form and its elaboration; how a signature reaches R through a model | Expressible as ordinary `LoomPartialHornV1` declarations; intersecting two refinements conjoins their conditions; nothing is inferred from shape |
| Theory-level combination only | The later multiple-parent inclusion profile and its coherence contract (SORT-MAP-003) | Combines theories, not subsets of one carrier; names no refined sort by itself |
| Value-space intersection former | An eighth value-space form, a subset relation with implicit conversion, and the result's identity, usage capabilities, layout and match exhaustiveness, including recursive operands | Amends retained value-space and identity contracts; every audit consumer needs a new answer |
| No new feature | Nothing | Each operation states the conditions as its own exact domain |

Decision-sensitive case, in abstract notation: S is an order sort with conditions `pending` and `positive`. With a declared refinement R whose φ is `pending ∧ positive`, an operation `ship: R → Shipment` needs no repeated domain. The explicit restriction ρ obtains an R from an S only after φ is established, and under a certified model every R satisfies φ after ι, however a caller obtained it. The laws do not make ρ the only producer of R: a caller may also receive an R as an argument or from another admitted operation. If the two conditions cannot both hold, no call of ρ is ever discharged statically. Each such call is rejected, retained as an explicit caller precondition, or made through a separately declared runtime-checked interface that returns its declared failure (SORT-PIPE-002, SORT-PIPE-004). That is the practical effect of an empty intersection, not a proof of emptiness: the logic has no negation, "absence of a Horn derivation is not falsity" (SORT-LOGIC-001), and empty carriers are permitted (SORT-LOGIC-003). A value-space former would first need an identity and a subset relation for the intersected value space.

Qualifications on the preferred option:

- **Executable reach.** A theory sort is not a value space (TARGET-ENTITY-005; SORT-ONTO-003). A source signature reaches R through a model's sort projection, which binds the exact sort and elaborates to its interpreted value space (SORT-PIPE-002), with model certification and realization authority (SORT-MODEL-001, SORT-MODEL-003, SORT-MODEL-004). The guarantee that φ holds therefore comes from certified laws under that model, not from the runtime representation.
- **Name collision.** "Refinement" already names TARGET-REFINE-001's checked occurrence-local precision refinement, and SORT-DOM-001 calls a stronger-guard interface "a different interface/refinement". An adopted feature needs a distinct name.
- **Theory combination differs.** SORT-MAP-003's later diamond profile combines theories under a coherence contract; it is not the intersection of two subsets of one carrier.
- **Well-sorted is not defined.** A well-formed R establishes nothing about any particular value (SORT-SIG-003).

## Effect, confirmation and reconsideration

No option is selected. Before adoption, give the exact declaration form and its elaboration into existing sort, operation, domain and law declarations; the identities of R, ι and ρ; how a source signature reaches R through a model; interaction with exact domains, empty carriers and theory maps; compatibility and migration scope; and the owning semantic decision. Before implementation, establish the owning wave and task authority. Nothing here is a W1-FND or Foundation preview prerequisite.

Reconsider the value-space alternative if an admitted use needs one runtime value to inhabit two value spaces without explicit conversion. Reconsider the preference itself if the elaboration needs logic beyond `LoomPartialHornV1`, or if certified laws cannot reach executable use without a new value-space form.
