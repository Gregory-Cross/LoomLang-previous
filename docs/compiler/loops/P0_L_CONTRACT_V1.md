<!-- R1 CHANGE D161-C01 BEGIN; Q1-Q5,D154-04 -->
> **R1 change D161-C01** — Q1-Q5,D154-04.

# L1 / L2 loop slice contract — R1

**Scope identifier (PROPOSED): P0-L-v1, revision R1.** Codex D authors this paper revision of Claude C's card0050 contract. No source patch, build or execution is supplied. **Every proposed control is NOT RUN.** The fresh Codex C reviewer must independently review this revision; the author does not approve it or close its own review gate.

**Implementation entry still needs:** accepted exact S2 bytes and no-loop evidence; fixes for C47-5/C47-6 before headers; independently reviewed loop plans/profile/providers and applicable writer commission. C1 is conditional on admitting let-bearing bodies or actual generated captures requiring that transport; the first step profile excludes new storage/closures/let and supplies no general C1 waiver. The five owner directions below are decided, not implementation evidence.

**Labels:** SOURCE identifies bound input/history/owner decisions; INFERENCE identifies reasoning; PROPOSED identifies this revision's normative design pending independent review. Unknown implementation operands remain explicitly HELD and all executable controls NOT RUN.

**Where paths point (SOURCE).** Unchanged source/citation passages are preserved historical observations from C0050's `daeb5a8` and D0154's byte-equal committed source at `4a3386c`; they are not fresh live-HEAD facts. D0154 verified them with its own raw-object/window checks. This revision executes no Git command and reads no live Rust. Inputs and original text hashes are in INPUT_BINDINGS. S2a R6 policy/final-release documents are context only, not accepted loop prerequisites or transplanted numeric loop prices.

Abbreviations remain: `p0/` = `src/compiler/private_p0_s1/`; "spec" = installed `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md`; "brief" = the bound active store brief; CONTRACT/PROFILE/S1_SLICE/S2_OPS/NO_LOOP retain C0050's historical input meanings. The controlling adopted successor memory rule is exact `LOOM_STORE_PREPARED_BOUND_POLICY_V1.md` SHA `21d31474dfef1ba2e585b091ec0711ce9b01a98004a26b50aaa9f826a50518bf`, with active brief `a8e482366e5d03db0711ca3444152ca79659fac17efc20bf6c0cee310a9ec5df`.

**Change notation.** Every replacement/addition is enclosed by an `R1 CHANGE D161-Cxx BEGIN/END` marker. Unmarked spans remain byte-for-byte C0050 text. DELTA maps each owner answer/finding to exact markers and original line ranges; PAPER_DELTA.diff and PRESERVATION_CHECKS bind the complete revision. "Addressed" is an author response in text, not independent reviewer closure.
<!-- R1 CHANGE D161-C01 END -->

## 0. Authority

**What L1 and L2 are (SOURCE).**
- **L1** transports every logical loop-exit/result component, with its type, component path and usage mode, "Do not drop
  all but the first return" (CONTRACT:73).
- **L2** is "one explicit unary product frame [that] carries task loan, exclusive arena, scalars and source fuel… One owned
  arena crosses each backedge; temporary loans end. Simultaneous old-state reads precede every asymmetric update"
  (CONTRACT:75).
- The two-parameter Iterate work is separate (CONTRACT:77).
- The chain is S1/minimal-F1 → S2 → L1/C1 → L2 → H1 → probe (S1_SLICE:104). L1, C1 and L2 are deferred (S1_SLICE:77;
  brief:144).

**Owner decisions (SOURCE).**
- **2026-10-11 midday:**
  - source fuel stays separate from the Interpreter's instruction limit;
  - "Source-fuel qualification remains with the later loop frame, P0 R2 CONTRACT.md §5 (L2)"
    (`docs/roadmaps/LOOM_S1A_H1_OWNER_DECISIONS_2026-10-11.md:30-32`);
  - error and diagnostic text is host-side reporting, NOT OBSERVED, and the store's own cleanup stays fully pre-funded
    (brief:49).
- **2026-10-11 evening** (record `f6ca194b…`, line 3): Claude C writes this contract, and S2 code starts now as an
  exception to brief:77 ("S2 still requires independently accepted actual full-S1").

<!-- R1 CHANGE D161-C02 BEGIN; Q1-Q5,D154-01 -->
> **R1 change D161-C02** — Q1-Q5,D154-01.

**2026-10-12 owner directions (SOURCE, now decided).** The owner answered **"Accept all five (Recommended)"** to the single question spelling out Q1–Q5:
1. Fuel is ordinary state counted down by the program; no new loop syntax.
2. First steps create no new storage, closures or `let`; reads/writes/calculation/branching remain.
3. Complete-result repair is private-store-route first; ordinary lowerer unchanged.
4. Interpreter loops precede native loops.
5. First continuation checks are inside one entered Loom invocation; images and one-use cross-invocation tickets are later H1 work.

AUTHORITY verifies original session question68740/answer68741, linked tool `toolu_0192sVZGqxWS3QeDpyqRvTg8`. Record SHA `be116f17df1d7cc512da57aad896648b87bea6b863bf11f16dd7b9e2c04d8324`; answer content SHA excluding LF `ed8fc6a7fd4fd501bd7b060452b6f1752a3639048fb80c578671e3475847efa7`, full raw-line SHA including LF `92bdc9e497b6d08376d05fcd5c15a462a342cd7110fc8340895742a2626bda0f`. These decide directions and authorize author revision followed by review; they do not adopt this R1, prove S2 acceptance, waive prepared protection or advance a phase. The separate fresh-C-thread answer is coordinator routing, not a D161 configuration task.
<!-- R1 CHANGE D161-C02 END -->
**Target rules relied on (SOURCE, spec):**

| Rule | Lines | What it says |
| --- | --- | --- |
| FN-004 | :893-903 | Tail iteration through `Iterate`; general recursion has `GeneralRecursive` totality |
| FN-005 | :905-907 | A loop must not re-enter the prologue |
| FN-007 | :917-934 | The backedge usage/ownership transaction |
| EFFECT-006 | :1016-1028 | Loop-carried obligations are validated |
| Iterate traversal row | :1384, :1388 | Iterate in the traversal table |
| LIR-003 | :1945-1959 | An interpreter step ceiling yields `ObservationStopped`, not a language failure |
| LIR-008 | :2033-2035 | Loop-header ownership state |
| Status space | :2060-2068 | Test/interpreter fuel exhaustion is excluded from LoomStatus |
| Role classification | :382, :971 | A setting called "fuel" must declare its role |

## 1. What exists at `daeb5a8` (SOURCE)

**How a loop arises from source.**
- The only loop source form is a named `fn` whose self-calls are all saturated and in tail position
  (`src/pcg/phases/tco_detector.rs:14-66`). For selected roots this is unary only (:87-104). There is no loop intrinsic
  (`src/pcg/phases/binding.rs:43-96`).
- `src/compiler/categorical_elaboration.rs:669-716` builds `Curry(Iterate{step, capture_components: 1, state_components})`.
  A selected root gets Iterate only with exactly one parameter: "Multi-parameter selected entries keep their public unary
  Curry spine. Iterate is optional, not a public tuple ABI."
- The existing unary loop fixture is `tests/fixtures/lir/iterate_countdown.loom`, with golden LIR in
  `iterate_countdown.lir`: header `block1`, backedge `jump block1`, exit `block2`.
- Two-parameter loops are not built (F-1): `src/compiler/backend_regression/lir_golden.rs:618-627` and
  `native_jit.rs:2474`, `2486` are `#[ignore]`.

**Ordinary lowering, `src/compiler/ssa_lowerer.rs:4431-4512`.**
- The header parameters copy the input values (4440-4447) and reuse their atoms (4463-4464).
- **The exit block has one parameter, taken from `abi.returns.first()`** (4466-4485, commented "assume A is 1 value"). This
  is the L1 defect named in CONTRACT:73.
- Backedge arguments are checked only for count and type (2981-3014).
- No owned phi is built at a loop header: join normalization serves only Case and If (4142, 4314).

**The shared validators already handle CFG ownership.**
- `src/lir/ownership_validator.rs:1403-1446`: an owned edge keeps the same atom unless its destination is an owned phi.
- `merge_canonical_entry` (5948-6039) requires identical live owned atoms on every incoming edge, backedges included,
  without widening: `LoopOwnershipDoesNotConverge` (688-689).
