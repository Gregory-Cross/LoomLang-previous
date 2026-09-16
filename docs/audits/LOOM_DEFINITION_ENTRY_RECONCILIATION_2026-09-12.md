# Definition-entry / source-application reconciliation

Status: **five-path Closure repair accepted by both supplied reviews and integrated;
distinct initializer code-entry requirements owner-selected; early sealed local
projection implemented; full initializer encoding successor and eventual patch
still require separate review.** The owner selected
option 1 after the source trace exposed the callable-permission mismatch.
The integrated Closure repair changes production semantic derivation and the
private I1 consumer. The later [early initializer increment](LOOM_EARLY_INITIALIZER_ENTRY_2026-09-12.md)
adds only the borrowed semantic relationship and sealing postconditions, not
initializer I1/B/D/P admission or a frozen-contract edit.
Original-subject [CM completion](LOOM_CM_COMPLETION_ACCEPTANCE_2026-09-12.md)
is accepted and is not reopened by the private-entry findings.

The diagnostic and scratch sections retain their original execution state.
The later review/integration section records the current delta; neither old
test receipts nor original-subject CM/R1 acceptances silently move to new bytes.

## Preserve three relationships

| Requested authority | Exact relationship | Must not substitute |
|---|---|---|
| Initializer execution | Exact initializer owner; zero logical arguments; categorical `Unit` input; exact semantically derived output, e.g. `Callable(A,B)` | Generated helper, returned callable invocation, or an invented explicit Unit argument |
| Produced callable invocation | Construction-specific callable authority; environment-free domain `A` and result `B` | Initializer acquisition or permission to invoke/duplicate/escape |
| Helper body entry | Exact helper owner; hidden environment plus whole logical argument objects | An environment-free protocol mistaken for a body ABI |

Retain `user_parameter_count` as source-declaration metadata. Monomorphization
can classify a Curry/Fix root as `GlobalInitializer` without changing that
recorded arity; execution arity is a different fact. The initializer's exact
whole callable result receives the existing generated `Produced` result rule,
not borrowed-result, usage or invocation permission. No change in initialization
timing, evaluation frequency, caching or acquisition effects is proposed.

## Confirmed boundary defects and evidence

1. **Initializer execution entry missing.** `semantic_signature::Derivation::new`
   derives `Unit` input, but `build_callable_signatures` publishes definition
   protocols only for Function/Closure. Private I1's
   `derive_protocol_relations_observed` and `derive_definition_usage_observed`
   require an entry for every owner. The existing eight-source census observes
   four V4-accepted cases stop on the first lookup; this is not a resource or
   semantic-invalidity verdict.
2. **Environment removed twice.** The producer already publishes an
   environment-free Closure domain. I1 `logical_parameters_observed` then asks
   for `user_parameter_count + 1` slots and skips the first. A scalar rejects;
   one product argument can lose a real component.
3. **Producer changes product grouping.** `Derivation::callable_type` and final
   publication recursively flatten products, remove the environment, and repack
   left-associatively. `I64 × (Bool × I64)` becomes `(I64 × Bool) × I64`.
   This changes the exact semantic object and logical boundaries; physical
   flattening or equal component counts cannot justify it.

External `entry0912/probe-r1` binds a default-library test build, exact source
postimages, seven enumerated tests, raw output and retained executable. Only
external test modules/projections were added; repository production Rust is
unchanged. **One control passed, six expected-invariant tests failed; exit 101
is preserved as pre-repair evidence, not a passing regression suite.**

| Probe | Observed result |
|---|---|
| Direct function, one whole product argument | Control passes |
| Closure producer, one nested product | Grouping changes; fails |
| Closure producer, two parameters with product-valued second | Parameter boundary changes; fails |
| I1 consumes environment-free scalar | `InvalidSourceApplicationConvention`; fails |
| I1 consumes one `I64 × Bool` argument | Returns `[Bool]`; fails |
| Environment removal before/after substitution | Produced callable types differ; fails |
| Real inference/publication → I1, nested-product closure | Derived result keeps `I64 × (Bool × I64)`; published domain regroups; I1 returns `[I64]`; fails |

