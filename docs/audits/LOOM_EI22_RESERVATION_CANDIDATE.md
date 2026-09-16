# EI22 source-dimensional reservation candidate — conditional, not adopted

This is a bounded successor investigation under P section 15.2, not a change to
that contract. The old reservation remains refuted; its historical acceptance
records retain the reliance restriction in
[EI21](LOOM_EI21_RESERVATION_RELIANCE.md). No new estimator, admission rule,
constructor limit, canonical readiness count or initializer contract is installed.

## Covered interval and proposed composition

The subject is the existing default-profile private P preparation route: four
direct producers/classes, no adapters, default eligibility. The interval starts
after original topology removal and successful fresh V4 construction, includes
frozen inputs, D construction and later independent reconstruction, and ends
before candidate-witness construction/commit. Earlier V4 constructor workspace
and later witness/commit are **not** covered. An interval bound must not be
presented as a whole-invocation memory or authority theorem.

Each U bounds additional logical ownership at every prefix, including pending
records before rejection, excluding borrowed caller inputs and including its
owned return r. Equal-content clones are separate owners. Serialized bytes,
embedded identities and nonowning frames do not become logical records because
they occupy memory. The proposed envelopes deliberately overcount some indexes,
paths, Open flow leaves and scalar structures; those allowances do not redefine
canonical readiness.

Use these finite call interfaces:

```
N = native D construction             V = independent native validation
T = native/V4 correspondence          W = N followed by V and T
I = later independent private reconstruction
F = source authority, I1 shadow, A traversal, A ordinary, B, C inputs

r_V = 2 + blockers                  r_T = 1
r_W = r_N + blockers + 4

U_V = max(v_pre, assembly + 7 + U_N, v_post)
U_W = max(U_N, r_N + U_V, r_N + r_V + U_T, r_W)
U_I = max(U_V, r_V + U_T, r_V + r_T + 6 + U_W)

f   = 1 + sum(returned input stage sizes)
U_F = 1 + max(stage-prefix returned sizes + next stage U)
U_Fv = max(reverse-shadow validation, A traversal validation,
           A ordinary validation, B validation, C validation)

R_interval = S + R_old_V4 + R_new_V4 + 16 + fixture_ordinals
             + max(U_F, f + U_Fv, f + 6 + U_W, f + r_W,
                   r_W + U_I, r_W)
```

The `7` is not an unexplained repair constant: it is assembly-external replay
specification allowance 6 plus the validator's **own I1Session**. Its nested N
creates another session inside U_N. Instantiate that residual at every V call.
The existing session survives replay for witness sealing; no lifetime or
collision-checking scope is changed. The 6 explicitly overcounts two spec
aggregates plus the four default producer entries; arbitrary stored profiles
cannot borrow this default-profile assumption.

The final I equation discharges the former `i_specs` and `i_tail` placeholders.
D's later reconstruction retains its local reconstruction report, V4 report,
copied specs and reverse W through equality/identity checks. Those checks borrow
records and compute scalar/byte bounds. Since U_W includes r_W, its third term
also covers spec construction and the final retained tail. It does not cover
another hidden recursive D layer: V calls N, not W.

The initial source S and both resident V4 objects are added once. P's fixed
16-plus-fixture-map allowance explicitly overcounts bookkeeping/rebinding
objects; it is not multiplied by Rc handle count. Its predecessor/D censuses
are borrowed/scalar folds, so their checkpoint retains f+r_W without creating
another authority generation. Source records here use the prescribed metric,
not the total bytes of an arbitrary source graph.

## A: source history rather than repeated global ceilings

For definition d, count structural occurrences N_d, fanouts F_d and injections
E_d. Count repeated ports, not just distinct graph/object IDs. Over the semantic
object DAG let lambda(Callable)=1, lambda(Unit/I64/Bool)=0, and lambda(Product/Sum)
sum its child ports. Do not traverse a Callable's protocol for this leaf count.
Q_d is at least one and bounds every source root A can use for Open seeds.

```
G_d = Q_d (E_d + 1) 2^F_d
c_d = applicable source construction-origin catalogue size
K_d = largest fresh origin list, at most c_d
B_d = G_d c_d
H_d = 2 N_d [ B_d(B_d+1)/2 + G_d B_d ]
h_d = min(1,048,576, H_d)

J_d <= h_d,       sum_d J_d <= 1,048,576
raw_origin_mass <= J_prior + 4J_d + 2max(J_d,K_d)
R_d = min(sum_prior h_e, 1,048,576-h_d)
      + 4h_d + 2max(h_d,K_d)
```

The catalogue ties each construction origin to its actual produced helper;
there is no independent definition-count multiplier. Membership universes are
position-specific: the same origin at two leaves counts twice. Compatible slot
shapes are fixed after first installation. Only first successful fanout and
injection installations can increase maximum shape; later incompatible shapes
reject. Fresh rejected shapes can reach 2G_d and are included separately.