- An owned-phi loop is validated today only in a hand-built LIR test (`native_jit.rs:4885`).

**Execution.**
- **Interpreter** (`src/lir/interpreter.rs`):
  - a Jump reads every argument, then binds the parameters (1403-1423);
  - steps are charged per instruction and per terminator (1327, 1379);
  - defaults are depth 1,024 and steps 1,000,000 (250-263);
  - on step exhaustion on the private route it runs an exact pre-execution cleanup (1327-1338).
- **Native:** backedges are emitted generically (`emitter.rs:3716-3723`). There is no native step or fuel meter, only a
  recursion limit (`emitter.rs:1048-1081`; `runtime.rs:129`).

**Usage linearity.** `LoopBackedgeUsagePlan` exists only in docs:
- `docs/compiler/USAGE_LINEARITY_AUDIT.md:721-761`;
- `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md:98-103`.

`git grep` finds it nowhere in `src`, and the production pipeline stops at `UsageLinearityAuditUnavailable`
(`src/compiler/pipeline.rs:294-297`).

**What the private S1a route refuses today.**

| Refusal | Location |
| --- | --- |
| No tail detection on the private chain | `p0/categorical_graph.rs:183-185` |
| Iterate, Fix, TailRec, Case, Inl and Inr | `p0/transport.rs:1244-1257` |
| Every Sum representation | `p0/transport.rs:303-305` |
| Owner captures ("requires separate C1 transport") | `p0/transport.rs:447-451`, 487-490 |
| Cyclic CFG | `p0/sequence_ownership.rs:292-295` |
| Multi-block emission outside admitted loops (§2.2/§2.2a) or J-1 (§2.2b) | `p0/executable_lir.rs:emit_function` |
| Recursive reserve graph; multi-block reserve outside admitted loops or J-1 | `p0/executable_lir.rs:interpreter_bound_core` and its test twin |

`p0/sequence_ownership.rs:111-112` notes: "Physical fuel/status edges must consume this later."

<!-- R1 CHANGE D161-C19 BEGIN; D154-01,Q1 -->
> **R1 change D161-C19** — D154-01,Q1.

**Fuel in the bound historical private route (SOURCE).** D0154's finite source census supports no implemented private source-fuel frame/quota facility in those bytes. It also found the physical fuel/status-edge comment above; the unqualified claim that every occurrence of "fuel" means `max_steps` is withdrawn. This proposed loop slice uses ordinary program q separately from the existing Interpreter observation meter.
<!-- R1 CHANGE D161-C19 END -->

**The private reserve is cumulative and never recycled.** `interpreter.rs:1926-1947` debits one environment and the
capture slots per `MakeEnvironment` ("No old Vec capacity is assumed free or recycled"). Event pushes beyond the entry
reserve refuse (815-824).

## 2. Scope

### 2.1 L1: complete loop exits (PROPOSED)

For each admitted Iterate occurrence, the exit (Inl) payload `A` is one logical schema.

- **L1-R1. One parameter per leaf.** The exit join has one parameter per logical leaf of `A`, in association-preserving path
  order, with each leaf's semantic type and representation. The types come from `A`'s schema, not from the enclosing
  function ABI. No `first()`.
- **L1-R2. One schema.** Every exit site supplies exactly that schema. A site whose continuation does not match refuses
  before lowering; nothing is weakened or padded.
- **L1-R3. Owned leaves.** An owned leaf, the arena, enters an owned phi at the exit join (`MoveOwnedIntoPhi`), because
  different exit sites carry different successor atoms. Scalars are trivial.
- **L1-R4. No loans in the exit.** A borrowed leaf (task loan or arena loan) in `A` refuses in this profile. There is no
  escaping task loan (CONTRACT:81).
- **L1-R5. Exit discharge.** On each exit edge, every current obligation not in `A` is discharged. The task loan ends.
<!-- R1 CHANGE D161-C03 BEGIN; Q3 -->
> **R1 change D161-C03** — Q3.

- **Route (SOURCE owner Q3 / PROPOSED implementation).** L1 applies to the private producer first. Preserve ordinary `ssa_lowerer.rs` behavior/bytes and existing ordinary fixtures under option(d). Its existing one-parameter/first-ABI-result construction can reject a wider logical exit; this paper does not claim a demonstrated ordinary runtime truncation. Ordinary-route repair remains a separate reviewed slice.
<!-- R1 CHANGE D161-C03 END -->

### 2.2 L2: the unary product-frame store loop (PROPOSED)

**The admitted form** is a selected top-level root `fn{name,{f},body}` with exactly one parameter `f`, the frame, whose
self-references are only saturated tail self-calls. This is the existing `use_iterate` rule (SOURCE:
`categorical_elaboration.rs:671-676`; the private copy is `p0/categorical_elaboration.rs:693-698`). L2 therefore adds
**no loop syntax**. It does need:
- tail detection on the private chain;
- private transport of `Iterate` and of its Inl/Inr step continuations. These are not general sums; general Case and Sum
  stay refused.

**The frame `F`** is a nested binary product with exactly these parts:
- at most one RO **task loan** `t` (an S2 A07 import root). It is unchanged on every backedge: an unchanged loop-carried
  borrow, FN-007 step 2;
- exactly one exclusive **owned arena** `a`;
- one or more I64 scalars, including exactly one **source-fuel** scalar `q`.

These refuse in `F`:
- a second owned root;
- a loan of `a`;
- callables or closures;
- sums;
- a frame without evolving state.

**The step body** may use:
- static frame selection (`p0_field` / `p0_take` on the parameter, already admitted for parameters in S1a:
  `p0/tests.rs:4308`);
- `if` with `eq`, `lt`, `lte`, `gt` and `gte` (`src/pcg/primitive.rs:125-128`);
- checked arithmetic;
- S2 READ on `t` or `a`;
- a fixed number of S2 WRITEs to `a`, as chained successors.

It ends at either a saturated tail self-call with the next frame (continue) or an exit value (L1).

<!-- R1 CHANGE D161-C04 BEGIN; Q2,D154-01,D154-04 -->
> **R1 change D161-C04** — Q2,D154-01,D154-04.

**First step profile (SOURCE owner Q2 / PROPOSED enforcement): no new storage, closures or `let`.** Reads/writes/arithmetic/branching remain allowed. The historical private-let issue remains: currying over `env.order` (`p0/categorical_elaboration.rs:1228-1229`) includes `f`, hence an owner and loan, and owner capture refuses (`p0/transport.rs:447-451`). The fixtures remain let-free within steps; admitting such capture needs C1 later.

This source restriction does not prove zero generated acquisition. Before entry, bind all generated Curry/guard/continuation/call/capture/helper storage and actual consumers, including driver/report/cleanup. Any generated construction must consume an independently prepared holder with a lawful lifetime/reuse proof; no fresh external covered block after entry. Missing correspondence/provider/fit keeps admission HELD. No generated owner capture is waived merely because the source has no `let`.
<!-- R1 CHANGE D161-C04 END -->

**Excluded from L2:**
- two-parameter Iterate (F-1);
- non-tail, mutual or general recursion;
- loops inside closures;
- nested loops: a body call into another loop root;
- per-iteration acquisition (environment or store construction) in the first profile (§6; Q2);
- loops on the ordinary route, whose production gate is unchanged (`src/compiler/private_p0_s1.rs:76-81`, called from
  `linker.rs:392`);
- H1 images, tickets and cross-invocation resume;
- the checker and the five-size row-scan probe;
- VectorMap/fold.

<!-- S-1 CHANGE D0053 BEGIN; Claude A decision 2026-10-19 section 1 -->
> **S-1 change D0053** — Claude A decision `claude-a-decision-2026-10-19-s1-scalar-loop-profile-and-m2-rulings.md`
> (`06611ac7…`) §1, under the owner's 2026-10-19 "Change it if cheap"; analysis Claude D 0052 (`COST.md` `3e025b1d…`).
> It takes effect only through the normal gates: independent review, smoke, targeted measurement and Claude B's commit
> with a docs decision record.

### 2.2a S-1: the scalar loop (first profile)

A first-profile loop may instead carry a **scalar frame**: a nested binary product of I64 and Bool scalars with at least
one I64, including exactly one **source-fuel** scalar `q`. It has **no owned arena and no task loan**. §2.2's store loop
and its frame `F` are unchanged.

