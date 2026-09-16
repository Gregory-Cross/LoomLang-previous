# Loom public preview: release and disclosure plan

Recorded 2026-09-10; release route corrected 2026-09-12.
**Internal operational plan, not a public artifact.**
This records owner preferences and a working packaging direction. It does not
adopt language semantics, close a development gate, declare a supported subset,
authorize a public upload, or make the repository public.

## 1. Decisions and working direction

The owner's latest instruction controls the publication sequence:

| Round | Intended communities | Readiness and emphasis |
| --- | --- | --- |
| First publication | `r/vibecoding` and `r/AIprogramminglanguage` together | One usable, bounded preview; demonstrations and the factual AI-assisted development story |
| Second iteration | `r/accelerate` | Incorporate first-round feedback; explain the wider engineering motivation using demonstrated results |
| Third iteration | `r/Compilers` and `r/SideProject`, at W2-PREVIEW or later | A technically defensible language/compiler account and polished onboarding; distinct posts for the two audiences |

These are owner-selected audiences, not verified claims about their current size,
rules, or reception. Check each community's live rules immediately before posting;
adapt timing/content or ask the owner if a venue no longer fits. Do not post
identical promotional text everywhere or conceal AI involvement. The rounds are
release/feedback iterations, not automatic scheduled posts or compiler wave IDs.

Each round gets its own approved bundle and an explicit change list from the
previous public release. A later, more technical audience does not automatically
authorize deeper disclosure. Previously approved bytes do not approve new ones.

The owner favors deciding what to keep confidential rather than spending time on
a patent program. No patent-investigation or filing workstream is introduced.
This is a project priority, not a legal conclusion or permanent waiver. Speculation
about particular organizations monitoring filings is not a premise of this plan.

**Working distribution direction:** binary-only compiler, necessary runtime/library
payload, examples and release-scoped public documentation. Keep the Rust compiler
source and full internal design corpus private by default. This is not an
open-source commitment, an approved license choice, or approval to ship particular
files. Reconsider individual disclosures when their user/feedback benefit warrants
it; implementation alone is not a reason to publish a mechanism.

## 2. Release claims remain separate from publication rounds

