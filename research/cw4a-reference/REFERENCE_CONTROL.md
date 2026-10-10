# REFERENCE_CONTROL v1 — proposed typed reference-only interface

**PROPOSED; not adopted, applied, compiled or executed.** This is the narrowly
named mode amendment requested by A0182. It does not release B140's 38 HELD
joins or authorize a pilot. Independent source and resource review precede
writer application. Full campaign custody, profiles, funding and D5 numbers
remain HELD. There is no `LOOM_PENDING` object, Loom execution or receiving claim.

SOURCE: A0182's raw digest matched before action. The two current unheld crates
were captured from the working tree at observed HEAD
`8a2b31e832221846ee98ee452db36a9bdfb797f5`. Their exact preimages are bound in
INPUT_BINDINGS. CW4B R2 and B140 agree on global-original scope, checked
mathematics, rejection versus operational inability, immutable custody and
check-before-use. The checker's public `check_mathematics` returns mathematical
support; `verify_wire` and its held transport/receiver entries remain unchanged.

## 1. Exact mode and authority boundary

PROPOSED: this mode is the **in-process Rust reference control**, implemented by
`cw4a_reference::reference_control::ReferenceControl`. The compiled Rust types
are its only interface schema. No decoder, external response import, hash
advertisement, authenticated wire receipt or compatibility with a Loom ticket
is supplied. No serializer, identity hash or numerical wire width is selected.

The public mathematical verifier remains Q's independently authored crate.
The adapter calls its API and never reproduces its tour, cut/lift, enumeration,
tree-minimum or root-pair proofs. Original data, objective and scope are fixed:
complete undirected nonnegative integer packed costs, exact city IDs, total
closed-tour cost and `Scope::GlobalOriginal`. Only TOUR_UPPER and
ROOT_ONE_TREE_LOWER can be published; atom proofs are checked as bound
contributions. No conditional lower bound, replacement, pruning, region
completion, retirement, ordering, discovery or D3 consequence follows.

## 2. Original data, context and profile

PROPOSED constructor:

```text
ReferenceControl::new(cities: Vec<u64>, costs: Vec<i128>,
                      context: ReferenceContext, profile: ReferenceProfile)
    -> Result<ReferenceControl, AdmissionFailure>
```

The original vectors move into Q's `Matrix::new` using the controller's own
cumulative checker meter. The matrix is then private, immutable and shared by
owned `Rc` references. There is no mutable getter or retained mutable source
alias. Original caller allocations and transport are not silently priced by
these counters. Admission failures return both meter prefixes.

`ReferenceContext` has twelve explicit u64 labels: experiment, epoch, task,
occurrence, attempt, program, policy, state_schema, recipient, generation,
transition and consumer_map. They are immutable reference metadata, **not**
authenticated program, checker, source or policy identities. Equal labels do
not authenticate a response or make two controllers interchangeable.

`ReferenceProfile` explicitly supplies max_cities, max_contributions,
max_cuts_per_inequality, adapter `KernelBudget`, checker_work and
checker_scratch_cells. There is no default, renewed per-request credit,
adopted campaign cap or successful whole-route fit assertion. Current i128
mathematical arithmetic and the two local meter definitions are implementation
profiles, not an adopted canonical wire or all-in cost model.

## 3. Exact immutable pending request

PROPOSED:

```text
request_tour(TourProposal) -> Result<ReferenceRequest, ControlFailure>
request_bound(BoundProposal, Vec<checker::Contribution>)
    -> Result<ReferenceRequest, ControlFailure>
```

One outstanding request is permitted per controller. A request owns an
immutable private object containing a controller seal, monotonically increasing
local serial, exact original matrix reference, complete context/profile,
previous published snapshot (or explicit absence), and the complete typed
checker claim. Construction has no public unchecked shortcut. Serials never
wrap or restart within a controller. A new controller gets a distinct live
seal even with identical metadata, matrix and local serial.

The tour adapter copies the complete producer order and adds its explicit
closing vertex; Q checks feasibility and original cost. The bound adapter moves
the exact potentials and supplied proof population, checks multiplier
association, and partitions the complete producer edge list into the nonroot
edges and exactly two root neighbors. Proposed edge weights, degree metadata,
minimum and producer trust flags are never accepted as proofs. Q independently
checks the resulting whole certificate and claimed corrected value.

Each contribution includes all cut members/coefficients, atom members,
city-to-atom map, auxiliary complete costs, threshold, proof family and
multiplier. No boolean substitutes for a proof. The request's bound certificate
has explicit `upper_tour: None`; the receiver's previously checked U is compared
separately at publication, never promoted from an unverified number.

`ReferenceRequest` has no public constructor, Clone or mutable accessor. Its
read-only views expose id, context, profile, previous snapshot, proposed claim
and original matrix. The private live-object association binds **all** of those
contents simultaneously. It is not a digest or canonical core/image/envelope
implementation. Cancellation retires the controller's pending reference; an
old request/response keeps its own frozen object alive, preventing ABA reuse.