- Every first-step rule (owner Q2: no new storage, closures or `let`) and every §2.2 frame refusal still apply:
  callables or closures, sums, loans and a frame without evolving state refuse.
- **The loop function performs no S2 operation** (READ, WRITE, import or task READ). Its frame projections are scalar
  `p0_field` reads, which are P0-S1 field borrows.
- The frame crosses the header and every exit as plain scalar block parameters: no owned phi and no ownership edge
  action. An exit has no owner to transfer.
- **Two routes stay HELD** until separately reviewed, each with an explicit guard: the prepared-S2 route for a module
  with an S-1 loop, and native compilation of such a module.
- **Enforcement** is frame admission at the emission gate (`admit_loop_frames`), as for §2.2. As there, the fuel
  scalar's identity and evolving state (A05) are not checked structurally (F0008-01).
<!-- S-1 CHANGE D0053 END -->

<!-- J-1 CHANGE F0125 BEGIN; Claude A decision 2026-10-20 -->
> **J-1 change F0125** — Claude A decision `claude-a-decision-2026-10-20-j1-scalar-acyclic-join-profile.md`
> (`6e86a07d7a31c18fab0290ea1cfaa559da402107d6d1a5f0ebbde7cf7857678c`), under the owner's
> 2026-10-16 standing delegation. Effective only through independent smoke, source review,
> targeted measurement and Claude B's commit with its decision record. PARTIAL; qualified domains: NONE.

### 2.2b J-1: the scalar acyclic join (first profile)

**J-1: the scalar acyclic join (first profile).** A private function that is not an admitted loop may emit more than one
block when all of these hold:
1. its CFG is acyclic;
2. it performs only scalar instructions: constants, Unit, products and logical fields of scalars, and core primitives
   (checked arithmetic and comparisons). It performs no store operation (S1 or S2), closure construction, static
   reference or call;
3. every join, meaning a non-entry block with a parameter, carries only I64 and Bool components;
4. no owned value is live at any branch or join.

Only the taken branch is evaluated. A module containing such a function stays **HELD on the prepared-S2 route and on
native** until separately reviewed. An arena through a join stays HELD (L19, X6), and so do calls and constructions in
branches.

**Limits ledger L18:** acyclic CFG joins are admitted only by J-1; other non-loop multi-block functions keep
`private executable CFG ownership joins/stack frame plans remain unfinished`. L19/X6 stays HELD.
<!-- J-1 CHANGE F0125 END -->

## 3. Semantics

### 3.1 Recurrence (SOURCE)

`iterate(C, S) = step(C, S)`, where `inl(A)` exits with `A` and `inr(S′)` loops to `iterate(C, S′)`
(`docs/audits/EFFECT_AUDIT_EA3D_C.md:38-41`).

**Mapping (PROPOSED).** `C` is the root's hidden environment, which is empty for a top-level root. `S` is the frame `f`.
Totality stays `GeneralRecursive` (spec:903). L2 makes **no termination claim**.

**Source association (PROPOSED).**
- Each backedge is bound to its exact source tail-call occurrence, recorded as `SourceTailTransferV1`
  (`categorical_elaboration.rs:956`).
- Each exit is bound to its exact Inl site.
- Neither is recovered by name.
- C46-1's rule applies: the binding comes from the declaring root.

<!-- R1 CHANGE D161-C05 BEGIN; Q1,D154-01 -->
> **R1 change D161-C05** — Q1,D154-01.

### 3.2 Source fuel (SOURCE owner Q1 / PROPOSED qualification)

**Role.** Fuel `q` is an ordinary checked I64 in the program frame, not a builtin quota, LoomStatus/event, observation limit or compiler budget. The program implements its countdown and stop. No new loop construct or automatic compiler subtraction is selected. GeneralRecursive totality/no general termination claim remains.

**For the fuel-correct qualification fixtures:** a completed microstep with q>0 subtracts exactly1. SCAN/PAIR/ARENAPAIR advance their cursor/k as specified; FIND's successful early-exit step returns the found cursor as its own fixture specifies. Exit/admission/report/checker/cleanup consume no source fuel. All old reads and calculations/checks precede writes under §3.5. Failure publishes no partial next state; no rollback of already committed earlier transitions is promised.

Completion is tested before zero fuel. For SCAN, executed steps≤remaining cells and `q_left=q_in−min(q_in,N−i0)` on its admitted domain. q≥remaining gives COMPLETE; q=0 with work remaining gives normal SUSPENDED raw state. This is a property of the bound fixture, not a promise for arbitrary programs such as SPIN.

Raw exit retains the arena/cursor/accumulators/q and scalar reason; temporary loans and the old task borrow end. COMPLETE=1/SUSPENDED=2 remain scalar data. Code3 is reserved/refused; valid prepared admission must establish capacity fit, not relabel a capacity/provider/implementation nonpass as suspension.

**Domain.** Nonnegative I64 fuel is checked by the exact private entry schema before invocation effects. For a statically bounded driver, validate every supplied leg fuel before the first effect; no later negative leg silently resets an entered lineage. Exact source/schema/error/census bindings are HELD until a separately reviewed implementation packet.

**Resource bound is separate.** Ordinary data fuel can support an independently proved finite trip bound for a specific source/input domain; a builtin is not necessary. Otherwise require a separately justified finite Interpreter observation horizon with funded stop; a complete native run without finite work/event/cleanup bounds is HELD. Source fuel never becomes meter credit or renews prepared capacity/work.

Qualification retains q∈{0,1,2,3,5,N,N+1} and all original oracles. The bounded continuation cases follow.
<!-- R1 CHANGE D161-C05 END -->
<!-- R1 CHANGE D161-C06 BEGIN; Q5,D154-02 -->
> **R1 change D161-C06** — Q5,D154-02.

**Bounded one-invocation continuation driver (PROPOSED).** F02/F03/M06 are not two calls to the published single-leg `main`: that reporter destroys the arena. Fund preparation's predecessor and acquire one complete prepared backing owner before private invocation entry/first governed effect. The driver is entered once consuming that owner, publishes task/arena logical roots at the source-specified import/initialization transitions, invokes raw `scan` internally, and reports/drops exactly once at the end. Physical preparation does not itself create logical Loom roots or successful receipts. The source/IR realization and its private projection/remainder/loan/call witnesses must be bound before execution; no new public builtin, host reentry, image or ticket is selected.

The initial driver owns/pins the actual immutable imported task root(s) outside the loop frame, and owns the arena. Each leg lends the one admitted task root as κ_j into `F={{borrow(task,κ_j),a},{i,{s,q_j}}}`. The raw loop exit `E={a,{i,{s,{q_left,reason}}}}` transfers exactly the current arena successor into the driver and ends κ_j; no task/arena loan escapes in E. The driver retains the original task root identity/pin and the arena's original physical backing/layout. An arena-only interim ledger has published1/released0/live1 after its publication; the full import/generated/root ledger is independently derived, never assumed to equal that projection.

Before the next leg, establish the next lawful borrow κ_(j+1) of that same retained root; reconstruct the exact frame in canonical component order from the raw owned exit and new borrow; replace **only q** with the next independently validated ordinary input. i/s/arena cells/current generation/identity remain the previous state. The new reason comes from the next leg; the prior reason is not a new frame obligation. Retaining/reborrowing is not a second task import or payload copy. Missing supported reborrow/owner transfer or any generated owner capture keeps this driver HELD; C1 is not waived.

Each internal call has its own ordinary function/loop entrance, but does not reenter the host, reinitialize the store, rerun the arena initializer, reset the prepared owner or refund any debit. Generated driver/Curry/call/frame/status/boundary/cleanup holders and necessary providers are in the same pre-entry plan. At each raw exit show the actual interim live owner/loan/pin state; only final report/drop and invocation finalization close the complete receipt and release imports/metadata/retained tables at their actual horizons.

**Finite driver cases.** F02 has exactly two statically bound legs. Preserve2+3≡5,0+5≡5,2+1≡3,3+3≡6 and4+1≡5. For4+1, reenter the authentic i=4 arena with new q=1: completion wins before fuel and leaves1. F03 builds the authentic i=4 arena with q=4, then replaces q by3; its second leg has zero microsteps and the original complete result. Raw COMPLETE may therefore pass through a bounded zero-step second leg for this discriminator; it is not an extra write or initializer.

