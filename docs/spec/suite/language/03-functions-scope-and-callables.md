# Functions, lexical scope, and callable interfaces

The Loom Language and Semantic Model.

A function declaration identifies a computation. A callable value supplies what is needed to invoke one, including any captured environment and the requirements governing its use. To follow a callable, ask what is available before construction, before invocation, and in the continuation after each possible outcome.

**Example scope.** `double_plus_one` uses actual repository source notation. Other examples are mathematical pseudocode under explicitly admitted interfaces, not proposed syntax or current implementation claims. Capture modes, preconditions and repeated uses are assumed only where their contracts admit them. Evaluations are specified outcomes, not recorded runs. Retained profiles and narrower initial restrictions still govern.

## 1. Declare a computation and bind its parameter

Start with the noncapturing function:

```text
fn{double_plus_one, {x},
    add{mul{x, 2}, 1}}
```

Under the previously stated I64 interpretation and checked operation selection, argument `3` yields `7`. A separate invocation with argument `4` yields `9`. The declaration stays the same; each invocation supplies its actual argument. Naming the function does not itself execute its body.

The `x` inside `mul` names this parameter declaration. Another declaration may also be spelled `x`. In an admitted nested scope, an inner use can name an inner `x` while a use outside that scope names the outer `x`. Binding follows scope, imports and shadowing, not spelling alone. `EX-CALLABLE-SCOPE` contrasts correct inner binding with incorrectly reconnecting that use to the outer declaration. It assumes the inner declaration is in scope; it does not decide initializer self-reference, hoisting or duplicate-parameter rules.

For multiple parameters, the declared source application convention associates supplied arguments with parameters and a product tree or curried structure. Two parameters are not automatically one pair-valued parameter. Exact product association remains meaningful even where a later representation stores the same number of fields.

Owners: LANG-FOUND-001/002/004; `TARGET-FN-001`, `TARGET-PIPE-002`, `TARGET-SEM-007`.

## 2. Give one body two capture mappings

Now describe a shared body and two resulting callables:

```text
shared body: h(k, x) = add_checked(x, k)

make_adder(k) produces callable x ↦ h(k, x)

c2 = make_adder(2)       c5 = make_adder(5)
c2(3) ⇒ 5               c5(3) ⇒ 8
```

Here `k` is the immutable I64 value supplied to an admitted construction. The later invocation supplies `x`. Construction associates the body with its ordered capture mapping; invocation executes the body under that capture and argument relationship.

The **shared semantic code definition** is `h`. The **resulting callable value** also depends on its capture mapping. Sharing `h` does not make `c2` and `c5` interchangeable: at the same argument their specified results differ. This requires neither a persistent identity for each runtime closure, a closure-equality operation nor distinct allocations. Ordinary runtime captures do not automatically become specialization parameters. A separately admitted static specialization is a different selection.

Under valid construction of `cMax = make_adder(MAX)`, the nested addition has not yet executed. Invoking `cMax(1)` reports checked overflow. Construction can have work, failures or resource observations of its own; it is not universally pure, allocation-free or successful. Its distinction from nested body execution is the point of `EX-CAPTURE-INVOCATION`.

A second admitted invocation of `c2` reuses the capture relationship with a new actual argument. Repeatable invocation is not permission to duplicate the callable value. We next ask which justification can be reused and which facts must remain applicable.

### Follow the outcome into the continuation

**Given.** `cMax = make_adder(MAX)` has been validly constructed, its capture is the immutable I64 value `MAX`, and its exact callable contract permits the proposed invocation with `1`. The selected body operation is `I64AddChecked`. Construction did not run that addition. These premises do not select a universal environment-transfer or retry policy.

**Derived.** The exact sum is outside the I64 range, so `cMax(1)` reports `STATUS_INTEGER_OVERFLOW` and publishes no normal integer result. This is a permitted invocation with a declared failing outcome, not proof that construction or input admission was invalid. A successful `c2(3)` instead supplies the result `5` to its continuation. The two continuations receive different facts.