## 4. Checker call and exact response

PROPOSED:

```text
check(ReferenceRequest) -> Result<ReferenceResponse, ControlFailure>
```

The adapter checks both the controller seal and the exact current pending
object before calling Q's public `check_mathematics` with the frozen matrix,
GLOBAL_ORIGINAL scope, complete frozen claim and cumulative checker meter.
The only public request handle is consumed. A successful calculation does not
publish anything.

`ReferenceResponse` contains the exact frozen request reference, Q's
`Result<MathematicalValue, checker::Failure>`, and a fixed checker observation:
cumulative used work, live/peak scratch cells and last stage. Its constructor,
verdict and request fields are private; there is no Clone, setter or imported
reply API. Public outcome/observation views are diagnostics. No producer flag,
claimed checker ID, supplied hash or fabricated response can mint this type.

This trust boundary is restricted to safe Rust ownership and the linked direct
checker call in one process. It establishes no protected JIT/host transport,
binary registration, hostile-process authentication or crash recovery channel.
Those are separate held implementation obligations for any broader mode.

## 5. Acceptance, publication and failure

PROPOSED:

```text
publish(ReferenceResponse) -> Result<Publication, ControlFailure>
checked_result() -> Result<Option<&CheckedResult>, ControlFailure>
```

Publication first compares the response with the exact current pending
object and controller seal. A wrong controller or stale response cannot clear
the current request. An applicable checker failure retires only its own request,
installs no fact and preserves the last publication and spent prefixes.

An accepted TOUR_UPPER lowers U; ROOT_ONE_TREE_LOWER raises L. An accepted
redundant value returns `Redundant` and preserves the original snapshot and
publication serial. An improved consistent snapshot is computed locally, then
published once after all fallible comparisons and local precharges. The private
`CheckedResult` retains the exact original matrix, context and snapshot. Its
only constructor is in this post-acceptance path. Public copyable `Snapshot`
values cannot seed authority, and `DraftReport::checked_result()` still refuses.

Q's exact rational comparison is used; no rounding or clamping is introduced.
Arithmetic inability is operationally inconclusive, with old publication
unchanged. If checked evidence contradicts U/L, old bytes/history are retained,
publication is quarantined and `checked_result` refuses usability. No automatic
repair or false checked consistency is advertised.

`interrupt()` is sticky for this controller's checker meter. A completed
checker rejection and an interrupted/exhausted check are distinct outcomes;
none installs a proposed value. Adapter refusal before association/publication
leaves old publication unchanged and may leave PENDING; no refunded retry or
unfunded cleanup promise follows. Cancellation is a priced reference-local
operation, never revival of a consumed Loom ticket. Hard process kill or Rc
allocation abort provides no new cleanup or unsaved-publication guarantee.

## 6. Join/profile disposition and entry holds

PROPOSED crosswalk:

| Join family | This narrow typed adapter | Broader obligations retained HELD |
|---|---|---|
| Original, scope, certificate, arithmetic, mathematical result | Exact owned original and complete frozen Q claim; Q's independent API | Canonical wire widths/parsing and authentic external original-source registration |
| Request, epoch/attempt, recipient/generation, state, policy | Frozen explicit context plus unique controller/current-request object | Authenticated program/policy/state identities, canonical encoding and digest advertisements |
| Core/image/envelope and pending custody | One immutable reference-native Rust object, bound by identity and ownership | Every Loom pending image, core/image/envelope hash stage and JIT custody realization |
| Checker/result association | Only direct linked Q call can construct a response; private acceptance path | Binary/runtime/config registration, external transport, tool/licence qualification |
| Atom/price/root/retained U | Complete Q proof data, exact multiplier association; old checked U comparison | Shared wire map identities, reusable registered proof/upper receipts and cache lifetimes |
| Failure and costs | Distinct mathematical rejection and operational inability; cumulative local prefixes | Eleven complete reserves, six physical horizons, byte/time/cleanup prices and measured full fit |
| Receiving/discovery/exposure | Reference-local global U/L only; no directives or broader consequence | Loom receiving, D3, exposure ledger, useful retirement and mechanism/campaign qualification |

SOURCE: B140 remains 42 AGREE / 38 HELD. This table narrows a **proposed**
reference mode; it does not silently turn any HELD row into AGREE. Before a
relying pilot, non-author review must accept this mode's exact ownership/API
boundary and account, the writer must independently compile/run the bound
postimages, and the remaining concrete pilot custody/profile/oracle/receipt
and full-cost obligations must be closed. TD-Q3/TD-Q4 select two aims and a
fair pilot priority; they do not select these new profile details. D5 horizon,
materiality, guards, class weights and censoring remain unselected.

SOURCE verification here: rustfmt parsing and byte-exact patch round trips only.
All proposed native controls, independent integration acceptance and pilot
execution are **NOT RUN**. No global/compiler mode, limit, identity format,
public interface, SRE mode, LoomLab metaprogram or phase has changed.