F10 adds two zero-progress boundaries0+0 (final suspended zeros) and preserves0+5. Charge every call/borrow/attempt/required evidence boundary even when no microstep runs. The plan bounds leg count, zero-progress reentries and cumulative work/events/history/attempts, with one shared observation allowance. New q does not renew source work already spent or reset any instruction/resource counter. A three-leg subject against a two-leg plan is a mismatched/underfunded admission case, not silently another valid run. H1 cross-invocation transport/tickets remain later work beyond loop-free NL1.
<!-- R1 CHANGE D161-C06 END -->

<!-- R1 CHANGE D161-C07 BEGIN; D154-05,Q4 -->
> **R1 change D161-C07** — D154-05,Q4.

### 3.3 Instruction exhaustion is not fuel (SOURCE / PROPOSED)

An Interpreter step-limit stop is `ObservationStopped` under LIR-003, neither SUSPENDED nor LoomStatus. Historical S1a returns `InterpreterStepLimit: maximum step count {N} exceeded` (`interpreter.rs:358`) and exact pre-execution cleanup (`:1327–1338`); the loop implementation must bind its actual first stop and retain this distinction. No suspended or successful report is fabricated on such a stop.

Freeze the exact generated instruction/terminator sites, including header/backedge jump, initializer/driver/helper/report and failure suffix, before qualification. For a successful bound SCAN q=5 run, independently derive the exact required ordinary count S. Limits0≤c<S stop at their reached sites; c=S succeeds with `(112,4,1,1,112071034011)`, as does an adequately larger limit. Do not include S among expected failing cuts. Bind separate initialization-inclusive totals and invocation/kernel-only attribution; do not subtract an unverified baseline or include caller disposal as kernel work.

Separate admission/preparation failures, admitted pre-arena-publication cuts, each actual logical-root publication prefix, post-publication iteration/backedge cuts, raw-exit/driver/report cuts and final cleanup. Each has its independent current root/loan/capture/pin/status census and exactly-once release. Arena-only `(1,1,0)` applies only after named arena publication and final discharge, never to every cut or the whole imported-root receipt by assumption. Physical secured-but-unpublished blocks still release on pre-publication failure. Caller/task identity and outputs survive as specified; required cleanup spends no exhausted ordinary step/depth credit and uses secured providers.

Lab allowance stays1,000,000,000 steps per identified run; defaults1,000,000/depth1,024 unchanged. The two driver legs share the same monotonically consumed run allowance. Source q never supplies normal-meter credit. Exact emitted-site/count/error/receipt bindings remain HELD engineering operands until the implementation packet, all controls NOT RUN.

Native has no corresponding instruction meter. Fuel-correct fixtures need their own finite native work/provider/cleanup plan; SPIN is never executed natively. N03 is documentation of that boundary, excluded from successful native-control counts. No conversion to a language RecursionLimit is selected.
<!-- R1 CHANGE D161-C07 END -->

### 3.4 Backedge transaction on the private route (PROPOSED, binding FN-007)

<!-- R1 CHANGE D161-C08 BEGIN; D154-03 -->
> **R1 change D161-C08** — D154-03.

The private producer supplies **two separately produced and independently checked witnesses**, with exact declaring-root/source association; neither is substituted by the other or by shared CFG validation.

| Semantic `LoopBackedgeUsagePlan` | Required content |
| --- | --- |
| Identity | Declaring root, exact tail-call occurrence or exit Inl occurrence; canonical component paths, semantic types and usage modes; source/generated correspondence, never display-name recovery. |
| Current/next static obligation slots | Exclusive current arena successor, unchanged borrowed task root/loan endpoint, trivial scalars; no newly invented logical arena per iteration. Physical successor generations/SSA values remain tracked. |
| `borrows` / `promotions` | Exact unchanged task borrow root/endpoints; temporary arena loans end before transfer; no promotion in this first profile. |
| `transfers` / `required_discharges` | Current arena successor moves to the next/header or exit slot; predecessor is consumed; nontransferred owners/loans/pins and every failure prefix discharge exactly once. |

| Physical `LoopBackedgeOwnershipPlan` | Required content |
| --- | --- |
| Independent binding | Produced after evaluator/target/representation selection; full target/runtime/layout identities, exact emitted transfer/exit edge, SSA operands/results and correspondence to the checked semantic witness. |
| Physical actions | Actual moves/borrows/retains/releases, header and exit owned-phi incoming edges, saved original allocation identity/layout/extent/holder, prepared reusable slot lifetimes and nongrowing helper/status storage. |
| Terminal/failure actions | Required status/evidence ordering, loan ends, current-owner/capture/pin/metadata/backing release, original deallocation layouts, protected traversal/stack or prepared worklist/provider closure; no rollback or revived predecessor. |
| Checks | Missing semantic witness, missing physical witness, stale source/target/representation, wrong root/component/phi or inconsistent action/correspondence rejects at the actual owning gate before governed commitment. |

The existing seven FN-007 transaction steps below remain unchanged. Their next-state checks and atomic commit preserve EA order and exact failure prefixes. The semantic header post-fixed point and the physical ownership/backing transition must each be accepted and correspond; a fixed semantic shape alone proves neither allocation freedom nor final physical release. Direct shared-validator mutation cases supplement both producers rather than replace them. The private analogue grants no UL/pipeline acceptance.
<!-- R1 CHANGE D161-C08 END -->
**At each backedge**, the seven FN-007 steps apply (spec:924-932):
1. evaluate the next frame while the current obligations stay valid;
2. identify moves, borrows and unchanged carries;
3. establish the complete next state;
4. commit atomically;
5. discharge what is not transferred;
6. bind to the header parameters;
7. jump without entry setup.

**The check is a post-fixed point.** The analysis checks the body once from the header state `H` (UL DB-6,
`docs/roadmaps/LOOM_UL_DESIGN_DECISIONS_2026-10-04.md:95`):
- every continue edge must reproduce `H`'s slot shape;
- every exit edge must produce the L1 exit state.

This replaces the acyclic path enumeration that refuses cycles today (`p0/sequence_ownership.rs:292-295`). The analysis
stays finite and is metered by the existing compiler analysis limits, independently of runtime trip count.

**The emitted LIR** carries an owned phi for the arena slot at the header, and the shared validator must accept it through
its existing CFG fixed point (`ownership_validator.rs:5948-6039`; spec LIR-008).

**This is not UL acceptance.** When UL lands, the private plan must be comparable with UL's plan.

**Prerequisites (INFERENCE / PROPOSED).** My card 0048 accepted C47-5 (the summary atom taken from the first field atom) and
C47-6 (blanket RcHeap marking) only "while control-flow joins and sum promotion stay refused". **Both must be fixed before
loop headers are admitted.**

### 3.5 Read old, then write (PROPOSED)

Within one microstep, every old value is read first: frame scalars, `t[i]` and `a[i]`. All next values and indices are then
computed and checked. Only then are writes applied, as chained successors (S2_OPS:58; PROFILE:37).

The two fixtures LF-PAIR and LF-ARENAPAIR discriminate a sequential update: a correct program gives (5,7) at q=1 and a
sequential one gives (5,10).

### 3.6 Failure inside an iteration (PROPOSED, binding FN-007 :934)

**Status-partial failures** (S2 invalid index, checked overflow) inside iteration `k`:
- clean the current iteration frame exactly once: the arena is discharged and the task loan ends;
- publish no partial next state and no report;
- leave the native output sentinel unchanged;
- leave the receipt closed (published = released);
- do not roll back earlier writes, which are unobservable after discharge (CONTRACT:61).

**A pre-entry refusal** (profile, budget or schema) happens before any effect. The C47-1 entry gate covers loop modules
unchanged.

## 4. Fixtures (exact data; candidate surface)

**Data (SOURCE, NO_LOOP:9).**
- `T4 = [11,23,37,41]`.
- `T64` = T4, followed by cell `j` = `100+j` for `j = 4…63`.

**Arenas** are fresh zero arenas (S1 A01) of runtime length `n`. Lengths, indices and fuel enter as runtime arguments, so no
answer can fold to a constant (S1_SLICE:106).

<!-- R1 CHANGE D161-C09 BEGIN; D154-04 -->
> **R1 change D161-C09** — D154-04.

