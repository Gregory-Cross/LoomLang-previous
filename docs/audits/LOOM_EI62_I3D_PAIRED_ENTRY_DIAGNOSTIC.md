# EI62 — I3-D paired-entry diagnostic

Date: 2026-09-28. Status: targeted diagnostic executed; two V4 route discrepancies
observed. The complete I3-D operational-equivalence projection and gate remain
unimplemented. EA-4-A/B/C retain their accepted bounded private scopes.

## Accepted predecessor and task scope

The owner accepted EI61 inventory
`38e2eab80dde04cac44f78062799b47835f34efebc7bad7c927b56beff994007` and cleared
EA-4-C's review. [The acceptance record](LOOM_EI61_PRIVATE_EA4C_FINAL_VALIDATION.md#source-review-acceptance-and-continuation-2026-09-28)
governs that checkpoint. The supplied I3-D handoff requested an early paired
checked-negation cycle and warned that V4 could reject before comparison.
The owner also requested targeted testing during ordinary development rounds.

This change factors the existing `checked_cycle_with_caller` recipe into
`checked_cycle_source` and adds one observation/custody probe in the existing
publication tests. Only two Rust test files change. Production V4 code and the
accepted private V5 implementation remain byte-identical to EI61.

## Observed native outcomes

| One shared source recipe | V5 private route | V4 route | Operational comparison |
| --- | --- | --- | --- |
| Empty | Finalized, zero definitions | Finalized | Not run |
| A checks negation then calls B; B calls C; C calls A | Finalized, three definitions | Rejected at EA-3E | Not reached |
| Same cycle with an acyclic caller | Finalized, four definitions | Rejected at EA-3E | Not reached |

Both V4 rejections returned:

```text
Propagation("EA-3E-B production projections differ from retained EA-3D authority")
```

This is the display payload of `EndpointPropagationError::ProductionSemanticDrift`
wrapped by the actual `resolve_ea3e` transition. Both cycles passed V4 callable
materialization, preparation/resolution and EA-3D before this rejection; EA-4
was not entered for either rejected route. The empty positive reached both
finalized owners.

The test verifies V5's retained complete known failure membership, its final
program/manifest bytes and work counters across V4 execution, release of C's
temporary/retained payload on recovery, and original custody. It preserves both
successful final owners until observation and preservation checks finish.

## What the probe does and does not establish

Each case constructs one raw module and clones that unproved input before either
route derives authority. Both branches use the existing synthetic typed-source
helper; V5 uses the already accepted fixture ingress with explicit ordinals.
The V4 branch invokes the actual CallableMaterialization, preparation, EA-3D,
EA-3E and EA-4 transition functions. No V4 counterpart is made from V5 records.

This is not proof that the synthetic cycle enters V5's production source-authority
entrance. It does not establish the complete cross-version definition/member/use
correspondence. Counts and intentionally different program identities are only
observation controls. No migration normalizer or complete canonical projection
comparison was implemented; comparison work/interrupt accounting remains future
I3-D work. The probe is asymmetric: known V5 controls must succeed before V4 is
attempted. A passing diagnostic test is not a passing migration gate.

## Owning source trace and next work

The supplied source hypothesis is consistent with the observed rejection.
`effect_endpoint/propagation.rs::build_refined_projections` locally scans the
ordered failure expression. `effect_resolution.rs::recursive_projection` retains
empty-body recursive markers; complete recursive membership is carried by the
checked equations and failure index. `validate_production_identity` requires the
projection's summary, completeness and failure membership to equal retained
EA-3D authority and can emit this error. The generic error identifies the
preservation boundary; this probe does not instrument which individual comparison
operand first differs.

The next owning investigation/correction must close V4's failure projection and
its later completed-behavior checks without weakening accepted V5 closure,
bypassing the guard, fabricating a counterpart or dropping these cases. Keep any
V4 correction separate from the migration projection's semantics and evidence.
Then continue I3-D's typed borrowed views, exact bidirectional correspondence,
structural recursive/control normalization, endpoint knowledge states, ordered
expressions, failure closure and final dispositions under the existing contract.

## Targeted verification

Executed inventory: `68f7d6a81253e55310ccb0cd37fdcec992528c9be4ec975526569eb30897324d`.
GNU Rust 1.96.1, opt1, assertions/overflow checks, two build jobs, offline locked
dependencies, serial tests and the existing 512 KiB test stack were retained.
The first compile check found one diagnostic helper import error; that failed
log remains evidence. The corrected compile check passed. A fresh source-bound
library test executable then passed these selected groups:

| Group | Result |
| --- | --- |
| Paired entry diagnostic | 1 passed; 3 paired cases; 2 V4 rejections |
| Private EA-4-C | 18 passed |
| Private EA-4-B | 20 passed |
| Legacy V4 EA-4-C | 28 passed |
| I2-P-A | 152 passed; 1 ignored |
| Production preservation | 1 passed |
| Formatting and working diff whitespace | Passed |

Groups overlap; do not sum them as unique tests. Command/log hashes, fresh Cargo
artifact, executable SHA and test enumeration are checked in the external
`i3d62/verification-summary.json`; raw observations are in
`i3d62/focused1/test-i3d_.stdout`. Evidence is retained under the current chat's
external visualization workspace, not the migration archive.

All-targets and all-features were deliberately **not run** for this test-only
diagnostic round. The manual admission probe, all-feature compile, specification
manifest and HEAD whitespace checks were not rerun. Existing ignored tests and
historical nonpasses are not converted into passes. The complete implementation
review matrix remains required when I3-D reaches that checkpoint, rather than
on each exploratory iteration. Internal source scrutiny is not external I3-D
acceptance.

After execution, only this audit, the roadmap and active brief change. The final
documentary delta binds unchanged native inputs. HEAD, the real index, Cargo.lock,
the accepted EI61 archive and migration preservation material remain unchanged.
No commit, push, freeze, public publication or I3-E cutover occurred. EI53, both
real large routes and completed-route capacity remain separate and open.