| Point in this story | What is available, or must be checked |
|---|---|
| Before construction | The capture value and whatever construction permissions the selected contract requires |
| After successful construction | The callable with its actual capture mapping and use requirements; no nested addition has yet run |
| Before invocation | The exact argument and the still-available invocation, lifetime and resource permissions |
| After normal return | The published result and its established successful-result relationships, plus the contract's retained permissions |
| After declared failure | The failure-specific ownership/discharge or recovery state; no normal-result fact for a result that does not exist |
| Before another invocation | The required permissions must still be available or have been re-established under their exact contract |

This is a reading sequence, not one universal callable state machine. The integer capture does not imply a hidden borrowed root, allocation or linear obligation. If a selected environment contract introduces owned resources or captured roots, their failure disposition must be supplied by that contract.

**Still unresolved for the unspecified environment contract.** Did invocation consume its environment? Which roots remain caller-owned? May the caller retry? Neither `repeatable`, `consuming` nor `recoverable failure` answers those questions without the contract's transfer and outcome rules. In `EX-CALLABLE-FAILURE`, two explicitly conditional controls illustrate the difference: failure before a named transfer preserves the caller's permission only if the contract says so; failure after transfer and authorized discharge supplies no old permission to reuse. Neither transfer policy is selected for `make_adder` here.

For a callable promising a borrowed result on success, the promised relationship applies only when that normal result exists. A failed call cannot supply a returned-borrow guarantee for a nonexistent result. Cleanup obligations still apply to the failure edge, but physical reclamation is not itself a semantic ownership or retry permission. Recoverable status is also not automatically a source `Result` value.

An interface hiding the pre-entry/post-entry distinction must still make every promised continuation usable. [Modules §6](06-modules-and-interfaces.md) owns the full opaque counterexample and four unselected remedies; compile-time knowledge of possible states alone is not usable runtime choice information.

Sources: `primitive` §3; `TARGET-FN-002`, `TARGET-EFFECT-005/006/007/008/009`, `TARGET-RT-003/004`. The [compiler companion](../compiler/03-establishing-callable-authority.md) distinguishes semantic outcome obligations from their later physical realization.

Owners: the callable rule below; `TARGET-FN-002/003`, `TARGET-PIPE-007`, `TARGET-GEN-004`; `generic` G-02; `primitive` §3.

## 3. Check a symbolic body once, justify its calling contexts

Return to the partial Boolean operation in the [operations chapter](07-operations-definedness-and-failure.md): its exact domain is `x = False`, and `p(False) = True`. Assume its model, realization and callable-precondition contract are admitted. Define symbolically:

```text
g(x) = p(x)
g's admitted precondition: x = False
```

**Checking the body.** Assume an arbitrary symbolic `x` satisfies the declared precondition, `x = False`. That premise establishes that this use of `p(x)` is within its exact domain. A completed check can establish the whole body contract under that premise without knowing a runtime value of `x`. This is a complete check of the conditional claim, not an unfinished check of the different claim that every Bool permits `p(x)`.

**Can the premise be met?** Establishing the conditional contract does not also show that any calling context can satisfy its precondition. If the premise is impossible, there may be no authorized instance, while the conditional judgment remains valid. This observation neither bans such declarations in general nor adds a required satisfiability check.

**Checking a call.** For `g(e)`, the calling context establishes `e = False` for the exact argument and scope, or checks an admitted transfer through its own contract. An arbitrary Bool with no such justification cannot pass this relying boundary. Checking the body does not discharge every future caller's obligations.

**Repeated execution.** The checked substitution/context relationship applies to its corresponding dynamic instances. No runtime proof object or fresh proof search per invocation is introduced. Repeated calls with an immutable `e` whose `False` fact remains valid can reuse the conditional justification where the admitted relation covers those executions.