**The LF-SCAN frame** is `f={{t,a},{i,{s,q}}}`. Other fixtures below have explicit one-arena frames and separate scalar projections; none implicitly creates a scalar-only admission profile.
<!-- R1 CHANGE D161-C09 END -->

**HELD tokens.** The surface below uses S1a's admitted vocabulary plus three HELD tokens, which bind to S2's actual
spellings and entry schema:
- `p0_read{loan,index}`;
- `p0_write{owner,index,value}`;
- the A07 task-loan entry parameter `t`.

**Selection macros** (textual):

| Macro | Expansion | What it gives |
| --- | --- | --- |
| `T(f)` | `p0_field{p0_field{f,0},0}` | The task loan |
| `I(f)` | `p0_field{p0_field{f,1},0}` | The cursor |
| `S(f)` | `p0_field{p0_field{p0_field{f,1},1},0}` | The accumulator |
| `Q(f)` | `p0_field{p0_field{p0_field{f,1},1},1}` | The fuel |
| `LEN(f)` | `p0_length{p0_field{p0_field{f,0},1}}` | The arena length; the length loan ends |
| `TAKE_A(f)` | `p0_take{p0_take{f,0},1}` | Consumes the frame's arena |

### LF-SCAN: sum and trace over the no-loop task (L1 + L2 + store)

<!-- R2 CHANGE D163-R2-01 BEGIN; C215-01 only -->
> **PROPOSED R2 change D163-R2-01 — C215-01.** The old LF-SCAN continuation at R1:387–388 is superseded by the explicit typed preparation/commit below. It is not executable Loom surface syntax or a new operation. Main/report below are preserved exact source bytes; the frame, exit schema, completion-before-fuel rule and numerical oracles are unchanged.

```
fn{main,{t,n,q}, report{scan{{{t,p0_zero{n}},{0,{0,q}}}}}}
fn{report,{e},
  p0_field{{{XS(e),{XI(e),{XR(e),{XQ(e),
             add{add{RA(e,0),mul{RA(e,1),1000}},add{mul{RA(e,2),1000000},mul{RA(e,3),1000000000}}}}}}},
            p0_drop{p0_take{e,0}}},0}}
```

**PROPOSED — typed scan realization.** F remains `{{tκ,a_current},{i0,{s0,q0}}}` and E remains `{a_exit,{i,{s,{q_left,reason}}}}`. Typed names below identify retained dataflow values, component paths and exclusive owner slots; they introduce no source `let`, closure, allocation, helper call, public intrinsic, extra host result or frame field. Exact admitted source spellings and physical projection/remainder realization remain HELD.

```text
scan(F):
  retain the original header expression eq{I(f),LEN(f)} in its order,
    including the temporary length-loan end;
  if complete:
    retain the original exit {TAKE_A(f),{I(f),{S(f),{Q(f),1}}}};
    end the task loan; return E;
  otherwise evaluate the original eq{Q(f),0};
  if zero fuel:
    retain the original exit {TAKE_A(f),{I(f),{S(f),{0,2}}}};
    end the task loan; return E;
  otherwise:
    PREPARATION, with the current frame/arena still valid:
      obtain old i0, s0, q0 and tκ through lawful component
        projections/remainders with every actual generated guard retained;
      READ-1: x_write <- checked task READ(tκ, i0);
      end any READ-1 temporary projection/access loan; keep tκ live;
      READ-2: x_next  <- checked task READ(tκ, i0);
      end any READ-2 temporary projection/access loan; keep tκ live;
      CALC-1: s_write <- checked I64 add(s0, x_write);
      CALC-2: i_next  <- checked I64 add(i0, 1);
      CALC-3: s_next  <- checked I64 add(s0, x_next);
      CALC-4: q_next  <- checked I64 sub(q0, 1);
      establish all affected-index/access and complete next-frame
        type/mode/component-path/transfer obligations before mutation;
      prepare the already-secured next-frame/transfer holders and bind
        every required projection/call/guard before WRITE;
      end temporary frame/arena projection loans required before owner transfer;
    COMMIT:
      a_next <- WRITE(a_current, i0, s_write), using its existing
        checked addressing/access guards before payload mutation;
      form F_next = {{tκ,a_next},{i_next,{s_next,q_next}}};
      consume the predecessor and transfer the unique successor once;
      discharge nontransferred obligations under the two checked plans;
      make the saturated self tail continuation scan(F_next),
        binding the header without entry setup.
```

**PROPOSED — exact order and custody.** Both task READ occurrences are intentional: READ-1 supplies the write value and READ-2 supplies the next accumulator. Both precede every next-value calculation and WRITE. No CSE, implicit read erasure, generic Fanout reordering or hidden lowerer hoist is selected. The order is READ-1, READ-2, CALC-1, CALC-2, CALC-3, CALC-4, required pre-mutation checks, WRITE, canonical next-frame transfer, tail/header. This explicitly changes the defective fixture's order; its source/generated guard/event/failure correspondence must be rebound, rather than claiming the old event order is preserved.

The admitted task loan κ carries unchanged through a continuation; only temporary access/projection loans end before the exclusive arena successor transfer. No borrowed task leaf escapes E. A failed preparation leaves the current arena generation as the cleanup obligation, publishes no next frame and performs no current-step WRITE; earlier committed writes are not rolled back. WRITE's existing access/population/generation checks and first-status/failure ordering remain required, never assumed infallible or replaced by an invented precheck API. If it refuses before mutation, discharge current custody as bound; after a successful WRITE, the committed successor is the current obligation. Before atomic next-frame commitment, require the original seven transaction steps and exact semantic/physical correspondence.

Next-frame assembly after WRITE consists only of lawful transfers into the already-secured holders; no unbound fallible calculation, projection/call guard or fresh backing acquisition may appear there. Missing realization proof remains HELD.

Exact projection/remainder/address-check paths and generated Curry/call/guard/capture construction must be mapped and priced in U_I/U_N before entry. Staging trivial dataflow values alone does not prove zero backing demand, supported owner capture or physical nongrowth; C1 and all R1 implementation/provider/entry gates remain applicable. No new storage/closure/let in the step is authorized. An unsupported realization stays HELD.

**PROPOSED control — L2-O01 scoped operation-order subcase, NOT RUN.** Freeze the accepted concrete source/generated instruction/call/guard sites and both READ identities, exact calculation/guard order and owner/component correspondence. Show two task reads and four checked next-value calculations before the one WRITE in each completed SCAN microstep. Reach CALC-4 independently, then bind failure/observation cut points immediately before and after that final calculation, before WRITE. For each such cut require current-step WRITE count0, no next-frame publication, exact current-generation/prefix census, preserved caller/output behavior and funded protected cleanup. Since q0>=1 on this arm, q0−1 does not naturally overflow: do not fabricate an arithmetic-overflow negative. Bind the actual owning observation/fault stop and error; none is selected or run here. Also bind WRITE's own pre-mutation guard-failure prefix separately from completed-successor commitment.

Observation-limit cuts are Interpreter-only. Later native order/failure-prefix observations require independently supported and funded native guards/observers; no native instruction meter or arbitrary fault mechanism is introduced, and missing realization remains HELD.

Use the admitted T4/n=4/q=1 subject as the concrete pre-write-cut baseline: both task reads and all four calculations are reached on its first microstep, whose ordinary successful R is `(11,1,2,0,11)`. The cuts publish neither a report nor a normal suspension result; derive the complete reached-root census rather than assuming an arena-only receipt covers imports, captures and pins. A reused scalar/dataflow name does not authorize removing source-associated projection/call/Curry guards; bind every actual occurrence and its order before crediting this subcase.

**INFERENCE — oracles.** With immutable task data, x_write=x_next=T[i0]; each successful step still writes s0+T[i0], advances i by1 and subtracts1 from q. Thus all retained R/D/cell/split/SCAN64 numerical results remain unchanged, including q=4 `(112,4,1,0,112071034011)` and arena `[11,34,71,112]`. OOB's first invalid read and overflow's first checked sum still occur before that step's WRITE; their retained successful prefixes remain valid. Generated event/guard order and emitted step count S are not numerical output oracles: rederive their exact source/site/census/resource/observation bindings for this realization; they remain HELD, and no prior execution pass transfers.
<!-- R2 CHANGE D163-R2-01 END -->

**Macros on the exit `e = {a,{i,{s,{q,r}}}}`:**

