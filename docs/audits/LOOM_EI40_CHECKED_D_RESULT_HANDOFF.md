# EI40: producer-bound checked D result consumed by P

Status: **accepted at the submitted checked-handoff scope** by the supplied
EI40 reviews, recorded September 17. Acceptance binds source inventory
`66c3df097c349c8b32555c6c916a6bafbac257250dd63d9bca099321ff3833a6`
and archive SHA-256
`0d4d26d3bcaf4eded5da3ea63ad900d9641e6a7e20a6ce9a2e0cc6bded376384`.
Review attachments are `cf39be1e-22a6-439d-a965-62bf3a306480` and
`9fe1501c-4e9d-4512-bd9c-17380faf8f1d`. Their selective-check supplement hashes
to `650c78fc63eb9cf594249b6851149d75937edf7a7495507b130da542bd0bea33`.
The original archive and execution receipts remain unchanged; this status note
does not extend acceptance to later source. No additional optimization or
handoff regression is required to close EI40.

The demonstrated `make_adder` byte-denial task is closed at its complete sealed
`BlockedSource` endpoint, not Prepared. Open admission, V4-to-V5 admission
preservation, completed-route capacity and public cutover remain separate.
See the [private-entry readiness disposition](LOOM_EI41_PRIVATE_ENTRY_READINESS.md)
for the next narrow contract boundary. The original implementation account follows.

The supplied EI39 reviews selected implementation, including the
producer-provenance correction and actual-P paired control.
The predecessor [EI39 proposal](LOOM_EI39_CHECKED_D_RESULT_HANDOFF_PROPOSAL.md)
remains the historical argument; its proposed raw-F authentication interface is
superseded by the producer-bound interface below, not installed as written.

Input: EI39 source inventory
`f3a82b357150f7921dc7c6336979153b96bf8465332b8f820704ab13f71e5a88`
at HEAD `b01e32dba7489bfe59bed1a28823ad70172f1687`, with prior dirty work preserved.
The incoming selective-notes ZIP hashes to
`bcc5da12c1024819c62dc61c09b336d030cc9c811a5decc30de8e3844c0574bd`.
Its four non-P source matches and P's existing test-only EI37 diagnostic delta
preserve the reviewed production-source applicability. Those selective notes
are not an execution review of this implementation.

## Installed connection and retained responsibilities

The three production files are D (`i2b_prospective_topology.rs`), its R child
(`i2p_complete_reservation.rs`), and P (`i2p_private_candidate.rs`).

1. After existing reservation authorization, R produces F from its exact module,
   production/fixture source mode and Baseline/EntryV1 profile. It runs the
   existing independent F validator once. No caller-supplied raw-F argument can
   issue `AuthenticatedFrozenInputs`; internal consistency alone is not proof
   of selected source provenance.
2. That private owner retains F's original Box and bound reservation. Its D call
   runs the unchanged initial native derivation N, independent native validation
   V (fresh reverse construction and complete comparison), and V4 check T.
   Only successful completion issues non-Clone `CheckedDResult` owning the one
   existing native/reconstruction/V4 wrapper. It is **not final publication
   authority** and contains no F borrow, observer handle or duplicate wrapper.
3. P reads only the core for its two existing censuses, compares against the
   reservation, charges peak, and drops F at the existing post-D point. A
   test-only native borrow supports diagnostics, not an early Blocked exit.
4. Consuming the checked result retains both failure injections, the entrance
   operation and the complete shared terminal tail: core, graph, SCC authority,
   condensation, each SCC record/visit, predecessor and V4 identities. Only then
   can raw ownership enter the existing P continuation. The context relationship
   ends before original-topology restoration.

The same P-owned observer/meter covers acquisition, F production/authentication,
N/V/T, censuses and consumption. This continuity is maintained by the restricted
P call scope; observer identity is not newly encoded in a resource typestate.
No charge is refunded or discounted for executed work. F errors retain their
direct frozen-stage handling; D errors retain observed/ProspectiveTopology
mapping; terminal failures retain SuccessfulSourceValidation. The independent
census/meter comparison and common exact source-restoration path are unchanged.

The **general raw-wrapper validator still runs fresh V/T and complete report
comparisons** before the same terminal tail. Its existing two-replay regression,
invalid local-binding control and altered report-work controls remain. Only the
producer-bound P route avoids the second V/T. Eligible-side independent witness,
binding, index and readiness reconstruction is unchanged. A successful native
Blocked observation alone never authorizes sealing the P failure.

## Actual unchanged source continuation