The final probe builds a MonoCat graph with a no-capture Curry, one-argument
Closure body `CatSnd`, and an initializer evaluating the nested-product
argument. It calls actual `derive` with no supplied concrete signatures or
manually populated `by_definition`. The first six tests exercise actual Rust
helpers with explicitly constructed derivation inputs. Neither set establishes
parsed-surface reachability, whole private V5 admission, or native execution.
No full default/all-feature suite ran for these diagnostic additions.

Probe source manifest SHA-256:
`71a270cdba8cc2c6f11e1ef9f0bf6c429fedd8086a75477a096f3ac88ab253fd`.
Retained executable SHA-256:
`0dcd4cf16e5d7d6a8ec0507aac24eb74ab9c079bd101321419f7d1883f1e1561`.
Current inspected repository inventory:
`298bb41c08d932ccd30ce806a08b44303ceb4a8bc4acdeec2a8a91a1d5e12f9c`.
These are different subjects from the accepted original CM inventory.

## Bounded producer/consumer proposal

Prefer a **validated, role-specific definition execution-entry projection**
from the existing semantic derivation, while retaining the current
invocation-protocol mapping for its physical readers. It must bind exact owner,
source declaration/provenance, zero-argument execution convention and derived
result, and be consumed by I1's owner/usage derivation. A projection is not a
helper alias, omitted owner record or second semantic inference engine.

An alternative is extending existing storage with explicit role-indexed queries.
That remains viable if the impact map below is satisfied without making
execution entries callable-value entries by accident. Do not choose a universal
new IR, call kind or mandatory duplicate table merely to represent these roles.
The recommendation concerns authority separation; exact storage/API design is
part of the bounded successor proposal, not pre-adopted here.

For Closure domains, recover exactly the producer's `n + 1` **packing-spine
slots**, validate/remove only the environment slot, and repack the `n` whole
parameter objects. I1 then splits the environment-free domain into exactly `n`
slots, without skipping. Preserve zero arguments versus one Unit, one product,
and multiple parameters. Inspect the related `closure_capture_type`,
`constrain_call` and fixture-constraint uses of flattening for this boundary;
do not indiscriminately replace unrelated physical flattening.

## Finite impact map

| Consumer | Required disposition before production implementation |
|---|---|
| Semantic publication/postconditions/fixture validation | Validate exact initializer output and zero-logical-input relationship; do not relax missing/foreign/contradictory authority checks |
| I1 protocol relations and definition usage | Exact owner/declaration, environment-free logical slots, retained source arity, dense ordinals and exact generated result authority |
| I2B subject requirements, meets and prospective topology | Reconstruct profile/result/declaration authority and exact application matching; no copied producer answer as independent expected evidence |
| `representation_classifier.rs` `by_definition` reads | Domain supplies physical user parameters; only Closure adds hidden environment. Output representations remain separately derived through `outputs_by_definition` |
| `ssa_lowerer.rs::declare_functions` | `abi_by_callable` and the callable table currently allow one exact ABI per interned protocol. Preserve complete ABI equality; equal semantic content is not equal owner/body role |
| Closure construction in SSA | Resolve the closure plan's exact helper, never initializer execution authority |
| Indirect SSA application / marshalling / result annotation | First matching definition supplies ABI metadata, not called code. Actual code is separately loaded from the environment. Current exact ABI equality makes matching definitions interchangeable for these marshalling fields only |

Adding initializer invocation-table entries can collide with a helper's equal
semantic protocol but different hidden-environment/result-ownership ABI. The
existing guard **rejects**, not silently overwrites or calls the wrong target.
These proposed mixed-role collisions have not been executed. Semantic derivation
already adds a Closure carrier whenever its entry table is nonempty; do not
claim that normal producer extension necessarily causes `MissingClosureCarrier`.
It can still change carrier allocation and identities. A scalar-only control
should test the selected policy, not assume a currently demonstrated rejection.