`EX-CONDITIONAL-REUSE` contrasts legitimate instantiation of this checked conditional contract with an attempted call whose precondition is unestablished. It complements `EX-INVOCATION-FACTS`: an observation about an earlier invocation cannot justify another merely because they share call-site occurrence `C`. One occurrence may execute zero times, once or many times; every instance must remain covered by the checked relationship.

Ordinary invocation arguments and transient domain proofs belong to exact-use authorization, not automatically to specialization identity. Meaning-changing static selections do belong to specialization where required; shared code cannot hide such a selection as transient evidence.

### Can the result justify the next call?

**Given.** Keep the exact same interpreted operation `p`, whose domain is `{False}` and whose value at `False` is `True`. Its admitted realization supplies that successful-result relationship; no new postcondition syntax or proof method is assumed.

**Derived.** `EX-RESULT-COMPOSITION` separates three questions:

| Proposed use | What follows |
|---|---|
| `p(False)` | The argument meets the domain condition; the mathematical result is `True` |
| `p(p(False))` | The inner result is `True`, so the outer mathematical application is outside the exact domain |
| A use-authorization attempt for `p(t)`, with only `t : Bool` supplied and no completed positive or negative determination | The supplied justification establishes neither permission nor a counterexample; this attempt remains `NotEstablished` |

The inner result belongs to `Bool`, but the stronger fact that it equals `True` disproves the next call's required predicate. The same operation name and a matching result/input ValueSpace do not make the composition permissible. This is mathematical/domain reasoning about the proposed expression, not a recorded execution of an inadmissible outer call or an undefined-language-behavior permission.

The last row describes the requested statement and the work completed by a particular attempt, not a rule that symbolic arguments force `NotEstablished`. Ask instead whether an unconditional body may call `p(t)` for **every** Boolean input. The admitted input `t = True` is a counterexample; a completed exact check can refute that universal permission claim. Symbolic reasoning can establish positive, conditional or negative claims. `EX-RESULT-COMPOSITION.4` records this separate universal question, not a capability implemented by the current compiler.

A successful-result contract states relationships the caller may rely on when a normal result exists. Source/codomain shape alone does not establish them. To compose calls, justify the first input, establish its outcome, then check whether that outcome supplies both the facts and permissions required by the continuation. A success-only relationship is unavailable on a failure edge with no normal result.

The [Effects and failure chapter](05-effects-failure-and-continuations.md) follows that continuation through observable prefixes, different failure origins, intervening calls and path-dependent ownership joins.

Owners: LANG-OP-005/010; exact-call binding COMP-OP-006, with realization COMP-OP-005 as prerequisite; `generic` G-01/G-02/G-04; `TARGET-CHECK-008`.

## 4. Let a lifetime or usage fact decide the answer

For the lifetime comparison, let a particular capture refer to root `R`. Its specified borrow contract requires `R` to remain live throughout invocation and through every use of a borrowed result. Compare that requirement with the actual end of `R`'s lifetime. The example assumes a profile admitting this borrow form; it does not extend an initial promotion-only profile.

| Proposed use of a shape-compatible callable | Decisive fact | Consequence |
|---|---|---|
| Invoke a callable borrowing root `R` | `R` ends before invocation | The use cannot satisfy the required lifetime relationship |
| Invoke a callable under an admitted arrangement retaining its required root | The root and correlated returned borrows remain valid through their required uses | This lifetime condition is satisfied; construction, escape and usage conditions must also be established |

`EX-CAPTURE-LIFETIME` is not “borrowed closures cannot escape.” A borrowed root may outlive the constructing function. The comparison concerns the actual root/region and proposed invocation, escape and result use. Merely surviving the call is insufficient when a returned borrow lives longer.

In `EX-INVOCATION-MULTIPLICITY`, an admitted repeatable protocol permits two sequential calls when its capture, result and usage conditions are established. This need not copy the callable. Contrast a first invocation that consumes its environment: a second use of that consumed instance, without admitted reacquisition or reconstruction, lacks the required usage authority. Shape equality grants no second invocation. UsageLinearity checks actual fulfillment rather than being assumed while constructing its own audit input.

