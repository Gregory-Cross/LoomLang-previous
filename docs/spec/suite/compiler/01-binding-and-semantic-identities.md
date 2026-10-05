# Binding and semantic identities

The Loom Compiler and Execution Contract. Draft component; exact assembly membership is recorded in the manifests.

The [language foundations](../language/01-values-bindings-and-functions.md) distinguish values, ValueSpaces, morphisms and declarations. The frontend establishes which source occurrences refer to those declarations while preserving enough structure for later semantic checking.

This chapter introduces the target contracts and uses the existing `double_plus_one` fixture as an informative source sketch. Its actual inspected route is recorded in the [baseline](../implementation-baseline.md); an example's presence in the repository does not by itself establish a successful compilation.

<!-- rule:COMP-FOUND-001 -->
<a id="COMP-FOUND-001"></a>
## 1. Preserve the complete source form

Parsing preserves source order, spans, module provenance, necessary literal spelling and delimiter/container distinctions in a complete SurfaceGraph. It must not guess binding, model resolution, representation or ownership. Every multi-element body retains all preceding declarations and expressions, even when the final expression is identified separately.

SurfaceGraph contains source-oriented unresolved constructs and provenance, without target layout or ownership plans. Concrete punctuation follows the versioned structural source grammar.
<!-- /rule:COMP-FOUND-001 -->

**Explanation.**

In the fixture, `fn`, `add` and `mul` begin as structural source forms. Giving one of them declaration or primitive semantics is a later responsibility. Keeping the full body avoids losing a binding or effect merely because it precedes the final expression.

<details><summary>Provenance</summary>

`TARGET-PARSE-001`, `TARGET-PARSE-002`, `TARGET-PARSE-003`, `TARGET-PIPE-001`.

</details>

<!-- rule:COMP-FOUND-002 -->
<a id="COMP-FOUND-002"></a>
## 2. Resolve names once under the declared scope

BoundGraph resolves executable source names to stable bound identities under lexical scope, module imports and shadowing. Later phases must not repeat string lookup to recover declaration identity. Deterministic linking preserves complete dependency plans and provenance, remaps copied IDs exhaustively and atomically, and rejects malformed bindings under its contract independently of enumeration order.

Physical paths identify lookup/provenance locations; they do not substitute for the module's semantic identity. A displayed source name or compilation-local arena number alone is not a cross-session declaration identity.
<!-- /rule:COMP-FOUND-002 -->

**Explanation.**

For `double_plus_one`, binding connects the occurrence of `x` to its parameter and resolves the arithmetic names. A later stage can follow those established identities rather than trying to decide anew which textual `x` was intended. The actual code's optional logical-source identity path is an additional observed boundary documented in the baseline.

<details><summary>Provenance</summary>

`TARGET-PIPE-002`, `TARGET-MOD-001`, `TARGET-MOD-004`, `TARGET-SEM-002`.

</details>

<!-- rule:COMP-FOUND-003 -->
<a id="COMP-FOUND-003"></a>
## 3. Keep structural meaning while making execution concrete

CatGraph is target-independent, structural and pre-monomorphic. It must not contain fabricated concrete signatures, sentinel semantic identities, physical layouts, ownership atoms, ABI/backend entities or raw CFG identities. Later-supported parameterization must be explicit, not reconstructed from display names.

The Cat-to-Mono boundary resolves the enabled concrete semantic substitutions, static selections and authorization. Unresolved executable parameters reject before representation planning. Concrete executable signature authority belongs to semantic-signature derivation, which validates reachable topology under its role-specific contracts.
<!-- /rule:COMP-FOUND-003 -->

**Explanation.**

The source-level declaration `double_plus_one` and a generated closure helper may be different internal declarations.

Source inspection finds code written to create an initializer and a callable helper. This describes what the inspected source is written to do. It does not report a completed compilation, and it does not require every future frontend to use that arrangement.

The target requires the semantic identities, signatures and call conventions to remain correctly related.

The [operation-authority chapter](07-establishing-operation-authority.md) explains how certification, realization and actual-use obligations enter this concrete route.

**Governing requirement.** A constructor that publishes semantic-signature authority should identify the exact requirement governing that authority and the boundary its output crosses.

**Design choice.** A design-decision link explains why that implementation strategy was chosen.

**Check.** A test or validation receipt checks a named claim about a particular source subject.

**Limit.** Following these links does not establish that the constructor actually enforces the requirement. Utility helpers need not repeat the canonical invariant in their comments.

The existing [traceability pilot](../../../adr/001-specification-traceability.md) uses Loom-owned requirement and implementation-marker identities, rather than mutable section numbers. The [decision-link conventions](../../../adr/README.md) retain that approach. This lesson proposes no new source annotation deployment, changes no compiler file, and does not restore historical PSG-before-MG lookup advice. Stable declaration identity, stable rule identity and a source-bound implementation claim are three different relationships.

First, [Preserving an expression through compilation](02-preserving-evaluation.md) follows the recurring arithmetic example through source fidelity, ordered analysis and checked transformation.

<details><summary>Provenance</summary>

`TARGET-PIPE-003`, `TARGET-PIPE-004`, `TARGET-PIPE-006`.

</details>

Next: [Expressions and evaluation](../language/02-expressions-and-evaluation.md)
