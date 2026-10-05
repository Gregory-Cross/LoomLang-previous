# HS-CAP next scope and G4 erratum — 2026-10-05

Status: Codex A's bounded scope selection under relay 0101. External proposals
and independent review precede application. No Rust is changed by this record.
HS-CAP acceptance remains HELD; C-HS-1 is OPEN, S-HS-8 is OPEN/REACHED and H1/S1
remain HELD. This record grants no integration, phase or cutover clearance.

## Bound inputs and reviewed result

All package paths below are under `C:\Users\grego\.codex\reviews\`.

| Input | SHA-256 of OUTPUT_BINDINGS.json |
| --- | --- |
| `2026-10-05-CODEX-C-REVIEW-HS-CAP-R2-SOURCE` | `b4f5c07c3e5671ac16789f451554fab116ab6dbb451d5913b1fdcc2e39130661` |
| `2026-10-05-CODEX-D-REVIEW-HS-CAP-R2-CONFORMANCE` | `05b9a3c9a3076022470bf134fae92de482cba78d26192f4887344f015df597b0` |
| `2026-10-05-CLAUDE-B-HS-CAP-R2-STOP-DIAGNOSIS` | `ecd8f5a5013681637818625d78c36e6861999b886b2d8151700d9211e29bfff1` |
| `2026-10-05-CODEX-B-N13-ALIAS-TWIN-BINDING` | `33365bbd75aa1673696a5d509f141fe960081b87732e722208b04e153d1f44da` |

SOURCE: C cleared R2 source with notes; D found bounded conformance with notes,
holding acceptance. The executed/final R2 inventory is
`70f33a40bc99a62cd92163a784d99c9f6f5b1bd7eec5591faa4456c114735647`,
in `2026-10-05-CODEX-A-HS-CAP-R2-VERIFICATION/run-02-after/SOURCE.json`.
Its 208 selected controls give 187 PASS and 21 NONPASS; all 167 R1 passes remain
passes on that subject. The twelve later SSA ABI refusals, three materialization
ambiguities and G4 assertion failure do not demonstrate their unreached tails.
Neither review accepts the live held overlay as the executed R2 subject.

## Selected next pieces

### 1A: ground the fixture with an actual closure

Select the diagnosis's test-only 1A. Replace the shared borrowed fixture's
`type_identity` Function witness with `make_adder{0,()}` produced by the existing
fixture factory; remove that extra Function. Preserve real semantic derivation,
the explicitly checked test-only ownership specialization, classifier and SSA
guards, and every owning runtime/RC/aggregate/cleanup assertion.

SOURCE: equal visible callable types are interned; only Closure definitions add
the hidden environment to the physical ABI. INFERENCE: the Function witness
collides with the adder's protocol. The existing log does not print both ABI
operands. Bind their actual definition/protocol/ABI operands in the next finite
test evidence before reporting that causal attribution as observed. No mixed
Function/Closure ABI admission rule or lowering redesign is selected.

### 2A: correct own-parameter flow selection after inherited binders

Select a bounded production repair proposal for 2A, instead of permanently
disposing these continuations as 2B. The elaborator issues whole-lexical ordinals,
with inherited binders first; CM currently indexes its own-parameter flow vector
with those ordinals. The correction uses an independently established logical
inherited prefix for the **construction owner**, then checked subtraction for
the owner's own parameter suffix. It must not use the child's capture count,
physical fields, ABI widths, maximum ordinal or partially refined flow length.

The proposal must reconcile relevant incoming constructor contexts, including
ordered binder identity and count. A zero-capture CurrentClosure reference must
not overwrite the owner's Curry prefix. Missing, incompatible, sparse or
projected contexts must not acquire a fabricated prefix or new source admission.
Keep unavailable flow conservative; preserve the existing explicit
CurrentEnvironmentSlot namespace, protocol precedence, capture populations and
supplied ordinal encoding. Neither clamping nor wrapping is permitted.

Any new scan, index, lookup or temporary allocation requires its actual bounded
work/storage account. No resource limit changes, free preflight or unpaid search
are selected. If the proposed prefix cannot be established within this scope,
return the missing binding and keep the affected continuation NOT REACHED.

Both existing namespace tests encode the old convention:
`capture_source_namespaces_with_equal_ordinals_resolve_distinct_flows` and
`production_topology_preserves_equal_ordinal_capture_namespaces`. Correct their
fixtures to the elaborator's convention; retain the namespace distinction and
owning budget/identity assertions. These changes must be explicit in the review.

INFERENCE: supplied ordinal bytes need no format change, but improved flow may
change selected protocols, edges, identities and refinement work. There is no
general theorem that every previously materializing module retains its result.
Compare actual unchanged-source protocol/edge/topology outputs and account any
difference; do not claim preservation from a unique fallback alone.

Codex C reviews the production source, Codex D reviews conformance and C9/V5
dependencies, and Codex B reviews added work/storage and denial boundaries.
The unchanged C-HSI-3 and P5 candidate texts retain their intended shapes and
oracles. Record actual helper/node/candidate operands and the post-currying
descriptor before claiming that their continuations execute.

### S3: correct P1's obligation and retain a distinct three-hop subject

For unchanged P1 under H=true/S=false:

```text
match{y,case{x,eq{x,1},10},case{x,add{x,20}}}
```

both case binders shadow the enclosing function's `x`. The second arm uses its
own parameter. The outer Let helper reads captured `y` to initialize that arm.
SOURCE: R2 reports one chain `[(def4,2)]`. INFERENCE from desugaring and binder
authority: one terminal data-load hop is correct; the printed DefId is not an
expected semantic selector.

Amend the fixture-specific G4 duty to require the complete singleton chain
through the outer Let helper's field2, structurally joined to its construction
owner. Keep `exact_capture_chains`' carrier, terminal and helper-root checks;
retain P1 values 22/10 and subsequent runtime obligations, P7 and census duties.

This is a dated erratum to the application of the inferred H4 table in:

- `2026-10-02-CLAUDE-B-HS-CAPTURE-ASSOCIATION-DESIGN/CONTRACT.md:162–168`,
  SHA-256 `f6f621d220823229b3bd68924a62b705f0ab03a5b4d81ff3e4e1ce13927cba10`;
- `2026-10-05-CODEX-C-REVIEW-HS-CAP-IMPLEMENTATION/CONTROL_OBLIGATIONS.md:10`,
  SHA-256 `91f4c46e3ec76aec2b3ab8f3e589f46e14823e252d2b0a2fec453d5b1dd9c547`;
- `2026-10-05-CODEX-A-HS-CAP-REVIEW-INTAKE/R1_WORK_ORDER.md:64`,
  SHA-256 `ea8e9d661c5566cc3da6e29c04dec9217c4bd9e03e49a8147e35926dd416fc26`.

Preserve their sealed originals and the failed historical execution. This does
not change the general path-composition rule or waive three-hop coverage.

Select 3B as a **distinct** test subject:

```text
match{y,case{z,eq{z,1},10},case{w,add{x,w}}}
```

Use enclosing `x=13`, y=2 and y=1, with expected values 15 and 10. The fallback
actually reads inherited `x`; the proposed carrier/carrier/data sequence
(1,1,2) remains INFERENCE/NOT RUN. Independently join its helpers, constructor
owners and field identities before asserting it. Do not relabel this as the
original P1 result or treat another depth-only positive as its exact proof.

## N13 binding disposition

SOURCE: B resolves the original paper recipe to Slice3 R0 REVIEW:45/49,
SHA-256 `b99811999f4546caeee47614541ec4694cc7c2e59a98dcb540d2b90d2ec26e73`.
It is a raw, inferred, unexecuted one-parameter Function with
`Eval(Snd,[Unit])`, owner domain Callable(P1), root source domain
Product(Unit,Callable(P2)), and proposed distinct equal-byte Unit→Unit protocols.
The symbolic display token `Unit->Unit` is not a native canonical encoding.

Keep that recipe separate from the executable two-parameter Fst/Snd I64 baseline
in `open_ordinary_indirect_origin_fixture`. The latter publishes V4 during
construction, then its test removes/rebuilds bootstrap and compares native
I1/A/B products; it supplies neither the alias pair nor full P admission.

Paper provenance is RESOLVED. Equal-byte and differently encoded executable
twins remain OPEN/NOT RUN. Native protocol declarations/bytes, complete fixture
and source authority, receiving entrance/provider/admission facts, and the
different-byte replacement remain missing. S4-PROBE-01 may run only its already
bound executable inputs; do not invent or reseal alias authority to fill this
slot. No E4-5, S4-F2, C10 or X1 closure follows.

## Work order and verification boundary

Claude B writes the exact-preimage external proposals after its existing
S4-PROBE-01 assignment. Keep the fixture/obligation correction separate from
the production CM repair for review and attribution. Codex A remains the sole
repository writer and native builder. The external task cards, input/preimage
bindings, control selection and N13 addendum are in
`2026-10-05-CODEX-A-HS-CAP-NEXT-SCOPE`.

This increment is documentation and scope selection only. Finite package,
source, obligation and preservation checks were performed; native tests and
both broad suites are NOT RUN. Later implementation needs enumerated owning
regressions, intended negative/resource boundaries and independent review.
G1/G2/G4 completion, the lawful U1c continuation, full G6 census, remaining
St-A/St-E controls, direct legalizer O6/N5 and other existing duties remain at
their recorded scopes. No aggregate PASS count substitutes for them.