## Canonical successor and verification boundary

The [I1 contract](../compiler/USAGE_LINEARITY_CM_HANDOFF_IMPLEMENTATION.md)
requires exact ordered domains and declaration/content separation.
[I2B-D §3.1](../compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md)
already distinguishes owner code entry from callable-value authority.
[I2-P-A §4](../compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md)
freezes nested I1/I2A/I2B domains and bytes. Restoring the intended convention
does not itself authorize silently reinterpreting those frozen bytes.

Before production edits, select a bounded successor that names:

- the role-specific producer/consumer contract and exact owner bindings;
- affected protocol census/content, convention/profile/result bytes, I2B
  requirements/meets, topology and reconstruction witnesses;
- which unchanged subjects retain exact bytes, and explicit version/migration
  treatment wherever they cannot; no pre-acceptance of changed identities;
- newly admitted initializer cases and separately retained ingress gaps;
- the applicable source-bound CM/EA delta assessment and final verification.

Keep all eight source cases. Add actual producer-to-consumer owner substitution,
zero/Unit/product/multiple-argument, scalar/nested-product closure, substitution
order, missing/foreign authority and mixed-role ABI controls. Require positive
entry/domain/result relationships, not merely a later error. Preserve strict
resource/pre-effect/overflow controls and production's UsageLinearity cutoff.
Later native integration stays in W1-NATIVE; no backend rewrite is authorized.

The immediate independent work is V4-bound EA revalidation. The selected
private-entry capacity corpus is not a signature-contract decision or permission
to implement this proposal.

## Authorized continuation: executed closure candidate

The external `entryfix0912/source` candidate changes the producer's
`closure_capture_type`, `callable_type`, `constrain_call` and final publication
to use one arity-directed body-spine decoder. It removes exactly the hidden
environment and preserves each whole parameter object. Private I1 now reads
exactly `user_parameter_count` environment-free slots for Function and Closure.
The helper rejects a missing/nonbinary packing spine or a non-environment head.
Unrelated physical/bootstrap hint flattening is unchanged.

All seven unchanged pre-repair probes now pass. The semantic-signature module
has 25 passes including those seven, and the direct I1 test module has 37:
**62 unique selected tests, no failures or ignores.** The seven-probe separate
invocation repeats tests; it is not seven additional unique regressions.
This is a default-library scratch build, not a full suite, parsed-source
integration, native execution, initializer admission or independent acceptance.
The expanded first-run private-handoff checks preserved exit 101: 61 passed,
one failed and one manual probe was ignored. `cargo check --tests` passed.
The failure was `i2pa_seven_call_kinds_and_three_relation_domains_remain_distinct`
at its current-closure case, with `ProspectiveTopology(ApplicationMismatch)`.

Exact bindings:

- Repository preimage inventory:
  `e1905c74e90420cfec1c2a3604cd4b454cc6b64f98b2c27ce4a1f0abac53c96d`.
- Candidate source manifest `entryfix0912/candidate-r1/source.json` SHA-256:
  `d0bef9efa1453a71ba38cd3e849dc7d681e37437ca627e311874f24301fe650f`.
- Retained candidate executable SHA-256:
  `c6e45af1b3770807a5c744392d8778f66bfcb11a45516d1434b9a7cae740c597`.

That first candidate has four postimages: two production files above, the test-only
projection wrapper in `callable_materialization.rs`, and seven probes in
`semantic_entry_review_probes.rs`. Original pre-repair failures and postimages
remain retained. No existing expected identity bytes or handmade fixtures were
rebaselined to obtain those 62 passes.

### Final scratch candidate, R2