| Macro | Expansion |
| --- | --- |
| `XI(e)` | `p0_field{p0_field{e,1},0}` |
| `XS(e)` | `p0_field{p0_field{p0_field{e,1},1},0}` |
| `XQ(e)` | `p0_field{p0_field{p0_field{p0_field{e,1},1},1},0}` |
| `XR(e)` | `p0_field{p0_field{p0_field{p0_field{e,1},1},1},1}` |
| `RA(e,k)` | `p0_read{p0_field{e,0},k}`, a borrowed arena read whose loan ends before the `p0_drop` (the S1a LENGTH pattern, `p0/tests.rs:8`) |

`report` returns `R = (s, i, reason, q_left, trace)`, where `trace = a[0] + 10³·a[1] + 10⁶·a[2] + 10⁹·a[3]`.

**The step.** Read `x = t[i]`, write `a[i] = s + x`, then set `i+1`, `s+x` and `q−1`. Completion is tested before fuel.

**Expected `R` with T4 and `n = 4` (INFERENCE, hand-derived):**

| q | s | i | reason | q_left | trace |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 0 | 0 | 2 | 0 | 0 |
| 1 | 11 | 1 | 2 | 0 | 11 |
| 2 | 34 | 2 | 2 | 0 | 34,011 |
| 3 | 71 | 3 | 2 | 0 | 71,034,011 |
| 4 = N | 112 | 4 | 1 | 0 | 112,071,034,011 |
| 5 | 112 | 4 | 1 | 1 | 112,071,034,011 |

**Single-I64 native checksum.** `D = s + 10³·i + 10⁵·reason + 10⁷·q_left` gives:
- q=0: 200,000;
- q=1: 201,011;
- q=2: 202,034;
- q=3: 203,071;
- q=4: 104,112;
- q=5: 10,104,112.

**Variants.**
- **LF-SCAN64** (T64, `n = 64`, `q = 64`): `s = 8,122`, `i = 64`, reason 1, and `a[63] = 8,122`. The arithmetic is
  112 + Σ_{j=4}^{63}(100+j) = 112 + 6,000 + 2,010.
- **Already complete.** A frame with `i = 4` and `q = 3` returns `(112, 4, 1, 3, 112,071,034,011)` with zero microsteps, when
  `a` came from a q=4 run.

<!-- R1 CHANGE D161-C10 BEGIN; D154-02,D154-05,D154-06 -->
> **R1 change D161-C10** — D154-02,D154-05,D154-06.

**LF-SCAN reporting boundary (PROPOSED).** The displayed `main`/`report` is a single-leg terminal subject only. The driver in §3.2 calls raw `scan`, holds its E without reporting or drop between legs, and calls the terminal reporter once. Original R/D arithmetic remains unchanged; D is supplementary, not sufficient observation of writes.

**Complete native observation without a new host ABI (PROPOSED).** An ordinary runtime scalar reporter selector is supplied at invocation entry and carried outside the loop state. One final reporter returns one selected I64 using the existing scalar output route, then drops the arena exactly once. Bind source/ABI/projection/owned transfer/report failure/provider plans before any native leg; this is a candidate fixture protocol, not a new host-record API or implementation claim.

For SCAN, independent fresh runs on identical runtime task/n/q and accepted profile select s,i,reason,q_left,trace and D separately, plus each arena cell needed by the named control. F01/C02 compare all five R components and actual a0..a3 against independent values, not D alone. SCAN64 additionally selects a63=8122 and any other independently required cells; the four-cell trace is not a63 evidence. PAIR selects x,y,k,q_left,reason separately; FIND selects its original four scalars. ARENAPAIR selects both final cells and its k/q_left/reason scalar projection, using the same old-state recurrence. Each selector is a separately bound native subcase with nonzero exact selection, full cleanup and unchanged failure sentinel. No report/selector runs on a failure; sources with different selector outputs must retain identical admitted loop semantics/resource bounds. Reporter projections/loans end before its one drop.

**LF-EXIT-SUCCESSORS (PROPOSED).** A one-arena unary frame `{a,{b,{i,q}}}` first tests q=0 and exits with current a, i, s=0, q=0, reason=2. Otherwise b=0 writes a[0]=73 to distinct successor SSA atom a_A and exits with i=10,s=20,q=1,reason=1; b=1 writes a[0]=91 to a_B and exits with i=30,s=40,q=1,reason=1. All exits have canonical `E={a_exit,{i,{s,{q,reason}}}}`. The third arm b=2 makes the saturated self tail call on `{a,{2,{i+1,q-1}}}` after checked arithmetic; q=1, i=0 therefore exits after one continuation with unchanged cell0, i=1,s=0,q=0,reason=2. Its admitted domain is b in {0,1,2}, initial i=0, q in {0,1}, n=1; the two write arms are reached only with q=1, so their literal q=1 is correct for that domain. Bind all three arms and their resource/ownership plans before qualification. At the exit join bind both real owned incoming SSA atoms a_A/a_B and the current-arena zero-fuel edge to one arena phi, with exact source/write occurrences. This supplements L1-C02; it does not replace its original SCAN q=4 oracle. These are typed paper terms; exact surface-source/producer/error bindings remain HELD.

**Concrete exit negatives (PROPOSED).** LR-EXITMISMATCH uses this accepted common-schema baseline and removes the q leaf only from branchB, retaining a and the other scalar paths. Its exact earliest schema/type-consistency refusal is required before lowering; do not accept arbitrary earlier failure. A homogeneous I64 permutation is not itself a schema error: a separate association mutation swaps emitted q/s source-path bindings against the unchanged retained source/witness and must fail their correspondence check. Concrete private source/producer/error bindings are HELD until implementation; they must be frozen before executing these controls.
<!-- R1 CHANGE D161-C10 END -->
### LF-FIND: early exit from two sites (L1 + store reads only)

<!-- R1 CHANGE D161-C11 BEGIN; D154-04 -->
> **R1 change D161-C11** — D154-04.

Frame `{{t,a},{i,q}}`, with one fresh dummy arena n=4 acquired before the loop and carried unchanged. The raw owned exit is `{a,{found,{i,{reason,q_left}}}}`; the original `(found,i,reason,q_left)` observation is its scalar projection. The task borrow ends at every exit and the final reporter drops the dummy arena once. No new scalar/read-only profile is implied. The tests run in order:
<!-- R1 CHANGE D161-C11 END -->
1. `i = len` → exit `(−1, i, 1, q)`.
2. `q = 0` → exit `(−1, i, 2, 0)`.
3. Otherwise read `x = t[i]` and set `q−1`. If `x > 30`, exit `(i, i, 1, q−1)`; else continue with `i+1`.

| Case | Expected `(found, i, reason, q_left)` |
| --- | --- |
| q=0 | (−1, 0, 2, 0) |
| q=1 | (−1, 1, 2, 0) |
| q=2 | (−1, 2, 2, 0) |
| q=3 | (2, 2, 1, 0) |
| q=5 | (2, 2, 1, 2) |
| Threshold 100, q=5 | (−1, 4, 1, 1) |

<!-- R1 CHANGE D161-C12 BEGIN; D154-04,D154-05 -->
> **R1 change D161-C12** — D154-04,D154-05.

### LF-PAIR: asymmetric scalar recurrence with one carried arena (L1)

Frame `{a,{{x,y},{k,q}}}`, with one fresh dummy arena n=1 prepared before entry, carried unchanged and dropped once after the raw exit. The raw exit `{a,{x,{y,{k,{q_left,reason}}}}}` has the original five-scalar projection. m=1,000,003 and target K=5 are unchanged. The step is `(x,y):=(y,wrap(x+y))`, `wrap(z)=if{lt{z,m},z,sub{z,m}}`, k+1 and q−1; completion precedes zero fuel. No per-step storage/capture is added. All original numerical/wrap/sequential-bug oracles below remain.
<!-- R1 CHANGE D161-C12 END -->

**From (2,5) (INFERENCE):**

| q | Exit |
| --- | --- |
| 0 | (2, 5, 0, 0, 2) |
| 1 | (5, 7, 1, 0, 2) |
| 2 | (7, 12, 2, 0, 2) |
| 3 | (12, 19, 3, 0, 2) |
| 5 | (31, 50, 5, 0, 1) |
| 7 | (31, 50, 5, 2, 1) |

