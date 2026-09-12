# Loom: a guide to the language and compiler

Reading edition 0.1 · 9 September 2026

Loom is a programming-language project built around an idea: a compiler can make
better decisions when it knows what values mean, which operations are being used,
and which mathematical and operational properties have actually been established.
The target combines a small structural language, explicit algebraic models,
resource-aware semantics, and a compiler that checks each transition toward native
execution.

This guide explains that target in reading order. It describes the language being
built, including later capabilities; it is not a tutorial for an already released
implementation. The [implementation snapshot](#13-where-development-stands)
separates present work from the destination. Precise requirements and the source
documents behind this account are collected at the end.

## Reading route

1. [The ideas behind Loom](#1-the-ideas-behind-loom)
2. [A small language for expressing programs](#2-a-small-language-for-expressing-programs)
3. [Values and data structures](#3-values-and-data-structures)
4. [Functions, closures, and recursion](#4-functions-closures-and-recursion)
5. [Theories, models, and evidence](#5-theories-models-and-evidence)
6. [Generic programs](#6-generic-programs)
7. [Effects, failure, and responsible resource use](#7-effects-failure-and-responsible-resource-use)
8. [The standard library and runtime](#8-the-standard-library-and-runtime)
9. [What MasterGraph contributes](#9-what-mastergraph-contributes)
10. [A program's journey through the compiler](#10-a-programs-journey-through-the-compiler)
11. [What optimization must preserve](#11-what-optimization-must-preserve)
12. [Native execution and interoperability](#12-native-execution-and-interoperability)
13. [Where development stands](#13-where-development-stands)
14. [The path toward the full language](#14-the-path-toward-the-full-language)
15. [Glossary and technical reading map](#15-glossary-and-technical-reading-map)

## 1. The ideas behind Loom

A value's mathematical meaning, its permitted uses, and its representation in
memory answer different questions. Loom gives each an explicit place.

Consider a collection of Boolean values. Its elements come from the value space
`Bool`. A program might combine them with AND to ask whether every condition holds,
or with OR to ask whether any condition holds. Both operations obey useful laws,
but they mean different things. The compiler must know which one was selected
before applying those laws. Later, it can choose a suitable machine representation
for the Booleans without changing that selection.

This separation is the constructive core of Loom's earlier emphasis on
“structure and relation.” The language describes values, operations, and laws
precisely. The compiler also tracks the effects, failures, and resource obligations
that matter when those operations execute.

There is no general promise that arbitrary programs prove themselves correct.
Each checking method has a defined scope. An unsupported proof obligation remains
unestablished, and a proposed optimization needs evidence that applies to that
particular program.

## 2. A small language for expressing programs

Loom retains a structural, prefix-oriented source language. An operation appears
before its arguments, and nested forms express composition directly. The parser
preserves the complete ordered program; binding then determines which declaration
each name refers to.

For a sense of the surface style, consider these illustrative forms:

```text
fn{square, {x}, mul{x, x}}

let{x, add{1, 2},
    mul{x, x}}

if{condition, then_expression, else_expression}
```

These examples show the intended reading style. They are not executable test
results or a final grammar for every new declaration. The target retains forms
such as `fn{}`, `let{}`, `match{}`, `struc{}`, and `impl{}` while leaving precise
punctuation to the versioned surface contract.

The language target includes local bindings, conditionals, constructor patterns,
functions and closures, generic declarations, theories, and model implementations.
A module can provide executable code, semantic knowledge, or both. Library modules
need no entry point; executable modules designate one.

Imports make names available within a declared module structure. Code imports
and mathematical-knowledge imports have distinct roles: importing a function
does not certify its algebraic laws, and importing a theorem does not supply an
executable implementation. Linking preserves declaration identity and resolves
dependencies deterministically.

## 3. Values and data structures

A **value space** describes the values an expression can have. `Bool` has two
alternatives. `Unit` has one value, useful when there is no informative input or
result. The core `Int` is a signed 64-bit integer.

Loom builds larger value spaces using a few familiar constructions:

| Construction | Meaning | Familiar example |
| --- | --- | --- |
| Product | A value contains both components | A pair of a name and a count |
| Coproduct | A value contains one of several alternatives | `Option<A>` is either absent or contains an `A` |
| Exponential | A callable value takes an input and produces an output | A function from `A` to `B` |
| Recursive declaration | A value contains smaller values from the same declared family | A list containing an element and another list |

A named Algebraic Value Space, or **AVS**, gives constructors and fields to such a
family. `Result<A,E>`, for example, distinguishes a successful value from an error
value. Pattern matching selects the active constructor and gives the chosen arm
access to its fields. A match evaluates its subject once, and a closed constructor
family requires exhaustive handling by default.

The compiler keeps the meaning of a constructor separate from its eventual
numeric tag, field offsets, or heap layout. This lets physical implementation
change without pretending that two different declarations are the same object.

Recursive data arrives in stages. Linear-tail structures such as `List<A>` come
first, with stack-safe destruction. Branching trees need an additional destruction
contract. General cyclic runtime values are a further capability: recursion in a
declaration does not automatically permit cycles in the heap.

Numeric behavior is equally explicit. Default integer arithmetic is checked:
overflow and division by zero have defined failure behavior. Wrapping and
saturating arithmetic are separately named operations with different properties.
Later library profiles add normalized bounded `Rational`, UTF-8 `String`, Unicode
scalar `Char`, and continued-fraction `Real`. The Real target includes approximation
and error information; it does not promise that every equality question finishes.

## 4. Functions, closures, and recursion

Loom describes a function as a **morphism**: an operation with an input value space
and an output value space. Multiple arguments have an explicit application
convention. A call with no arguments, a call with one `Unit` argument, and a call
with one pair argument remain distinguishable.

Evaluation is strict and ordered where the program supplies ordered subexpressions.
The selected branch of a conditional executes; the other branch does not become
an eagerly evaluated argument merely because both have the same result space.

Functions are first-class values. The target includes stored and passed functions,
captured closures, nested closures, indirect calls, and recursive closures. A
closure carries the identity of its code together with a mapping of captured
values. The compiler tracks what those captures permit: whether invocation consumes
them, whether the callable may be copied, and how long borrowed results remain valid.

Two functions can share the same input and output spaces while having different
effects or use requirements. A callable that consumes a resource once cannot be
used wherever an indefinitely reusable callable is required.

Recursion includes self calls and mutually recursive declaration groups. It does
not imply termination. Tail calls may become loops when that transformation
preserves failure, cleanup, and ownership behavior. Later library work includes
named recursion schemes such as folds and unfolds, each with its own supported
contract.

## 5. Theories, models, and evidence

A **theory** describes a family of mathematical structures through sorts,
operations, relations, and laws. A **model** chooses a concrete interpretation of
everything the theory requires. **Evidence** establishes specified claims about
that interpretation under an admitted checking method.

A monoid makes a useful running example. It has a carrier, a combining operation,
and a unit. Combination is associative, and the unit leaves either operand
unchanged. Two models on Bool illustrate why the chosen interpretation matters:

| First input | Second input | AND | OR |
| --- | --- | --- | --- |
| False | False | False | False |
| False | True | False | True |
| True | False | False | True |
| True | True | True | True |

AND uses True as its unit; OR uses False. Each forms a monoid. A program requesting
the AND model must still compute AND. Substituting OR preserves membership in the
family of monoids while changing the answer.

Loom therefore needs two separate checks for executable algebra. One establishes
that the chosen interpretation satisfies the theory. The other establishes that
the selected code or primitive implements that exact interpretation, including
its relevant operational behavior. Certification of the table alone does not
establish the behavior of the code.

Model choice is explicit or follows a deterministic local policy. If two eligible
models remain and the policy does not distinguish them, selection is ambiguous.
Names, registration order, and attractive labels cannot resolve that ambiguity.

The Foundation design starts with five small Boolean fixtures and an explicit
finite checking profile. Exhaustive checking is mathematically possible for this
selected fragment; its production checker remains separately gated. These fixtures
are a starting point, not the full local-algebra target. Public Language goes
further: it must support a bounded theory extension, such as adding a unit to a
semigroup, and recover the corresponding parent model. It must also demonstrate a
genuinely partial operation through source, checking, and execution.

Ordinary example-based or property tests remain useful evidence of testing; they
do not acquire the force of a complete mathematical check just by being numerous.

### Partial operations and exact domains

Some mathematical operations apply only to certain inputs. Their **domain
condition** states exactly where they are defined. A complete model of a partial
operation includes that definedness information; “complete model” does not mean
every operation is total.

One selected Boolean example admits an operation only at False. An implementation
that can return a result at True does not make a source call at True valid. The
compiler must establish the call's domain condition, using evidence that applies
to the actual model, operation, arguments, and live context.

“The condition is false,” “the compiler has not established it,” and “checking was
interrupted” explain different outcomes. None grants permission to make the call.

### Relations and decisions

A mathematical relation states which tuples are related. An executable predicate
computes a Boolean. A checked decision procedure connects a predicate's result to
the mathematical claim. Knowing that a relation exists does not supply an
algorithm that decides it.

The same care applies to equality. The same declaration, equal content under a
specified normalization, an evidenced equality, an isomorphism, and a shared
machine layout are different relationships. Loom records the relationship a
consumer actually needs.

## 6. Generic programs

Generic declarations describe families such as `Option<A>` or a map operation
from `Vector<A>` to `Vector<B>`. The initial public target uses rank-1 value-space
parameters: each executable use supplies concrete arguments for the declared
parameters, and the compiler specializes the program accordingly.

An algebraic generic also names its required theory or model. A Boolean reduction
specialized with the AND model has a different meaning from one specialized with
the OR model. Two accepted proofs for the same chosen model can support the same
semantic specialization, while retaining separate records of how it was admitted.

Static evidence can disappear from runtime data after checking. The compiler
retains the relationships needed to know which model, operations, and conditions
authorized the specialized code. Erasing a proof representation does not erase
the condition it established.

Runtime-selected models are a separate planned capability. They use an explicit
dictionary of operations after the semantic interface is fixed. Ordinary closures
and indirect calls do not depend on implementing that dictionary feature.

Parameters over constructors, such as a unary `F<_>`, arrive in a later profile.
The initial library can provide `Option.map` and `Vector.map` before it supports a
generic `Functor1<F>` abstraction.

## 7. Effects, failure, and responsible resource use

An operation's result is only part of its behavior. Loom also describes effects
such as I/O, the ways execution may fail, and resource events that the selected
language policy makes observable.

These distinctions matter during optimization. Reordering two expressions can
change which error appears first. Moving an allocation can change a permitted
failure or resource lifetime. A transformation must preserve the relevant behavior
even if successful runs return the same number.

Values also carry rules for their use. The two central questions are whether a
value may be duplicated and whether it may be discarded:

| Duplication allowed | Discard allowed | Conventional name | Obligation |
| --- | --- | --- | --- |
| Yes | Yes | Unrestricted | May be used freely within the applicable interface |
| No | Yes | Affine | Cannot be consumed more than once |
| Yes | No | Relevant | Requires an authorized use or discharge |
| No | No | Linear | Requires exactly one authorized consumption or discharge |

The compiler checks these obligations along branches, calls, and loops. A borrow
allows observation while its owner remains alive. A transfer changes who holds
an obligation. Promotion to independent ownership needs the applicable semantic
permission. Copying a pointer or increasing a reference count does not itself
establish that permission.

A consuming pattern match transfers the active constructor's obligations to its
fields together. A fold transfers its accumulator to the callback at call entry.
If that callback fails after entry, its failure contract determines discharge;
the caller must not clean the old accumulator a second time. These rules make
resource behavior part of the language's meaning rather than an afterthought of
machine-code generation.

Termination remains a separate question. Safe handling of every finite loop
transition does not prove that an infinite computation eventually consumes a
resource.

## 8. The standard library and runtime

The target favors ordinary Loom source for library algorithms. This keeps their
structure visible to semantic checking and optimization. A small native runtime
provides host interaction and low-level support such as allocation, destruction,
status transport, and foreign-call boundaries.

The first full language profile includes named Pair, Triple, Either, Option,
Result, and Vector families. Vector provides construction, access, map, and a
borrowed left fold. Later stages add List, strings, exact rationals, persistent
Map and Set, and extended numerical abstractions.

Library availability follows its own requirements. String needs valid UTF-8 and
an ownership-aware host interface. A persistent Map needs an explicit equality
or ordering model. A Rational operation must return the exact normalized result
when it is representable, with specified failure otherwise.

An ordinary `Result<A,E>` is a Loom value. The native `LoomStatus` used to report
recoverable runtime failure is an ABI mechanism. A declared library wrapper can
connect the two; the compiler does not silently equate them.

## 9. What MasterGraph contributes

MasterGraph is the semantic knowledge shared across uses of Loom. It records
declarations, value spaces, theories, models, propositions, evidence, and their
dependencies and provenance. For our Boolean example, it can identify the monoid
theory, the AND interpretation, the exact claims checked about it, and the
evidence supporting those claims.

Knowledge is read through an immutable snapshot. New material is prepared and
validated in a transaction, then published together. Existing readers continue
to see their original snapshot. This gives imported or newly derived knowledge
a clear validation boundary.

The compiler uses the same foundations for stable semantic identity in local
programs. Local algebra can be compiled with program-local declarations before
global MasterGraph lookup is enabled. Global resolution, imported evidence, and
Lean integration are later additions to that shared foundation.

MasterGraph records meaning; compiler phases determine a particular program's
admissibility and machine representation. Layouts, register assignments, and
generated-code addresses belong to compilation. The graph's lookup indexes and
caches help find semantic records, while the records and their checks establish
what may be relied upon.

Lean import is intended to preserve exact declarations and dependencies through
a controlled translation boundary. It begins with selected algebraic examples.
Broad automatic import of an entire proof library is outside the initial target.

## 10. A program's journey through the compiler

The compiler progressively answers three questions: what does the program mean,
is its use of operations and resources admissible, and how can it run on the
selected target? Each answer becomes the input to the next stage.

```mermaid
flowchart TD
    A[Source modules] --> B[Parse, link, and bind names]
    B --> C[Elaborate categorical semantics]
    C --> D[Specialize and select static models]
    D --> E[Check and erase static evidence]
    E --> F[Derive signatures and callable relationships]
    F --> G[Audit effects, failures, resources, and usage]
    G --> H[Bind target and check optimization outcome]
    H --> I[Choose representation and plan ownership]
    I --> J[Lower to LIR and validate]
    J --> K[Legalize for execution]
    K --> L[LIR interpreter, JIT, or AOT]
```

First, parsing preserves the program, linking assembles modules, and binding
turns source names into references to exact declarations. Categorical elaboration
expresses operations through a structured vocabulary of composition, products,
alternatives, calls, and recursion. This is a precise internal language for the
program's behavior.

Specialization supplies concrete generic arguments and selects the required
static models. Applicable evidence is checked and its runtime representation
erased. Semantic signature derivation establishes the meaning of each reachable
role. Callable materialization records what may be called, which values are
captured, and which interfaces and use requirements apply.

Effect auditing establishes ordered effects, failures, and observable resource
behavior. Usage auditing then checks whether actual use satisfies the callable
and value obligations. In the target sequence, these checks precede physical
representation choices.

The compiler next binds the selected target and processes a checked optimization
outcome. Representation planning chooses concrete data layouts; ownership planning
turns the accepted resource obligations into moves, lifetime support, and cleanup.

Lowering produces LIR, the low-level intermediate representation. Its control
flow, value definitions, ownership, and remaining use obligations are validated.
Storage legalization and backend checks establish that the result is ready for
the interpreter or native code generator.

For the Boolean reduction, this journey retains the selected AND operation from
source meaning through specialization to the executable operation. Choosing
Booleans' storage layout or applying a rewrite never grants permission to replace
the reduction with OR.

## 11. What optimization must preserve

Loom's optimizer may propose a candidate, but acceptance requires more than a
well-formed candidate or a lower estimated cost. The compiler checks the required
relationship between the source and candidate, including applicable effects,
failures, resources, and usage obligations.

Associativity shows why precise operation identity matters. Reassociating a
wrapping fixed-width addition has different obligations from reassociating checked
addition, whose intermediate overflow can be observable. Similarly, both Boolean
monoids are lawful, but the selected AND program must retain its own behavior.

The target also supports a checked unoptimized path. An `OriginalRetained`
outcome keeps the exact validated input and records why it was retained. It can
then pass through the same representation and execution checks. An optimizer
demonstration, in contrast, needs an actual accepted transformation.

Search operates on private candidates. A rejected or interrupted attempt can
retain the original only when that original remains safely available. The value
of optional search comes from improvements it can establish, without making
search success necessary for ordinary compilation.

## 12. Native execution and interoperability

The LIR interpreter supplies a reference execution path for supported low-level
programs. Native JIT compilation produces code for execution in the running host.
AOT compilation is the later path to standalone native artifacts. They share
validated semantic and runtime contracts, while their artifact formats can differ.

Conformance compares completed executions on declared test cases, including
results, failures, ownership, and cleanup where relevant. An interpreter's
observation limit means the observation stopped; it does not establish that the
Loom program failed or diverged.

Foreign functions have explicit signatures, effects, failure behavior, ownership,
lifetimes, and relevant threading constraints. Strings cross the boundary with
their lengths and encoding rules. External resources use opaque handles with
declared protocols. Recoverable failure publishes no successful result and follows
the specified cleanup contract.

## 13. Where development stands

At the source inspection for this edition, the ordinary compiler pipeline reaches
its effect-audited representation and stops when UsageLinearity is unavailable.
The production path therefore does not yet establish the complete source-to-native
journey described above. Lower-level interpreters, native backends, and their tests
exist, but that is a different level of support.

MasterGraph's MG1–MG4 implementation supplies stable identities, snapshots,
transactions, and controlled theory/model/evidence examples. It is narrower than
the full schema and the newer local-algebra design. This is an inventory of the
inspected source, not a fresh conformance result. The Foundation-1-R1 documents
describe the next semantic increment; their documentary adoption does not establish
its production implementation.

Status observations here are dated **9 September 2026**, against HEAD
`4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16` with existing working-tree changes.
The decisive production observation is `CompilerPipeline::lower_to_lir` in
`src/compiler/pipeline.rs`. This guide introduces no new test or release claim.

## 14. The path toward the full language

The roadmap delivers useful capabilities in stages. Its first public execution
milestone is smaller than the full language target.

| Stage | What a reader can expect from the target |
| --- | --- |
| Foundation Executable Preview | A declared source subset passing the complete checking and execution path, including meaningful failure and resource examples |
| Public Language Profile | Local static algebra, rank-1 generics, finite AVSs and patterns, closures, source usage semantics, Vector map/fold, and a small Loom library |
| Recursive values | List and other linear-tail recursive AVSs, followed by separately supported branching structures |
| Semantic integration | Global MasterGraph resolution and controlled Lean imports |
| Broader library and native delivery | String, Char, Rational, runtime extensions, and AOT under their respective profiles |
| Extended language capabilities | Fixed-constructor abstractions, additional recursion schemes, persistent collections, continued-fraction Real, and selected representation improvements |

Runtime-selected model dictionaries have their own capability gate. An actual
certified optimizer demonstration is also a separate claim. Neither is required
merely to show a properly checked unoptimized Foundation program.

The roadmap's dependency graph determines which pieces must precede others;
numeric wave labels alone do not make every earlier feature a prerequisite.

LoomLab, SRE, and broader mathematical or algorithmic discovery remain positive
research directions with their own contracts. This language/compiler guide ends
at the boundary of those systems. Their historical ambitions do not describe
capabilities that an ordinary Loom release automatically provides.

## 15. Glossary and technical reading map

| Term | Meaning in this guide |
| --- | --- |
| Value space | A semantic collection of possible values |
| Carrier | The value space assigned to a theory sort by a particular model |
| AVS | A named algebraic value space assembled from constructors and fields |
| Morphism | An operation with an exact semantic input and output |
| Theory sort | An abstract, owner-bound carrier role in a theory |
| Theory | Operations, relations, and laws describing a mathematical structure |
| Model | A complete interpretation of a theory |
| Evidence | Material establishing a specified claim under a defined method and policy |
| Certification | Successful checking that admits the specified model or claim |
| Realization | The checked relationship between executable behavior and its interpretation |
| Specialization | Producing concrete program semantics from generic parameters and selected models |
| MasterGraph | Shared semantic records, relationships, evidence, and provenance |
| LIR | The represented low-level program used by validation and execution backends |
| Conformance | Evidence that a declared implementation profile meets its requirements |

The technical target is the detailed reference. This guide is an explanatory
companion and does not amend it. For rigorous review, use the exact routed target
and its coordinated contracts; for current support, use dated implementation
evidence.

| Guide topic | Technical reference |
| --- | --- |
| Purpose and distinctions | Target §§1–3, `TARGET-SEM-*` |
| Modules and source | Target §§4–5, `TARGET-MOD-*`, `TARGET-PARSE-*` |
| Values, data, and numbers | Target §§6, 8, 11, `TARGET-ENTITY-*`, `TARGET-AVS-*`, `TARGET-CORE-*` |
| Functions and generic programs | Target §§7, 9, `TARGET-GEN-*`, `TARGET-FN-*` |
| Algebra and evidence | Target §§6, 12, 27; local-algebra LA-01–LA-13 |
| Resource use | Target §10, `TARGET-EFFECT-*` |
| Library and runtime | Target §§13, 19, `TARGET-STDLIB-*`, `TARGET-RT-*` |
| MasterGraph and import | Target §§15–16; schema S-01–S-05; storage ST-01–ST-05 |
| Compilation and optimization | Target §§14, 17–18, 20, `TARGET-PIPE-*`, `TARGET-REP-*`, `TARGET-LIR-*`, `TARGET-OPT-*` |
| Status and delivery | Target §§21–24; roadmap §§4–7; versioned gate registry |

### Source edition and editorial policy

The reading edition follows [target v0.5.0-review.2](../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md)
with its [Foundation-1-R1 interpretation](../compiler/UMBRELLA_INTERPRETATION_ADDENDUM_v0.5.0-review.2-foundation.1.md),
[local-algebra contract](../compiler/LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md),
and [roadmap v0.4-review.2](../roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md).
The exact package relationship is recorded in the
[authority route](../audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json).

The target's SHA-256 is
`bcff14deaec6fe81cd6391e0d2369a2576c1b65b988787bdcf1e909be4fbc66b`;
the route's SHA-256 is
`9d0b7610d88ca5d8c72c6f5614fa0d01d6257acc2bcc545a3ecd11758b708eab`.
The route grants documentary successor authority and records no implementation
authorization or conformance claim. Historical status wording inside the preserved
documents must be read with that route.

The older [language overview](../specifications/LOOM_SPEC.md) inspired this guide's
progression from motivation to language to compilation. Its old phase counts,
performance assertions, syntax inventory, and research-system completion claims
are not carried forward as current facts.

Future editions should update the narrative and this reading map when the target
changes. Keep detailed acceptance procedures and dated implementation ledgers in
their technical companions so the guide remains a coherent account of the language.
