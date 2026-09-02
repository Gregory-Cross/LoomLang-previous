# UL-CM-I2B-C-R1 Freeze Record

Status: approved and frozen after bounded source-package verification.

## Reviewed authority

| Item | Identity |
| --- | --- |
| Original I2B-C implementation | `e3382e917f22960951f71e9df5bcc6bb076a422f` |
| I2B-C-R1 source and crucibles | `30e5a1a7f02f3841f8524d99e5abd1a611e32030` |
| Corrected implementation audit | `b91c30949ae14521b3e314f214eeb8fd0ca0d538` |
| R1 source Git blob | `58870228a15d1a9d71fab7d957c27cf5e225f8ba` |
| Freeze tag | `loom-v0.3.2-ul-cm-i2b-c` |

The exact source blob and `e3382e9..30e5a1a` patch were extracted outside
the Git worktree for adversarial review. The extracted Rust file hashes to the
same Git blob as the committed `30e5a1a` path.

## Source-level verification

The bounded review verified that:

1. reconstruction work is nonzero, checked, bounded, and charged by semantic
   family rather than once per reconstruction call;
2. each reconstruction charge contributes exactly once to aggregate work;
3. stored reconstruction readiness is compared with an independently
   remeasured walk;
4. candidate and closed-use no-common validators independently reconstruct
   semantic mismatch normal forms;
5. those validators do not call constructor-side mismatch-building helpers;
6. reminted tamper tests rebuild complete bytes and fingerprints;
7. all applicable resource domains have nonzero fixtures, exact-limit success,
   one-below rejection, and checked local/aggregate overflow coverage;
8. the 512 KiB late-failure test fails at the terminal V4 comparison after the
   native private root exists and drops temporary authority normally;
9. deliberately opposite V4/V5 orderings pass for ordinary and traversal uses;
10. production callable materialization, the pipeline, and EffectAudit contain
    no private I2B-C consumer.

## Regression record

| Gate | Result |
| --- | --- |
| focused I2B-C | 19 passed |
| complete private handoff | 51 passed |
| callable materialization | 107 passed |
| all targets | 1270 library + 1 binary + 2 negative-ABI passed |
| all-feature library | 1668 passed, 1 ignored |
| LIR golden | 24 passed |
| native JIT | 67 passed |
| doctests | 6 default + 11 all-feature passed |
| all-feature check | passed; pre-existing warnings only |
| formatting | passed |
| specification manifest | passed |

## Reconciled unrelated edit

The pre-existing unstaged edit to
`docs/audits/USAGE_LINEARITY_CM_I2B_C_REVIEW_INPUT.md` was not absorbed into
the R1 commits. Its complete edited bytes and patch were preserved outside the
worktree before restoring the tracked file. The preserved edited file has
SHA-256:

```text
CA99606B4AC3BF709FF2F9E111F205B90A0A71B2000B053CAC514E5C5BDE38D7
```

## Frozen boundary

```text
UL-CM-I2B-C-R1:                    APPROVED / FROZEN
Further I2B-C repair:              NOT WARRANTED
CallableTopology V5 publication:  NOT AUTHORIZED
EffectAudit migration:            NOT AUTHORIZED
UsageLinearity:                    NOT IMPLEMENTED
Target/backend phases:            SEALED
```

This freeze does not authorize I2B-D implementation or any production V5
cutover.