The failed test's `current_closure_fixture` manually published the **body**
environment-plus-argument product as its callable invocation domain. The R2
test-only correction publishes the scalar argument domain while retaining the
environment-bearing body input in every affected node signature. This restores
the real producer convention; it does not relax application equality or replace
an expected error with success. All six uses of that fixture are covered by the
complete 68-test direct topology module. The failure and first-run postimages
remain intact.

Three additional tests cover Function/Closure zero arguments versus one Unit,
several whole parameters including nested products and Unit, and rejection of
missing/nonbinary spines or a wrong environment head. The original seven probes
remain unchanged. Final groups: 28 semantic-signature tests (including all ten
probes), 37 direct I1 tests, 68 direct topology tests, and 62 passing I2-P-A tests
with one existing manual probe ignored. After removing overlap, **156 unique
tests passed, one was ignored, none failed**. `cargo check --tests` passed;
compiler warnings are retained (77 library warnings and 27 library-test warnings,
19 duplicates), not suppressed or claimed absent. Neither full default nor
all-feature tests ran; this remains the bounded edit profile, not submission or
independent review acceptance.

The final candidate adds the fixture correction as its fifth changed path.
`entryfix0912/CHECK_RESULTS.json` binds all exact test names, source, first failure,
postimages, logs and patch round-trip receipt. Final manifest SHA-256:
`a81baab93d8b54108fa247735a849bb65d2c21e4eade35677c138ce750820994`.
Retained executable SHA-256:
`39c3cfcf0f47a0dd8db51d01b79ab88443c23d868bc22db89a871e36dd31d939`.
The five-path `closure-candidate.patch` SHA-256 is
`f4d71ace64fefe68f3ca261e30647b990c6010da562b56e450cefa37cdac2434`;
forward and reverse application reproduce every corresponding post/preimage.
At completion of this scratch run the candidate was not installed. It was then
packaged in `LOOM-ENTRY-RECONCILIATION-REVIEW-2026-09-12.zip`, archive SHA-256
`bd150397deee1eb471f95618a1c451155abc796a6890515ea54a70c906bf4311`.
The later integration below does not rewrite that immutable evidence.

## Supplied review acceptance and bounded integration

Reviews `6d63536d-2764-43dc-8eab-bc24a8ae0051` (repeated byte-for-byte in
`831235b1-1301-4197-8653-72665ee5af1d`) and
`49781a13-1bc1-459a-82fd-69a666916cf3` accept the exact five-path Closure repair
for its bounded source scope. Both checked the source/patch bindings and retained
156-pass/one-ignore evidence; neither reran Rust or the full submission matrix.
Their clear integration recommendation is executed under the owner's standing
bounded-continuation instruction, not treated as initializer encoding approval.

`entryaccept0912/accepted-integration.json` records exact installation of all five
accepted postimages with every other source file, HEAD and real index preserved.
A separately recorded follow-up adds
`canonical_bytes_include_the_identity_domain_once_before_payload` and updates
two test-only projection comments now that those probes are retained in-repo.
The new test mints two different identity kinds from equal payloads, checks
complete domain-prefixed bytes, existing digest calculation and length framing.
The forced-digest-collision control remains separate. No encoding implementation,
fixture expectation or canonical snapshot is changed by that test follow-up.

The integrated default edit profile passed `cargo check --tests`, formatting,
the scoped five-path whitespace check and all selected tests. The repair groups
contain **157 unique passes and one ignored manual admission probe**: the former
156 plus the new canonical-byte test. Additional fresh checks passed 164 CM/EA
library tests and seven public-source integration tests; one library test overlaps
the repair groups. Total: **320 unique library passes plus seven integration
passes, one ignored**, with no final test failure. `checks-r2` and `consumers`
retain exact source manifests, enumerations, logs, commands and executables.
The first format check failed only on the new test's line wrapping; that failure
is retained in `checks`, followed by the corrected passing check, not discarded.