**The wrap case**, from (999,999, 1,000,000) with q=1, gives (1,000,000, 999,996, 1, 0, 2). **The sequential bug** gives
(5,10) at q=1, which differs.

### LF-ARENAPAIR: read-before-write on the arena (L2 + chained successors)

Arena `n = 2`, set to [2,5] by two writes before the loop. Frame `{a,{k,q}}`.

**The step.**
1. `x = a[0]`, `y = a[1]` (both reads first).
2. `a := write(a, 0, y)`.
3. `a := write(a, 1, wrap(x+y))`.
4. `k+1`, `q−1`.

It exits as in LF-PAIR, and the arena is read after the loop.

**Expected:** q=1 → [5,7]; q=3 → [12,19]; q=5 → [31,50] (COMPLETE). Reading `a[0]` after its write would give [5,10].

### Failure fixtures

- **LF-OOB** is LF-SCAN reading `t[i+1]`.
  - q=3 → (101, 3, 2, 0, 101,060,023). The values are [23,60,101,0].
  - q=4 → INVALID_INDEX at microstep 4, with no report.
- **LF-OVF** uses task `[11, 9,223,372,036,854,775,800, 37, 41]`.
  - q=1 → (11, 1, 2, 0, 11).
  - q=2 → checked overflow at microstep 2.
<!-- R1 CHANGE D161-C13 BEGIN; D154-01,D154-04,Q4 -->
> **R1 change D161-C13** — D154-01,D154-04,Q4.

- **LF-SPIN** is an admitted observer-only one-arena frame `{a,{i,q}}`, with dummy arena n=1 prepared once, i∈{0,1}, q=1 unchanged, and alternating step i′=1−i. An unreachable i=2 exit arm supplies complete raw `E={a,{i,{q,reason}}}` with reason=1; admitted i remains0/1, so the program never reaches it and never checks/decrements q. State evolves without overflow or storage/capture growth. This deliberate ordinary-fuel program bug has a separately planned finite Interpreter observation horizon H, funded stop/current-owner cleanup and task/predecessor/provider account; it makes no termination claim and is **never executed natively**. No successful raw exit/reporter is expected on the admitted domain; the observation-stop suffix discharges the current arena and all actual generated obligations.
<!-- R1 CHANGE D161-C13 END -->

### Refusal fixtures (compile-time; first stop recorded truthfully)

<!-- R1 CHANGE D161-C14 BEGIN; D154-06 -->
> **R1 change D161-C14** — D154-06.

| Fixture | What it does | Expected first stop |
| --- | --- | --- |
| LR-TWOPARAM | `fn{scan2,{f,q},…scan2{f′,q′}}`, the F-1 form; compare `iterate_factorial.loom` | Not Iterate (Curry spine); refused by the private recursion refusal |
| LR-NONTAIL | `add{1, scan{…}}` | General recursion refusal |
| LR-MUTUAL | Two roots in a tail cycle | General recursion refusal |
| LR-NESTED | The body calls another loop root | First-profile refusal |
| LR-BODYALLOC | `p0_zero` inside the body | First-profile refusal (§6, Q2) |
| LR-LOANCROSS | The next frame carries `p0_field` of `a` | Private backedge plan: "temporary loans end" |
| LR-DUPOWNER | The next frame has `{…a…a…}` | Duplicate owner |
| LR-STALE | Continues with the pre-write `a` | Use after consume |
| LR-DROPCONT | `p0_drop`s `a`, then continues | Header slot shape mismatch |
| LR-ESCAPELOAN | The exit contains `T(f)` | L1-R4 |
| LR-EXITMISMATCH | LF-EXIT-SUCCESSORS branchB missing the q leaf, other paths unchanged | Exact owning exit-schema/type-consistency refusal before lowering; implementation identity HELD until frozen |
| LR-ORDINARY | LF-SCAN through ordinary `link_for_target` | The unchanged production gate before Cat |
<!-- R1 CHANGE D161-C14 END -->

## 5. Control catalogue

<!-- R1 CHANGE D161-C15 BEGIN; D154-01,D154-05,D154-06 -->
> **R1 change D161-C15** — D154-01,D154-05,D154-06.

`CONTROL_CATALOGUE_R1.json` is the proposed R1 control inventory: **62 IDs**, preserving all original46 IDs and adding16. All are NOT RUN; it is not authority or a complete executable acceptance packet. Exact source/profile/evaluator/layout/site/error/receipt/selection bindings must be frozen before qualification; unset implementation operands are HELD, not successful coverage.

| Family | Controls | Legs |
| --- | --- | --- |
| L1 exits | L1-C01…C06; C02 includes distinct exit successors | Interpreter then corresponding native; refusals/preservation as stated |
| L2 fuel/driver | L2-F01…F10 | Native only for finite qualified source subjects; observation controls Interpreter |
| L2 ownership | L2-O01…O10 | Existing I/N/compile-time legs; O10 separate exact direct-validator mutations |
| L2 frame admission | L2-A01…A05 | Second independent owner; callable; sum; arena loan; no evolving state |
| L2 plan producers | L2-P01…P03 | Semantic missing; physical missing/mismatched; source/physical correspondence |
| L2 source refusals | L2-R01…R07 | Exact actual first compile/link gate |
| L2 cleanup | L2-C01…C05 | Exact publication-aware cuts/success endpoint, future literal terminal fit |
| Prepared resources | L2-M01…M13 | Complete evaluator-specific U_j/U_j−1 plus preparation/growth/provider/final release |
| Native | L2-N01…N03 | N01/N02 later native; N03 documentation-only NEVER RUN, excluded execution-success count |
<!-- R1 CHANGE D161-C15 END -->

**Rules for every control** (CONTRACT:168; brief:51, 55):
- independently derived expectations, not replay;
- an unchanged baseline before each control;
- the named operand is reached;
- an exact error, counter and receipt;
- custody of roots and outputs;
- nonzero exact selections.

C47-7's lesson applies: mutation controls call the shared validator directly instead of passing only through replay.

<!-- R1 CHANGE D161-C16 BEGIN; D154-01,Q1,Q2,Q5 -->
> **R1 change D161-C16** — D154-01,Q1,Q2,Q5.

## 6. Resources: adopted prepared-bound successor rule

**SOURCE — selected policy21d31474, owner memory decisions already adopted. PROPOSED — loop-specific U_I/U_N realization pending review.** This replaces the old three-candidate memory table; no allocator/tariff/cap/provider or S1 exact threshold is reselected. Source-level no-alloc/no-closure/no-let is necessary for the first profile, not sufficient proof of generated physical nongrowth.

### 6.1 Complete pre-entry plan and protection

- **RC-1 payload/custody.** Acquire actual arena/task-import physical backing before entry, including nested capture/holder contents. Raw preparation publishes no logical Loom arena/task owner or successful receipt; initialization/import publication and ordered acquisition/guard events remain at their source-specified transitions, consuming that same acquired backing. Preserve original identities/layouts/extents through lawful transfers and actual last release. No covered external backing acquisition or payload clone after entry.
- **RC-2 complete cleanup.** Presecure every resulting obligation at each commitment: arena/import roots and loans, generated calls/captures/RC, artifact/program/image pins where applicable, metadata/records/scans, fixed first status and required evidence, release traversal and destruction stack or bounded prepared worklist. Required excluded helpers/providers need independently established secured or nongrowing execution. Preparation failure releases exactly the acquired prefix; postcommit failure discharges current custody without rollback or revival.
- **RC-3 distinct ledgers.** Program q, ordinary Interpreter steps/depth, compiler meters, bytes/roots/slots/copies/initialization, cumulative work/events/history/attempts and wall time remain distinct. Replacing q, releasing a slot or a zero-step leg refunds none of these debits.
- **RC-4 named baselines.** Original caller/task/module/report/VM/frame/value/call/source-analysis and permitted diagnostic/log machinery keep their explicit funded predecessor/provider assumptions and NOT OBSERVED physical dispositions, never zero. Optional diagnostics may follow required discharge only if their governing evidence contract permits it; a necessary excluded dependency is not waived.
- **RC-5 finite analysis.** Both backedge witnesses and header fixed point are checked with finite existing compiler analysis meters, independently of runtime trips. A semantic post-fixed point is not a backing or cumulative-history proof.

### 6.2 Separately reviewed complete U_I and U_N

