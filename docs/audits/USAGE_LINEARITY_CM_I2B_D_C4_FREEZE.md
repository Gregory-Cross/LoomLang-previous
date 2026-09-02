# UL-CM-I2B-D-C4 Contract Freeze Record

Status: approved and frozen after narrow adversarial review.

## Reviewed authority

| Item | Identity |
| --- | --- |
| Frozen I2B-C conformance | `ea3071dee4727c952273092d25318f64390188b7` / `loom-v0.3.2-ul-cm-i2b-c` |
| I2B-D-C1 contract | `4064e9b2d4496102e1876025a95f33c3a603a417` |
| I2B-D-C2 contract | `c3319423afdcac92dbd668e2d053c03b354376c0` |
| I2B-D-C3 contract | `ce3722c1535381e6ce8198cd75e4c849b5c34564` |
| I2B-D-C4 contract | `78ea6b6272c211f60d31ac754f43d681ce68aae1` |
| Freeze tag | `loom-v0.3.2-ul-cm-i2b-d-c4` |

## Accepted correction

C4 separates registry-relative semantic derivation authority from final
eligibility policy:

```text
sealed producer identities
    -> sealed rule and adapter registries
    -> derivation profile
    -> direct-call outcomes
    -> common assembly core

common assembly core
    + eligibility profile
    -> eligible or blocked final authority
```

Positive direct outcomes prove unique producer membership. Negative
`RuleUnavailable` outcomes bind a complete empty matching-producer census and
are independently reconstructed against the exact sealed derivation profile.
Registry ambiguity fails closed, adapter success remains unavailable in V1,
and eligibility policy cannot weaken the mandatory admissibility floor.

## Freeze gates

The clean C4 documentation HEAD passed:

| Gate | Result |
| --- | --- |
| formatting | passed |
| focused private I2B tests | 36 passed |
| specification manifest | passed |
| `git diff --check` | passed |
| `git show --check --oneline HEAD` | passed |
| worktree status | clean before this freeze record |

Toolchain and isolation:

```text
stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

The implementation checkpoint must still execute the complete 52-group
crucible inventory, direct-interface source census, independent
reconstruction, resource/lifecycle gates, and full regression matrix before
it may freeze.

## Frozen boundary

```text
UL-CM-I2B-D-C4 contract:            APPROVED / FROZEN
Private I2B-D implementation:       AUTHORIZED
CallableTopology V5 publication:   NOT AUTHORIZED
EffectAudit predecessor migration: NOT AUTHORIZED
UsageLinearity:                     NOT IMPLEMENTED
Target/backend phases:             SEALED
```

The production path remains exactly:

```text
CallableTopology V4
    -> EffectAudit
    -> EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```