This is current-source default-feature edit/delta evidence. Full default/all-target,
all-feature, doctest, ignored-admission sweep and final review/firewall/compatibility
matrices remain deferred, not passed or waived. Existing compiler warnings remain
in raw logs. The immutable accepted CM/R1 nonzero command dispositions are not
rewritten, and current focused passes do not extend their acceptance to new source.

Initializer implementation remains blocked on concrete successor review; no
production V5, completed capacity or extended CM/R1 acceptance is inferred.
V4 EA's independent completion disposition remains a separate eligible task.

## Initializer successor: owner selection and concrete delta

Use the existing invocation protocol reference unchanged for genuine callable
invocation/construction. Represent an owner execution entry as a private sum of
that reference and a validated initializer-entry reference. This is a proposed
API shape, not a frozen Rust type or canonical encoding:

```text
DefinitionEntryRef = Invocation(existing protocol reference)
                  | Initializer(validated owner execution projection)
```

At the semantic boundary validate the local definition/root, execution role,
source arity, zero execution arguments, `Unit` input and whole derived output
inside the sealed semantic predecessor. Private I1 later binds that validated
relationship to its independently established stable owner and declaration.
No semantic publication depends on an identity constructed later by I1. Root
and definition outputs can have different local IDs with equal semantic content,
so comparing local IDs is not a semantic equality test.
The existing fixture validator skips definition-output checking when there is
no `by_definition` entry; it cannot certify this new projection unchanged.
No initializer protocol is appended to the callable-value table: representation
classification visits **every table entry**, even without a `by_definition`
mapping. Keep physical invocation queries and complete SSA ABI equality intact.

**Owner-selected decision:** give initializer execution a distinct code-entry
requirement. It does not establish first-class callable invocation, multiplicity,
duplication, discard or escape permissions. This is **absence of authority here,
not prohibition** of a result whose separate callable and usage contracts permit
those actions. Inapplicable callable fields must not receive guessed defaults.
The existing I2B
`i2b_subject_requirement.rs::mint_requirement_observed` unconditionally assigns
`Multiple`, `Borrowed` and `MayEscape` to callable requirements. Reusing that
constructor for initializer execution would silently assign those fields.
`Produced` describes the generated result relationship; it does not resolve
this permission question. The owner has now selected separation, not ordinary
callable fields on the initializer requirement. This decision does not change
initialization timing, repeated evaluation, caching, acquisition effects or
source-declaration arity. A distinct requirement is not a rule that initialization
runs once. Shared components or role-indexed storage remain permitted; neither
a duplicated table nor a universal new representation is required. The operative
owner instruction is retained in external `entryfix0912/owner-entry-selection.md`.
This semantic selection is not blanket approval of the eventual patch or changed
canonical identities, which still need their concrete separate review.

The bounded implementation closure is:

| Consumer | Required successor treatment |
|---|---|
| I1 owner protocol relations and definition usage | Consume exact entry variant; initializer owner is retained, not skipped; invocation local IDs still resolve through the original protocol map |
| I2A origin replay, `i2b_candidate_origin.rs` | Direct callable-origin matching accepts invocation entries only; construction matching remains construction-specific |
| I2B requirements, `i2b_subject_requirement.rs` | Replace unconditional owner `by_definition` lookup with validated entry matching; selected initializer requirement is separate from callable requirements and inherited construction authority |
| I2B-C meets and I2B-D prospective topology | Propagate selected requirement/result authority; code-target records, direct application and declaration bridges distinguish execution from invocation; reconstruction independently checks the exact owner/context |
| I1/P witnesses, both D family reconstructions, censuses and preconstruction | Bind new retained authority and exact version/count changes; charge source reads, retained/fresh canonical bytes, ordering and reconstruction before work under unchanged limits |