In the positive control, the first call returns normally and its admitted contract leaves the required use permission available, with the required roots still live. This need not involve a transfer out and back. Consumption without recovery, an ended required root, or a failure outcome that does not leave that permission available defeats this particular justification. Sequential repeatability makes no promise about an overlapping reentrant call through a callback.

### Two sound contracts can still compete for one permission

**Given.** In `EX-JOINT-USAGE`, contracts A and B are individually checked: each requires exclusive ownership of its supplied root and specifies an invocation that consumes that obligation. Their declarations and capture descriptions are well formed. The combined construction and sequence have **not** been assumed to pass UsageLinearity; that joint question is what the example tests.

**Derived.** In `invoke a; invoke b`, if `a` consumes the only available permission for `R` and no transfer back, recovery, duplication or split is admitted, `b` cannot then obtain the same permission. Both conditional proofs remain valid; the program cannot fulfill their premises in this sequence. With independently available roots `R1` and `R2` and corresponding separate permissions, this particular conflict disappears. That establishes neither every remaining program obligation nor compatibility from different pointer addresses alone.

Sharing a proof that describes a resource requirement does not duplicate the resource permission required by its applications. This is why separately checking interfaces cannot replace the later joint-use audit. A permitted borrow, transfer or resource-specific split needs its own contract; the example does not outlaw all uses sharing a root.

Lifetime is not state validity. In the later-contract sketch `EX-STATE-VALIDITY`, an admitted capture retains access to state whose relevant contents may change. Observing `False` at construction does not justify `p` on a fresh read of `True` at invocation, even while the root remains alive. Compare an immutable captured `False` with a valid unchanged argument relationship. The first observation concerns a different value; the second may support conditional reuse. This illustrates relevant-state validity, not admission of mutable captures into the current fragment.

Suppose a read first produces immutable `v = False`, then the underlying state changes to `True`. `g(v)` still receives `False`; `g(a fresh read)` receives `True`, under the stipulated read/state contract. The fact about `v` remains true but does not describe the fresh read. The [Effects chapter](05-effects-failure-and-continuations.md) develops this distinction across an intervening call and its normal or failure outcome.

Owners: `TARGET-FN-002`, `TARGET-EFFECT-006/008`, `TARGET-PIPE-009`; `generic` G-01/G-04. Construction facts and requirements meet at compatibility checking; actual invocation/consumption fulfillment remains the later audit's responsibility.

<!-- rule:LANG-FOUND-005 -->
<a id="LANG-FOUND-005"></a>
## 5. A callable carries obligations beyond its signature

A closure's semantic code identity and ordered capture mapping are distinct from its physical function/environment representation. Independently owned nested environments retain their ownership boundaries even if field order within one representation changes.

Declaration requirements, construction-local capture/lifetime facts, occurrence-local candidate requirements and audited usage fulfillment remain distinct. A signature or physical pointer shape alone does not establish callable usage permission. Ordinary closures and indirect calls retain their declared delivery-profile obligations independently of the separately enabled Dynamic Model Capability.

General recursion does not itself establish termination. Its totality remains general-recursive or unknown unless separately proved.
<!-- /rule:LANG-FOUND-005 -->

<details><summary>Provenance and rule ownership</summary>

This existing block moved unchanged from the foundations in CORE3. It retains its sole ownership, stable anchor, dependencies and A097–A099 mapping. The mixed language/compiler qualifications are preserved; any later split needs deliberate ownership accounting. Sources: `TARGET-FN-002/003/004`. Revision history is recorded in [review notes](../review-notes.md).

</details>

## 6. Reference vocabulary: shape, requirements, facts and validation

Having used the distinctions, we can summarize them. These are reading categories, not required runtime or persistent-ID types.

| Term | Question |
|---|---|
| Declaration / bound occurrence | Which entity is declared; which entity does this occurrence name? |
| Semantic code definition / specialization | Which shared computation, after which meaning-changing static selections? |
| Closure construction / resulting value | Which computation constructs the callable, with which capture mapping? |
| Call-site occurrence / invocation | Which program occurrence; which dynamic evaluation of it? |

