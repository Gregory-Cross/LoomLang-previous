# Algebraic Value Spaces, constructors, and matching

The Loom Language and Semantic Model. This chapter is an informative reading of retained target requirements, not a new governing block or a claim of implemented source support. Its [compiler companion](../compiler/04-preserving-constructors-and-matching.md) follows the same examples through validation.

## 1. Describe the alternatives, then construct one value

An Algebraic Value Space can describe a choice between constructors. Consider this closed, nonrecursive declaration and program. All spelling below is illustrative pseudocode; it is not a parser fixture or proposed grammar. Assume an admitted source fragment with the stated I64 operations and the required scalar usage capabilities.

```text
avs Choice = Empty | Full(value: I64)

let item = Full(3)
match item {
    Empty       => 0
    Full(value) => add_checked(value, 1)
}
```

`Choice` is the owner declaration. `Empty` and `Full` are its two constructors. `value` is a field of `Full`, with ValueSpace I64; it is not a third constructor. `Full(3)` constructs one Choice value whose active alternative carries the integer 3. It does not also contain an Empty value. A constructor with several fields contains those fields together, as ordered product structure; alternatives form coproduct structure.

At categorical elaboration, introduction and elimination are different operations:

```text
Empty:
    introduce the Unit alternative through Empty's semantic injection path

Full(3):
    introduce the I64 alternative carrying 3 through Full's injection path

match:
    eliminate the resulting coproduct through complete Case analysis;
    pass the active payload to the selected arm
```

`Unit` is the nullary `Empty` alternative's semantic payload. It does not add an implicit source-level argument: the source form is `Empty`, not `Empty(unit)`. `Full` does take its declared I64 source argument. Constructor identity includes its owner, stable ordinal, ordered field ValueSpaces, source name/provenance, exact result application and semantic injection path. Another declaration's constructor spelled `Full` is not this constructor. The concrete spelling resolves before categorical elaboration (`TARGET-AVS-001/002`; `kernel_base` SEM-COPRODUCT-001; LANG-FOUND-004).

**This example.** The two alternatives elaborate through `Unit + I64`. The named declaration and constructor identities remain.

**Larger declarations.** The target specifies a canonical grouping into binary sums for larger nonrecursive declarations. Initially, that grouping is right-associated unless a versioned declaration contract says otherwise. For three alternatives with payload spaces `A`, `B` and `C`, right association means `A + (B + C)`.

**Why grouping matters.** The selected grouping determines the exact injection paths. Flattening the memory representation does not change it (`TARGET-AVS-003`; `TARGET-SEM-007`).

## 2. Match the active constructor

The match evaluates `item` once and selects the Full arm. Its binder `value` names the active integer only inside that arm. Checked addition of 3 and 1 returns 4. The Empty arm is not evaluated. This is a contract-derived answer for `EX-AVS-MATCH`, not an observed compiler run.

The two constructor patterns cover the closed family. Omitting Empty leaves a non-exhaustive match, rejected by default under the retained requirement; a known value in this teaching example is not a general waiver of that rule. Redundant or unreachable arms require diagnostics, and source arm order remains relevant where overlap is legal. This example needs neither guards nor or-patterns, which remain deferred unless separately specified (`TARGET-AVS-004/005`).

Change only the initializer to `Empty`. The result is 0. Even if the Full arm instead contained `add_checked(MAX, 1)`, that unused arm would not run. Selecting Full with that replacement arm body produces the declared checked-overflow outcome, with no normal integer result.

A failure while producing the scrutinee is earlier still:

```text
Full(add_checked(MAX, 1))
    -> payload evaluation reports checked overflow
    -> no completed Full value is constructed
    -> no match arm runs
```

The failure does not construct `Empty`, and an exhaustive match is not a recovery handler for failure incurred while producing its scrutinee. These controls assume the admitted executable forms and their ordinary prerequisites; they are not promises that every profile accepts every statically known failing source program (`TARGET-SEM-008/009`; LANG-EVAL-002/003).

## 3. Constructor identity survives equal payload shapes

Different alternatives need not have visibly different payload ValueSpaces. In this second illustrative program, EX-AVS-CONSTRUCTOR-IDENTITY, assume the same admitted scalar prerequisites as above. The two controls bind `item` to the value shown:

```text
avs Direction = First(value: I64) | Second(value: I64)

match item {
    First(value)  => 0
    Second(value) => 1
}

item = First(3)   -> 0
item = Second(3)  -> 1
```

Both alternatives carry the same I64 value, but their semantic injection paths select different continuations. Equal payload shape and value therefore do not merge constructor identities. This is a semantic distinction, not a requirement for a universal runtime tag or for one tag operation per source constructor. If this closed family is materialized under the first conforming representation profile, its validated map uses `StoredTag`; the physical tag remains outside AVS semantic identity (`TARGET-AVS-002/003/005/009`).

## 4. Field access also has a usage contract

Selecting a field is not, by itself, permission to copy, consume or retain it. For EX-AVS-LINEAR-ELIMINATION, suppose a `Ticket` field has an explicitly stipulated linear obligation, while the scalar field has the ordinary capabilities needed below:

```text
avs Parcel = EmptyParcel | Packed(ticket: Ticket, count: I64)
```

In a borrowing match, `Packed(_, count)` may omit a name for the ticket without transferring or discharging its obligation: the projected values are dominated borrows and the parent Parcel remains responsible. A pattern controls which names the arm receives; omission does not consume the field.

**Setup.** Consider a proposed consuming match whose `Packed(_, count)` arm merely returns `count`. Assume the declaration, constructed scrutinee, exhaustiveness and request for consuming elimination are otherwise well formed. Whether the arm body passes its usage check is still the question.

**At arm entry.** The selected arm has an infallible entry commit. At that point, the parent obligation ends and the complete set of active child obligations becomes live, including the unnamed `Ticket` obligation.

**What the wildcard does.** The wildcard omits a binding for the ticket. It neither removes the `Ticket` obligation from the transfer nor supplies an authorized consumer.

**Why validation fails.** Without a separately admitted authorized use or discharge of that obligation, the arm must fail usage validation. Binding `ticket` and passing it to a stipulated authorized consuming operation illustrates the missing use. This example does not select a general discard policy.

Failure before the consuming commit leaves the parent live. After commit, the parent is dead and every active child obligation—not merely the named fields—is live. Borrowing performs no such transfer. Nested borrows retain their ultimate lifetime-owning root, and partial destructive extraction or consumption through a shared reference still requires separately specified authority (`TARGET-AVS-006`).

The active alternative is computational information when it determines which continuation runs. Erasing a static proof does not license losing that distinction. The compiler may realize it through its admitted representation contract; these closed examples do not resolve the separate open question of what information an opaque module interface must expose.

Sources: `TARGET-AVS-001`–`006`, `TARGET-AVS-009`, `TARGET-SEM-008/009`; `kernel_base` SEM-PRODUCT-001, SEM-COPRODUCT-001 and SEM-EVALUATION-ORDER-001. Generic and recursive declarations have additional contracts; these examples do not exercise them or expand a selected release profile.

Next: [Preserving constructors and matching](../compiler/04-preserving-constructors-and-matching.md)