Each eligible entry binds exact source/generated/effect/call/cleanup correspondence, full evaluator/target/runtime/representation, current and next physical holders, every acquisition/layout/consumer, admitted runtime input domain, number of driver legs/zero-progress boundaries, trip or observation horizon and final disposal. Include generated Curry/guards/helpers/phi/reporter/borrow/status/evidence and any repeated slot realization before entry; nothing is omitted because source has no `let`. Reusable slots need concrete lifetime/nonoverlap/destruction/backing-preservation proofs. Stable header shape and constant live peak alone prove neither those facts nor cumulative work/event/history fit.

The complete vector U contains every separately applicable setup/metadata/inline status/profile/receipt/cursor, environment/capture/table/map/token/normal+protected event, task/arena payload, zero/copy/init, normal/protected work, required helper/provider and final-release obligation. Independent prices/units/site order are tied to actual consumers. Exact numeric U, widths, protected terminal requirement and error identities remain HELD until accepted S2 plus the actual loop producer/layout/profile are bound; do not copy S2's640 or a static-peak number into a loop threshold.

Ordinary q may yield a source-proved finite trip bound for SCAN/FIND/PAIR/ARENAPAIR; independently bound all generated calls, retained records, WRITE generations and cumulative work from that horizon. Setup may be q-independent only for categories actually shown independent; evidence/history/work can still depend on trips or legs. Define the governing event model before asserting M04 equality. Compression/counters/rings require a semantics-preserving evidence proof and adequate secured capacity, not the label O(1). Unknown bounds/provider/consumer/source/target/layout/helper/cleanup correspondences keep admission HELD.

SPIN uses only a separately bound finite Interpreter observation horizon H, including repeated zero-progress/source steps and complete stop suffix. H is an observation/input qualification bound, not builtin language fuel. A nonterminating complete native run has no finite cumulative-work certificate and is never an executed native control.

### 6.3 Required qualification (all NOT RUN)

For every independently applicable category j, derive complete U_j then genuine U_j/U_j−1 entry cases with all other ledgers funded; identify the actual first refusal, no effect and caller/output/custody invariants. M03's32-byte arena/task payload and four arena-zero words stay logical operands; full imports/helpers/overlap/init/work are separate and fully priced. Freeze any terminal literal before C04; root_records−1 is not by itself a cleanup-capacity proof.

Add separate omitted/understated categories; stale source/policy/evaluator/target/layout/site/holder; safely reached overflow or explicit finite-domain disposition; every actual provisional acquisition before/after success; attempted external covered growth/replacement as plan/implementation NONPASS; exhausted-normal cleanup and required-provider proof/failure; and final release/baseline through arena/import/capture/caller/Interpreter disposal (or native horizon). Fixed funded observers distinguish direct saved-layout deallocation from collection Drop and unknown usable bytes. All source classes, controls, raw case counts and first owning operands must be genuinely admitted/frozen before run. Independent U_I evidence does not establish U_N.
<!-- R1 CHANGE D161-C16 END -->

## 7. Dependencies

| Dependency | What L needs | Anchors |
| --- | --- | --- |
| **S2** | A03 READ, A04 WRITE successor, A07 import; checked order; the multi-cell old-reads rule | S2_OPS:15-20, :22-32, :46, :56, :58; brief:77, :87; owner exception record `f6ca194b…` line 3 |
| **No-loop** | T4/T64 data; S2's evidence before L binds | NO_LOOP:9, :11-17, :19-21, :105 (loops HELD as a later window); brief:79, :97 |
| **H1-NL1** | Independent track; stays loop-free | `docs/compiler/host/H1_NL1_CONTRACT_V1.md:17` (needs S1 native, S2 and no-loop), :19 (no L1/C1/L2), :108 (unrolled, no Iterate), :204 (entry requires no Iterate/backedges); brief:109. Resuming a SUSPENDED loop state across invocations is H1 beyond NL1 (PROFILE:71; CONTRACT §6) |
| **UL / `LoopBackedgeUsagePlan`** | Plan fields and the transaction, mirrored privately | spec FN-007 :917-934, LIR-008 :2033-2035, EFFECT-006 :1016-1028; `USAGE_LINEARITY_AUDIT.md:721-761`; contract :98-103; DB-6/DB-8 at `LOOM_UL_DESIGN_DECISIONS_2026-10-04.md:95`, :97. There is no `src` producer (`pipeline.rs:294-297`) |
| **S1a private route** (changes) | Private TCO; Iterate admission; post-fixed-point analysis; multi-block emission; a loop-aware reserve | `p0/categorical_graph.rs:183-185`; `p0/transport.rs:303-305`, :1247; `p0/sequence_ownership.rs:259-297`; `p0/executable_lir.rs:870-873`, :96-109 |
| **Shared LIR** (reuse) | Owned phi, CFG fixed point, parallel Jump | `ownership_validator.rs:1403-1446`, :5948-6039; `interpreter.rs:1403-1423` |
| **C47-5 / C47-6** | Fixed before loop headers | Card 0048 REVIEW |
| **C1** | Lawful component capture, for let-bearing bodies | CONTRACT:74; `p0/transport.rs:447-451` |
| **F1 frame selection** | Nested static selection on the parameter; review of `report`'s selection | `p0/tests.rs:4308` (take/field on a parameter); S1_SLICE:77 ("broader product access") |
| **S1b** (native legs) | Native admission of the private family | `storage_legalizer.rs:104-108` refuses the private family at `daeb5a8`; native backedges exist (`emitter.rs:3716-3723`, `count_cfg_back_edges` 3926-3972) |

<!-- R1 CHANGE D161-C17 BEGIN; Q1-Q5,D154-01,D154-03 -->
> **R1 change D161-C17** — Q1-Q5,D154-01,D154-03.

## 8. Staging, independent review and stops

**SOURCE owner Q4 / PROPOSED entry gates.** L-a is private L1+L2 Interpreter first; L-b is corresponding native later after accepted S1b, L-a and separately accepted U_N/dependencies. Preserve required ordinary/S1/no-loop regression identities and exact historical nonpasses. The five answered directions do not constitute successful implementation/phase acceptance.

**Independent review.** Fresh Codex C reviews this D-authored R1 and catalogue/DELTA exact bytes. D does not review/approve its own revision or independently close D154 findings. Required resource/account and target conformance reviews accompany any separately commissioned implementation; author and acceptance reviewer remain distinct. Applicable owner writer designation and actual apply/build/commit authority come from a separate commission, not this paper or a stale operational role line.

Stop implementation/profile admission for: missing accepted S2/no-loop bytes; unbound applicable owner decision; unresolved C47-5/C47-6; let/capture needing C1 without it; incomplete source/generated/helper/cleanup census; missing/stale/mismatched semantic **or physical** backedge witness; failed header/physical correspondence; unprepared covered backing or possible covered growth; unknown provider/bound/layout/work/event/history/driver/cleanup fit; unbound negative/native observation subject or unreached owning operand; or unresolved required independent review. Native SPIN remains NEVER RUN. The currently answered Q1–Q5 are not reopened as questions.

Success would not prove H1, loop-free NL1 expansion, probe/Foundation, termination, whole-program OOM immunity, performance, UL/pipeline completion, production/cutover/FREEZE or any unrelated phase. This author revision supplies a paper candidate only; seal and route for peer review, then stop.
<!-- R1 CHANGE D161-C17 END -->

<!-- R1 CHANGE D161-C18 BEGIN; Q1-Q5 -->
> **R1 change D161-C18** — Q1-Q5.

## 9. Owner answers and open items

**SOURCE — all five directions decided by the hash-bound answer in §0.**

| Question | Accepted direction |
| --- | --- |
| Q1 fuel role | Ordinary program state counted down by the program; no new syntax |
| Q2 first steps | No new storage, closures or `let`; read/write/calculate/branch allowed; generated plan proof still required |
| Q3 complete results | Private route first; ordinary lowerer unchanged |
| Q4 staging | Interpreter first, then separately qualified native |
| Q5 continuation | Bounded driver inside one Loom invocation; saved images/one-use cross-invocation tickets later H1 |

**Owner decisions still needed: none for this R1 scope.** OPEN_ITEMS distinguishes implementation operands and independent review gates from owner questions. Wider captures/storage profiles, new loop syntax/host ABI or cross-invocation tickets would be separate future choices, not silently selected here.
<!-- R1 CHANGE D161-C18 END -->