The interface itself has distinguishable facets:

| Interface facet | What it specifies |
|---|---|
| Shape / semantic signature | Exact source ValueSpace, codomain and source application convention |
| Behavioral contract | Definedness/preconditions, successful-result relationships, totality/divergence, effects and outcome-specific failure commitments |
| Declared callable requirements | Permitted invocation multiplicity, parameter/result usage, environment consumption, lifetime and escape requirements |
| Usage requirements | Required duplication/discard, consumption, borrowing and transfer guarantees or restrictions |

Construction/flow facts describe actual captures, origins, roots, lifetimes and possible callees. Usage validation establishes whether actual uses fulfill the requirements. Neither belongs in the interface table as an already-proved fact. Their relationships are developed in the [compiler companion](../compiler/03-establishing-callable-authority.md).

Thus “same signature” might mean only `I64 → I64`, not compatible behavior or use authority. These facets can interact without becoming one universal `CallableContract` hash. Owners: LANG-FOUND-002 and LANG-FOUND-005; `TARGET-ENTITY-003`, `TARGET-FN-001/002`, `TARGET-EFFECT-001/002/004`.

## 7. An interface precondition need not be the exact domain

Suppose a separately specified partial operation is mathematically defined exactly for `x ≥ 0`, but an admitted restricted callable promises use only for `x > 10`. At `x = 5`, the operation has a mathematical result while this interface has not promised use. At `x = -1`, mathematical undefinedness is a different issue. `EX-PRECONDITION-DOMAIN` retains that distinction.

A separately admitted checked wrapper can specify wider inputs and failure outcomes. Its domain, status, effects, totality and correspondence are its own contract. Missing precondition evidence does not silently select the wrapper. Source `Result` and runtime status also retain their separate meanings.

As a later compatibility question, assume a contract requiring the caller's guaranteed precondition to imply the implementation's required precondition. A caller guaranteeing `x > 10` cannot establish `x > 100` from that guarantee: `x = 11` is a counterexample. The guarantee does imply `x ≥ 0`, satisfying this particular implication check. Results, failures, effects, usage, lifetime and the other compatibility clauses still need to match. This selects no general function subtyping or implicit coercion; their complete contract remains to be supplied where not already admitted.

Owners: LANG-OP-001/004/005/008; `TARGET-EFFECT-002`, `TARGET-SEM-009`, `TARGET-ALG-004`; `generic` G-04.

A library can expose a callable contract while retaining private implementation dependencies. [Modules and interfaces](06-modules-and-interfaces.md) develops `EX-EXPORTED-CONTEXT`: a fixed `M.p` is not replaced by the client's same-spelled `p`, and retaining that dependency does not automatically put it in client scope. Public preconditions still need an admitted way for clients to establish them.

## 8. Obtaining a callable is part of an application story

In abstract `make_callable()(argument_a(), argument_b())`, obtaining the callable, evaluating its arguments and invoking its body are different computations. Arguments-before-application alone does not order every computation in this picture. The callable value must be available for invocation; this dependency does not choose its evaluation order relative to argument work.

Partial application can have an early stage producing a callable and a later invocation. An ordered capture mapping does not prescribe execution order for arbitrary capture-producing expressions. Source-form or operation contracts can settle particular cases; named vector traversal order does not become a global application rule.

The [transition account](../transition-map.md) and the [application-order research decision](../../../adr/004-application-evaluation-order.md) compare unselected alternatives for callee evaluation, arguments, captures and partial-application stages. The decision remains research-only here: unresolved is not deliberately unspecified and grants no arbitrary reordering permission. The [compiler companion](../compiler/03-establishing-callable-authority.md) also shows why moving construction into a body can change frequency, not merely order.

Next: [Establishing callable authority](../compiler/03-establishing-callable-authority.md)