The original `make_adder.loom` bytes, path and compilation context remain fixed:
fixture SHA-256
`cb011b660a53bbe676553af4aea12583a88a8161875ad5dbb9e4bab10768ff3e`.
It now returns **EligibilityValidation / BlockedSource**, carrying the complete
sealed authority and restored source, instead of the later source-byte denial.
It does not become Prepared.

The expected relationship is derived separately from source F, not copied from
the earlier post-D diagnostic: three ordinary invocations, exactly one Open
invocation/use, and exactly one corresponding occurrence, open dependency,
cross relation, SCC open reference and `OpenAdmissionAuthorityMissing` blocker.
The test checks full owner/path/protocol/identity relationships, all contextual
local coordinates, complete blocker bytes, witness fields/encoding and a
source-side V4 projection. Reconstruction work is 214; V4 comparison work is
210,071. This targeted oracle does not independently reimplement all nineteen
semantic-family constructors. The small paired test separately compares full
native products and both reports, including scalar/local fields omitted by
some semantic equalities, against the completing general route.

Actual terminal logical counters (identical traced/untraced):

| Counter | Actual |
|---|---:|
| Source records | 15,729 |
| Source canonical bytes | 107,896,431 |
| Owners | 0 |
| Occurrences | 0 |
| Concrete relations | 0 |
| Open dependencies | 0 |
| Iterations | 0 |
| Path components | 0 |
| SCC records | 0 |
| SCC references | 0 |
| Derived-index entries | 0 |
| Canonical output bytes | 90,950,742 |
| Canonical ordering work | 12,598 |
| Reconstruction work | 119,354 |
| Aggregate work | 198,994,854 |
| Peak live authority records | 1,126 |

The nine zero P-constructor categories do not imply absence of corresponding D
records: this Blocked path never enters Eligible P construction. Initial D still
ends at 105,358,921 source bytes. The retained tail adds 2,537,510; the endpoint
is below EI39's conservative 129,233,074 bound and leaves **26,321,297** under
the unchanged 134,217,728 limit. These are this source's logical observations,
not physical memory/time results or a universal capacity theorem.

The eight-case source corpus remains exact: `compose_order`, `forward_call`,
`compose_reversed` and textual scalar prepare privately; `make_adder` returns
the complete Blocked result; `identity`, `concrete_identity` and malformed input
retain their respective earlier failures. No test accepts an arbitrary later
error as continuation success.

## Discriminating verification and preservation

The focused default execution has **145 passes, one explicit manual ignore**.
Three new tests cover source-mode producer binding, authentication/initial-T
interruption before issue, and actual P versus general validation. The last also
denies the first retained tail read and checks exact stage/error/restoration.
The strengthened large-source test checks complete sealed content and all sixteen
counters, including tracing neutrality. Existing late-injection and input-drop
tests require completed initial checking plus the retained terminal work.

Diagnostic expectations now distinguish initial D's nonempty construction/checks
from P's terminal-only second phase. General-entry two-replay expectations were
not changed. The required-origin baseline still prepares, now at 55,518,613
source bytes and 118,225,011 aggregate work, with the same peak 496. Its complete
remeasured vector remains an exact regression, not a relaxed acceptance test.

The separately executed manual measurement finds 22 admitted / 23 rejected chain
members and 21 / 22 cycle members. Both first rejections exhaust output bytes at
IndependentReconstruction. The 512 KiB stack-safety test is rebased to those
actual brackets and preserves success, late failure, commit/drop and exact
rejection checks. Historical 14/15 and 13/14 receipts are unchanged; admission
brackets are not permanent requirements that a larger fixture fail.

Full owning-matrix results, executable/source bindings, explicit ignores and
legacy nonzero dispositions are carried in the review archive's external
receipts. Focused results alone are not the full-matrix claim. Every new build
uses its own subject-bound target. Later builds omit debug-symbol generation to
reduce build cost; debug assertions and unoptimized test behavior remain on.
Tests remain serialized. No Kani, Verus or physical benchmark is claimed here.

No frozen governing contract, canonical domain/grammar, source fixture, limit,
fixed 8 MiB acquisition allowance, reservation formula or public pipeline is
changed. No EI38 small reuse or sparse-publication patch is combined with this
handoff. Review packages distinguish the narrow EI39-to-EI40 delta from carried
uncommitted work relative to HEAD. Real HEAD/index and prior packages stay intact.

## Stop and next decision

Submit the source-bound implementation and owning verification for acceptance.
Do not automatically open an Open-admission implementation task. Accepted EI36,
EntryV1/EI35, EI33 and EI22 scopes remain closed absent a concrete relying defect.
The present resource interruption is resolved for the observed workload; the
separate capacity disposition and public V5/UsageLinearity gates are not thereby
completed. No commit, push, freeze, I3 or public reachability change is included.
