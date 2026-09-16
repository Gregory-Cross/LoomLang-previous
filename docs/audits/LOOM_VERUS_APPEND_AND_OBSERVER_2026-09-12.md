# Verus append proof and real observer regressions

Bounded follow-through to the [charge pilot](LOOM_VERUS_CHARGE_PILOT_2026-09-12.md).
This is neither integrated-compiler formal verification nor permission to remove
tests or advance production V4. The original pilot and its evidence are preserved.

The subsequent two supplied reviews accept the bounded early entry and three
observer regressions on their exact delivered subject. They identify repeatability
defects in the external proof runner/classifiers, not invalid supplied runs. See
the [proof-target and tooling follow-through](LOOM_VERUS_PROOF_TARGETS_2026-09-12.md)
for the hardened route and remaining proof/initializer boundaries. Historical
assert-based scripts are retained as evidence, not recommended acceptance tools.

## Proved property and trust boundary

The exact extracted `reconstruction_append` body now has a checked normal-return
contract: success returns exactly the old byte sequence followed by the supplied
sequence, charges exactly ReconstructionWork and aggregate, and preserves every
other counter and limit. A charge rejection preserves the entire destination and
meter and returns the original ordered resource error. There is no added
`current <= limit` or positive-length precondition.

Verus reports eight verified functions and zero errors: four extracted production
functions (append, charge, getter, setter), one new sequential harness and three
derived Clone implementations. This extends the earlier six-function experiment;
it is not eight additional compiler functions. The harness calls append twice and
characterizes preservation of earlier successes and direct-meter retries. It is
not a production observer implementation.

The parent rechecked exact source/body correspondence, the unchanged kernel/spec
prefix, all three mutation contracts and decisive diagnostics, and reran the
positive proof. Append-before-charge, swallowed rejection and wrong appended bytes
each fail append's postconditions. A modularly verified caller cannot make a
mutant crate valid when its callee proof failed.

Unchanged destination and meter on rejection does not itself prove absence of
temporary work before rejection. The actual extracted body charges before its
append; that ordering is supported by exact-body inspection/correspondence, not
by a general event-trace or allocation theorem. The direct meter's retry theorem
and the sticky observer's callback tests remain distinct.

Allocation success, panic/abort freedom and termination are not proved. Pinned
vstd supplies assumed `Vec::extend_from_slice`, slice/sequence views and primitive
clone specifications, in addition to the prior arithmetic/Result assumptions and
admitted identity-conversion lemma. The target introduces no assumed body, axiom,
admit or executable verification-only branch. Toolchain versions remain those of
the isolated pilot; Loom's Rust toolchain and dependencies are unchanged.

## Real-code regression boundary

Three additive `i2pa_observer_` tests exercise the actual observer and append/clone
callers with explicit test callbacks. All original observer source bytes and six
earlier tests are preserved. The new cases establish:

- a successful read authorization remains charged when write authorization fails;
  no destination change or Clone occurs;
- handles cloned before or after failure share the original failure, and retries
  through `charge` neither call the sink nor perform the protected append/clone;
- a fresh observer succeeds independently and preserves the destination prefix;
- checked arithmetic at `usize::MAX` and both callback-failure variants preserve
  the first recorded failure and its exact payload.

These tests intentionally do not assert global terminality: successful `add` and
unequal-length comparison fast paths do not call `charge`. They are not a formal
proof of Rc/RefCell/callback code or of the meter-to-independent-census adapter.
One rejected meter charge is atomic; a transaction's earlier accepted charges are
not thereby rolled back.

## Verification policy and next use

Use proofs for high-leverage invariants and their real consumers, not raw proof
counts. Correct accounting arithmetic does not establish that the supplied census
covers every retained record. The initializer resource-bound analysis remains a
separate source/representation obligation.

No tests were deleted. Reconsider a narrowly redundant unit test only after binding
the actually shipped code to its proof, reviewing the specification and trust
boundary, checking mutation sensitivity, and mapping the exact test obligation.
Integration, source-language expectations, configuration, runtime/toolchain and
failure-path tests retain distinct purposes. Full default/all-feature matrices
remain owner-deferred during bounded development, not waived final gates. Focused
source-bound execution is the current time-saving mechanism.

External checkpoint: `ei14` under the existing September 9 visualization workspace.
Its `parent-proof-check.json`, `parent-mutant-correspondence.json` and
`append-proof/evidence.json` bind correspondence, commands, tool/source hashes and
raw diagnostics. New proof source SHA256:
`17d8c1ff363364325dc2791d4c81d6f675454451b816e2471b7a965fe728d7ad`.
Production P source SHA256 remains:
`2161bb99324f8b80c6bb86d41058297153a2cb8f7c90932d02bf53f84e641f4e`.

The default edit profile passed 87 unique library tests, with one manual probe
ignored: nine observer tests, the `i2pa_` selection and sixteen initializer-entry
tests (overlapping observer names counted once). Formatting, `cargo check --tests`,
test build, enumeration and scoped whitespace checks passed. These commands took
about 4.8 minutes in total, including the 69-second library build; this is measured
command time, not the whole task's duration or a forecast for other runs.
The final inventory and raw results are in the checkpoint's source-bound
completion receipt. Earlier full-suite and acceptance records are not transferred
onto the changed test source.