Use the [documentary authority route](../audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json),
the selected [roadmap, section 7](LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md#7-three-release-claims),
and the applicable version-scoped [gate registry](LOOM_DEVELOPMENT_GATE_REGISTRY_v0.4-review.2.tsv).
Those records retain their authority and predecessor/migration limits; this plan
does not override them or transfer a same-spelled gate's evidence.

- Foundation Executable Preview is an owner-declared narrower release claim,
  not completion of the full `PublicLanguage` profile. Its supported constructs,
  required cases, justified departures, expected outcomes and applicable bounds
  must be fixed before choosing favorable tests. All applicable gates still apply.
- W1-FND is the first-release planning target, not a claim that it is ready now.
  Prioritize its checked `OriginalRetained`/W1-O0 route. An applied rewrite or
  W1-OPT-DEMO is not required; the latter can use deterministic rules and does
  not necessarily require heuristic search. Retain every applicable audit,
  physical, integration and capacity obligation.
  W2-PREVIEW or a later accepted scope remains the owner's floor for round three.
  Earlier marketing success cannot close either gate.
- A distributed compiler executable need not be self-hosted. Shipping that
  executable does not promise that Loom programs can be emitted as standalone
  AOT executables: execution mode and generated-artifact support are separate
  advertised capabilities. No AOT, cross-platform or dynamic-model promise is made.
- Public compiler guarantees describe what is established for the named release.
  Do not present future audit stages, optimizer demonstrations, reproducibility,
  universal correctness, or test-only backend reachability as delivered guarantees.

Call the initial document **Loom Preview Language Guide** or **Public Preview
Specification**, qualified by its release claim. Do not label a Foundation-only
export “the Public Language Profile.” The existing
[profile register](../spec/drafts/specification-suite/profiles.json) explicitly
distinguishes these concepts; the draft suite itself remains unadopted.

### 2.1 Bounded route to the first runnable candidate

The [live execution roadmap](LOOM_NEAR_TERM_EXECUTION_STATUS.md) owns changing
status; the versioned records above own dependencies and exit contracts. The
next work is an evidence-producing compiler increment, not another planning
round or a seven-day release promise.
Its [W1-FND development plan](LOOM_NEAR_TERM_EXECUTION_STATUS.md#development-plan-through-w1-fnd)
names the implementation slices, current assignment and exact waiting boundaries.

| Release blocker | Current disposition and next bounded result |
| --- | --- |
| CM completion and compatibility | R1-CLOSE and the assessed W1-SIG/Q2 scope are accepted; do not repeat old boot-prompt repairs without a new finding. The September 12 CM byte/identity/budget matrix and exact review package are complete. Obtain its source-bound completion review and the CM-specific unchanged-legacy-plus-relocation composition acceptance; the retained nonzero legacy result is not a green gate and R1 acceptance does not extend it automatically. |
| V4-bound EA and capacity convergence | After CM completion, revalidate its V4-bound EA consumer. Index/core/witness-sealer diagnostics are complete for their selected cases; resolve the selected internal capacity claim with absolute bounds and predecessor-workload non-regression. The registered V5 join remains R1-CLOSE + W1-EA + applicable A0-CAPACITY. |
| Actual V5 migration | Follow the [I2-P/I3 cutover contract](../compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md): private reviewed stages, controlled V4/V5 operational comparison, then coordinated V5 publication and EffectAudit consumption. Production remains V4 until that atomic transition. Retained V4 comparison evidence is not deleted as part of a switch. |
| Semantic-to-native completion | Complete W1-UL, W1-TARGET (including W0-RT0), checked W1-O0, and W1-NATIVE (including W0-E), then W1-INTEGRATION. Trace the exact admitted artifacts through representation, physical ownership, SSA, LIR validation, storage legalization, native execution and host lifetimes. Existing component/regression support is reusable evidence within its scope, not proof the whole source path is ready. |
| Foundation and distribution | W1-FND requires W1-INTEGRATION and applicable A0-CAPACITY, the owner-pinned release contract below and completed conformance. Then test the final distribution and obtain the exact disclosure/publication decision in section 5. |

This table summarizes the selected route, not a new total order or a replacement
for all registry ancestors, applicable variants and owner decisions. Review and
safe preparation can overlap where their inputs are available; production
publication still waits for its actual prerequisites.

Capacity has three useful outcomes: the selected envelope is met; one identified
cost has a bounded repair under the current contract; or a limiting representation
or checking contract needs an explicit successor decision. Name the affected
workload, owner, next blocked transition and intended metric for any repair:
physical memory, elapsed time, canonical material, charged work and admitted
capacity are different quantities. Exploratory measurements may inform a
prospective selection of thresholds; they cannot retroactively shrink a failed
acceptance claim. Easier public cold-run examples cannot satisfy internal
replacement obligations by proxy. No limit increase, omitted validation or
open-ended optimization program follows from this plan.

Separate private-slice entry selection from final migration evidence: choose the
applicable envelope before representation-dependent work, then measure the
completed private source-to-EA route as its stages become available. Constructor
receipts cannot stand in for migrated EA validation/failure/cleanup. Bound the
candidate invocation separately from comparison-harness overhead. First classify
the independently selected predecessor corpus for V5 eligibility; an eligibility
blocker is not a performance diagnosis, and failed cases remain in the corpus.

### 2.2 Candidate Foundation contract and coverage

Start with a proposed small compositional subset: checked scalar computation,
bound local expressions and finite products, monomorphic direct calls, and one
selected managed capture/construction/invocation family. Before UL work relies
on that selection, pin the actual syntax, allowed nesting/composition, limits,
elaboration closure and exclusions here and in the existing conformance record.
This is a candidate, not adopted syntax, current implementation support, a new
gate or permission to narrow an existing gate's scope.

For each admitted form, follow every generated semantic node, helper, capture,
call, branch/exit and obligation to its consuming validator. Parser acceptance
does not admit an unsupported elaboration. A release guide must describe the
supported combinations, not only a few programs that happen to pass. Candidate
public exclusions are general generics, dynamic dictionary lifecycle, recursive
AVS extensions, source-level recovery wrappers, AOT and broader research unless
separately selected; an already enabled production path retains its obligations.

| Candidate coverage | Contract to pin before selection | Discriminating evidence required for the advertised claim |
| --- | --- | --- |
| Source computation and composition | Exact scalar operations, local binding/product/call grammar, permitted compositions, operation domains and failure order | Independent exact outcomes, including an asymmetric operation where supported; trace source argument positions through real elaboration and execution |
| Managed callable | Selected source construction and invocation, generated helper, ordered captures, interface guarantees, invocation/result lifetime and escape rules | Distinct capture/argument values; actual capture-to-call correspondence; identity-sensitive lifetime and discharge observations across the selected compositions |
| Genuine usage rejection | Name an expressible restricted resource or callable protocol and the missing semantic permission; identify the matching permitted interface/use | Positive and negative reach the intended usage boundary and differ in the relevant permission, not syntax, unrelated rejection or a blanket rule that all closures are linear |
| Checked failure and resource discharge | One declared checked failure, its host status, required suppressed work, and the authorized treatment of each already acquired resource | Where the subset expresses it, fail after meaningful acquisition and before a later use; check ordered failure, result suppression, correct resource identities and authorized completion, not only balanced allocation/release totals |
| Exclusions and admission closure | Exact rejected forms/combinations, diagnostic boundary, enabled production paths and any justified public-suite departures | Unsupported generated paths fail closed; every admitted composition reaches its required audits; public exclusions do not silently rewrite UL's exit |
| Modest workload and final execution | Selected workload dimensions, exact minimum suite/expectations/exceptions, cold and absolute bounds, supported platform/mode | Completed validated canonical LIR-interpreter/JIT outcomes, statuses and applicable normalized ownership/cleanup observations; final packaged onboarding and capacity evidence |

The [UL contract](../compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md#exit-gate)
covers all currently enabled, production-reachable supported paths in its stated
scope, including managed closures, dictionaries, vectors and sums, finite
nonrecursive capability derivation and traceable downstream obligations. Its
dynamic dictionary firewall remains in force. A scalar implementation slice is
an increment. A narrower public guide cannot close that exit or disable paths;
any proposed admission restriction needs its owning contract/owner disposition
and an actual fail-closed boundary before relying on it.

Unrestricted scalar products supply no automatic linearity violation. Capabilities
derive from semantic models, structure and callable protocols; a capture alone
does not make a callable linear. An interface withholding duplication does not
assert that every inhabitant intrinsically forbids it. If no admitted restricted
case is available, extend through a properly selected case or explicitly justify
a narrower public demonstration mix without claiming the missing capability or
waiving mandatory UL work.

For an intended successful managed-callable example, identify the actual source,
builtin or generated guarantees supporting invocation, captures, escape and
duplication. A callable signature, successful EA or Open topology alone settles
neither the permission nor the eventual UL verdict. Check declared guarantees
before attempting stronger inference. A valid permission change can preserve
operational identities yet change a requested use's verdict; retain that pair
and a provenance-only control without inventing public introspection.

Checked overflow may be reported as the declared host `LoomStatus`, with later
work suppressed and applicable cleanup. Source catch syntax or a `Result`
wrapper is a separate capability, not a prerequisite created by the word
"handling." Resource protocol completion requires its authorized semantic rule;
raw physical deallocation is not a substitute.

Use independently specified source expectations as well as interpreter/JIT
agreement: both engines can agree on the same incorrectly lowered program.
For the admitted cases, distinguish operand order, capture versus argument,
ordered failures and distinct resource lifetimes. Include the separate Cat
evaluator comparison where the selected profile supplies it. A stopped run or
balanced total alone does not satisfy completed outcome/lifetime evidence.

Compare permitted ownership/lifetime relationships, not raw addresses or equal
retain/release instruction counts. Equal totals cannot hide a wrong resource,
early discharge or borrow outliving its root. Distinguish argument preparation
from committed call entry: the same failure status before versus after entry
can leave different discharge responsibilities, without rollback of reached
effects. Closure preparation/publication requires the same distinction.
Where the selected interface permits a callable to outlive invocation, retain
both capture and code-artifact lifetime; do not add an escaping-host API for a demo.

The selected ABI must preserve every host-result sentinel on recoverable failure,
publish only successful results and transfer exactly their host ownership. Pair
failure with successful publication/cleanup. Existing single-result tests already
cover part of this obligation; add a discriminating missing case rather than a
duplicate. Runtime threading/reentrancy follows its ABI profile, independently
of compiler build jobs or analysis parallelism.

### 2.3 Safe parallel preparation and deferred work

Prepare one bounded downstream correspondence inventory while upstream work
continues: semantic obligation -> existing physical plan -> consuming validator
-> concrete unresolved interface. Check representation, ownership, SSA/LIR,
legalization, JIT and host boundaries using existing evidence. Do not fabricate
`UsageAudited` artifacts or source-to-native output to perform that inventory.
An early internal package rehearsal can expose missing runtime files and private
checkout paths; label its incomplete behavior and do not count it as Foundation.
The final approved payload still needs its own clean-environment test.

Select four correspondence questions: transferred versus additional ownership;
ultimate semantic borrow root/projection versus physical lifetime root;
obligations still owned at each failure exit; and atomic semantic loop rotation
versus physical backedge transfer. For each, bind producer meaning/identity,
existing representation, actual consuming validator and any unresolved mapping.
Physical BorrowRootId/address/Release never supplies missing semantic authority.
Retain predecessor/root/ownership correlations at joins; swapped associations
with identical sets and counts are a required negative discriminator.
Locate the exact W0-RT0 baseline/profile and applicable evidence before target
signing relies on it; preserve existing acceptance separately from current
applicability and new test execution.

Keep three configuration claims distinct: Loom's checked `OriginalRetained`
disposition, native backend optimization settings, and the build profile of the
Rust compiler executable. Pin the latter two from the selected source/build
recipe; this plan asserts no current backend default. The O0 path should avoid
optional search initialization where source inspection proves that safe, while
retaining required validation and the exact audited, target-bound input through
the canonical optimizer boundary.

Applied optimization, local-algebra/generic expansion, Lean import, alternate
backends and research mechanisms retain their own later selection conditions.
They are not first-release prerequisites merely because their designs exist.
Independent documentary work may proceed within its scope without consuming
the active compiler implementation/review bottleneck or adding release promises.

## 3. Disclosure boundary

This is a candidate boundary for later exact approval, not an approved public file
allowlist. Unclassified material stays private. Even a language chapter can expose
future semantics or implementation strategy; “Volume I” is not a release filter.

| Candidate public material, within the selected release | Private by default |
| --- | --- |
| Tested compiler binary, required runtime/library files, version and checksums | Compiler source; developer builds, symbols and source maps; unneeded future machinery |
| Supported syntax and complete user-observable meaning, including relevant failure, effects, cleanup and limitations | Future-profile specification, research directions and unreleased capabilities |
| Getting started, tested examples, small supported library reference | Recovery/history corpus, development logs and internal review packages |
| Evidence-backed user-facing compiler contract, supported platforms/modes and a useful high-level outline | Detailed phase/typestate contracts, identity encodings, authority-transfer and optimizer algorithms |
| Reviewed public design notes explaining necessary externally visible decisions | Full ADRs, rejected alternatives, internal counterexamples and adversarial infrastructure |
| Selected conceptual explanations necessary for advertised capabilities | MasterGraph/SSG/PSG implementation and storage design; SRE, MAE and LoomLab internals |

Private mechanisms cannot justify an incomplete or misleading public contract.
Readers still need all conditions that change the meaning, acceptance or observed
outcome of advertised programs. Withhold the capability if its necessary public
explanation is not approved; do not quietly remove a caveat to make it publishable.
Binary-only delivery is not a secrecy guarantee. Published semantics and shipped
behavior also disclose information. Do not sacrifice required checks or useful
user diagnostics merely to remove implementation detail.

## 4. One internal corpus; reviewed release projections

Retain the full linear two-volume specification and private ADR corpus internally.
Build a reviewed public projection from that corpus rather than a separately
maintained sanitized specification fork. The existing guide, suite ZIPs and
review handoffs are **not approved public projections**.

An initial manually curated export can suffice if it has an exact allowlist and
binding manifest. Automated projection is a proposed later tooling increment,
not implemented by this plan. Keep disclosure metadata separate from normative
profile/applicability metadata: confidentiality is not semantic authority.

For each candidate section/file, a future inventory should identify its source
revision/anchor/hash, purpose (language contract, compiler contract, implementation
or research), disclosure status (private/unreviewed, candidate public, approved for
a named release), relevant release claim and required explanatory dependencies.
“Candidate public” is never export permission. Exact approval binds public
postimages and the final bundle, not merely a mutable source pathname.

The projection review must preserve complete definitions, assumptions, exceptions,
outcome distinctions, examples and claim qualifications. Dependency closure does
not authorize automatically copying private dependencies. If a dependency is
private, supply a separately reviewed faithful public explanation, obtain explicit
disclosure approval, or omit the affected capability. The public reader must not
need an inaccessible internal document to interpret an advertised guarantee.

The private derivation manifest can retain internal paths and mappings. Its public
counterpart should contain only approved release identifiers, public artifact
names/hashes and public links. Inspect the rendered pages and the finished archive,
including comments, embedded metadata, generated indexes, links, filenames and
assets; a scan of visible Markdown text is insufficient. An allowlist checker
can prove membership/hash/link properties, not the absence of all inferable secrets
or the semantic adequacy of an edited explanation. Those need scoped review.

## 5. Before any public upload

This checklist implements the packaging direction; it is not a new compiler gate
registry or evidence that any item has passed.

1. Pin the actual release binary/build inputs, supported platform/mode, selected
   claim and its completed applicable evidence. Run meaningful positive and
   negative examples and onboarding against the exact distribution payload on a
   clean supported environment, without the repository, Cargo, private paths or
   developer-only runtime files. Exercise the documented command and host-status
   behavior; do not preselect a version, filename or execution mode by example.
2. Choose distribution terms and check third-party notices/redistribution needs
   for the actual bundled payload. This plan makes no legal eligibility claim.
3. Enumerate the minimum shipped files. Review binaries and package contents for
   debug/source-path leakage, embedded internal material and unnecessary features.
   Retain private diagnostic symbols where needed. Test after final stripping or
   other packaging transformations; any later byte change needs updated binding.
4. Approve the public projection, claims, examples, release notes and posts. Bind
   hashes/version identities to the final artifacts, after signing if signing is
   selected. Checksums establish byte identity, not publisher authenticity by
   themselves; authenticity and signing choices remain to be decided.
5. Reopen the exact archive and inspect the actual public rendering and links.
   Public download pages, issue templates, CI artifacts and repository history
   count as disclosures too. Use a separately scoped distribution location; never
   turn the development repository public as a shortcut.
6. Obtain the owner's release/publication go-ahead for those exact materials,
   recheck community rules, then publish the appropriate round. Collect feedback
   before selecting the next iteration; no posting or monitoring is scheduled here.

## 6. Open choices and the next bounded delivery

The sequence and confidentiality preference are recorded; the exact first subset,
release date/name, platforms, distribution host, terms, signing/authenticity method,
public technical detail and section-level disclosure approvals remain open.
This documentary correction establishes no compiler or release readiness.

The immediate compiler handoff is the existing CM completion package and its
pending source-bound dispositions, alongside the bounded capacity result; reuse
the completed matrix rather than rerun it because release prose changed. EA and
the eligible migration slices follow their own evidence and authorization. Before
the first relying UL scope decision, turn section 2.2's candidate into a concrete
owner-reviewable grammar/elaboration/coverage selection, with exact expectations,
exceptions and thresholds. Keep that selection on these existing planning and
conformance surfaces. Attach estimates to the next concrete implementation gaps
as they become known; no fixed release date is inferred.

For the eventual public explanation, preserve the purpose of Loom: programming
through explicit mathematical structure and composition. Tie that account to one
useful example the released subset actually executes, a nearby invalid variation
when its real permission rule is expressible, and documented result/failure
behavior. Describe the AI-assisted Rust development factually. Do not claim
universal correctness, automatic algorithm discovery or delivered Lean import.
Initial feedback can focus on reproducible bugs, examples, documentation and
syntax tooling under the public contract. Source-library contributions need their
admitted features; compiler-source, Lean and backend recruitment are not automatic
disclosures or commitments. Prepare only the first round's exact materials once
they can describe real supported behavior.

Basis: the owner's publication-order/confidentiality direction, the three
September 12 advisory discussions, the selected current contracts/registry and
the exact completed CM review-package records. The original proposal's stale R1
repairs, seven-day schedule, blanket backend readiness and open-source recruitment
assumptions are not retained. The two reviews inform the bounded correction;
their advice is not gate acceptance or semantic adoption. Live community rules
and any external claims must be checked before posting.