Keep canonical treatment explicit. Existing invocation/declaration bytes may
remain exact **only when their complete inputs remain unchanged**. A corrected
Closure domain, logical profile or dependent result/topology is a changed subject,
even if the enclosing grammar is unchanged. Initializer execution needs its own
versioned role identity with stable owner/declaration, producer rule, source
arity, zero logical slots, Unit domain and whole output. Local arena IDs remain
noncanonical. Enclosing owner-entry/census/aggregate encodings need an explicit
successor wherever their grammar or meaning changes; do not globally retag every
unchanged invocation identity merely because a new entry variant exists.
**Canonical-premise correction:** normal `I1Session::mint` stores
`domain || payload`, and `StableCanonicalIdentityV1::canonical_bytes()` returns
that complete buffer. D's `mint_observed` delegates to it. The digest remains
`stable_digest(domain, stored_bytes)`; repeated domain participation is existing
behavior and must not be removed. Nest the accessor's complete bytes with the
existing length frame, without manually prepending another domain. The prior
payload-only account in this document and the immutable review ZIP's cover was
incorrect. Test-only manually constructed scan identities do not redefine normal
minting. Explicit tags remain appropriate for actual alternative authority roles;
fixed-type domain-prefixed children do not automatically need redundant tags.
The frozen I2-P-A nested identities remain historical authority, not an implicit
approval of this successor.

### Concrete record and version proposal for separate review

The [initializer encoding proposal](LOOM_INITIALIZER_ENTRY_ENCODING_PROPOSAL_2026-09-12.md)
replaces the earlier incomplete layout here. It defines the local validated view,
later stable owner binding, application/outcome chain, record-family counters,
and per-envelope version proposals. It remains **unimplemented and unadopted**.
No new early stored table is required: prefer a private validated borrowed view
of the sealed semantic predecessor's existing definition/root/output facts.
An output lookup alone is not validation, and semantic publication cannot depend
backward on a later I1 identity. Fixture validation must establish the same
initializer relationship even when `by_definition` is absent.

The successor test plan includes freshly reminted inconsistent combinations of
individually valid owners/entries/requirements, repeated structural execution
occurrences, the real semantic producer without a callable-table shortcut,
same-size restoration mutations, empty initializer sections and invocation-only
capacity sentinels. Keep the eight source cases and distinct unresolved identity
ingress case. A changed grammar needs new exact-subject evidence; unchanged
numeric limits neither prove unchanged charges nor require old sentinels to
remain rejected. No quota increase, filtered-success corpus, V4 fallback,
production V5 cutover or capacity completion follows.

## Bounded delegation provenance check

The scoped search covered 21 retained workflow spools and the shared log.
The product-regrouping algorithm is already present in the exact September 9
signature-audit source. That read-only audit did not introduce it; whether it
missed an assigned obligation remains evidence-unavailable because the exact
original assignment and full delivery were not recovered in the bounded task
archive. Attribution/grade review stays pending with no deduction from suspicion.
The recent corpus/packet assignments did not cover a complete later producer
audit. External `entry0912/bolo` preserves inputs and dispositions; this is not a
primary-performance record or a blanket exoneration.

The later fixture compatibility failure received a separate bounded search over
28 retained log/spool inputs. No exact fixture/test-name or topology-path record
established an original assignment or delivery obligation. No subagent failure
or grade penalty is inferred; external `entryfix0912/fixture-provenance.json`
retains the evidence-unavailable disposition. This does not exonerate an unknown
assignment or turn root implementation work into primary-performance telemetry.

The canonical-prefix error is different: the exact `entryfix0912-successor`
assignment and retained first-delivery excerpt establish that the false
payload-only premise existed at subagent handoff. The available mint constructor
disproves it. `entryaccept0912/bolo-events.jsonl` records a confirmed material
unsupported claim and append-only same-scale reassessment; original records are
preserved. The packet reviewer had excluded source closure from its assignment,
so this is not charged as its missed check. The new canonical-byte regression
and corrected proposal address the technical issue without changing minting.