The slot history argument counts whole-slot charges, not only new members.
An installation introducing members belongs to an increasing subsequence of
the triangular sum; an installation introducing none must open a previously
closed position, at most q times. Completed definitions retain raw records but
not the current definition's state-copy multiplicity. Zero origins may eliminate
history terms, never indexes, sessions, Open leaves or returned roots.

The detailed A wrapper envelope includes state/raw indexes, pending work,
detached identities, partial joins, finalization, ordinary declaration
projections and reverse validation. Its pending-queue bound uses at most
2N_d+J_d changed installs; successful zero-mass fixed shapes are terminal.
It explicitly overcounts source-shaped callable leaves instead of excluding
all zero-origin workspace.

The supplied finite reference model was rerun unchanged in ordinary Python,
`-O` and `-OO`: 13 configurations, 1,111 states, 51,370 strict comparable pairs,
and 729 per-definition controls agree. This checks the finite combinatorics,
not the Rust/source-to-universe theorem or complete reservation.

## Remaining families are explicit, but still proposed source arguments

The following detailed reports are retained in the repository. Their exact
dependency receipts and any earlier test-only source postimages are preserved
in the review package; the proof-relevant production bytes remain unchanged:

| Report | Covered ownership |
|---|---|
| [A history](ei22-reservation/history.md), [A wrapper](ei22-reservation/a-wrapper.md) | Source-to-first-shape/origin universe; charged history; A native, returned, wrapped and reverse-validator envelopes |
| [Residuals](ei22-reservation/residual.md) | Validator session/specs, witness/report/wrapper returns, source-potential B and C populations, lookup/index envelopes |
| [D local](ei22-reservation/d-local.md) | Direct requests/arguments/inheritance, assembly, graph/SCC scratch, native D, validator pre/post phases |
| [V4 terminal](ei22-reservation/v4-terminal.md) | Native projection retained during V4 projection, both during comparison; complete original/fresh V4 resident field census |
| [Upstream](ei22-reservation/upstream.md) | Source-context/declaration reconstruction, I1 failed prefixes, F/Fv and P bookkeeping/census locals |

These are parameterized analytical candidates reviewed by the primary at their
stated scope, not machine-checked proofs or independent completion acceptance.
The reports' deliberate overcounts must not be transplanted into the actual
readiness census.

Notable rejecting-prefix discriminators are retained. ProductSpread/Gather
may clone an immediate Product's w members before rejecting its arity, so w
is not replaced by actual/formal argument count. The narrow I1 binary-spine
arity bound does not bound arbitrary Product width. C can hold two outcome
generations and observations built before mismatch-count rejection. Native D
retains its assembly after cloning it into core. T owns a separate session and
both executable projections, although its returned report is only one record.

For predecessor construction, the source shadow's canonical-section projection
count sigma is also covered: its returned shadow bound r_H is at least sigma,
and the inclusive predecessor bound is at least r_H. Thus the existing
`1 + max(A validators, B validator, C validator, predecessor return)` envelope
covers the initial canonical-shadow staging and standalone reconstructed root;
the root must not disappear from later phases.

The generic V4 field census includes protocol/canonical-identity maps, captures,
call/construction/iteration/value records, candidate arrays, SCC members and
reverse/structural indexes—not only the executable projection. Fresh V4 has
source/path bounds; the retained **original** has its own lengths. Source
typestate alone does not prove the original absent or same-source-bounded.
Use its real existing dimensions or establish the exact ingress invariant.

## Exact remaining implementation/review boundary

This is not yet an implementable, admitted successor. Before production edits:

1. Bind one dimension-acquisition procedure before protected construction.
   Existing S does not encode unfolded Q, repeated Product ports, source-context
   imports/units, occurrence-weighted capture paths or original V4 dimensions.
   Some source-context counts are private and need a narrow in-module query.
2. Account for that procedure's own work/storage and decide cycle/overflow/
   resource rejection behavior. I1's later acyclicity result justifies reached
   A; it does not authorize an earlier unchecked DAG computation. Do not
   saturate a triangular product before division and accidentally undercount.
3. Produce source-bound dimension and admission worksheets for **every selected
   private corpus case**, including empty, chains/cycles and retained unresolved
   normal-source cases, under all sixteen unchanged limits. No predictions are
   asserted from these formulas alone, and old admission brackets are not laws.
4. Independently review the full substituted candidate and sufficient-allowance
   semantic preservation, plus near-boundary resource behavior. If admission is
   unusable, refine this envelope or explicitly select a staged scheme; do not
   raise a quota, exclude the empty case or substitute a guessed constant.

C's independently owned identity projections also warrant a narrow alignment
check against the normative readiness census. The conservative reservation
allowance does not itself prove a census bug or authorize a census change.

EA completion is a separate production-V4 subject and need not await these
private reservation obligations. No new Kani/Verus, parser proof, research
integration, production V5 cutover or UsageLinearity bypass is implied.
