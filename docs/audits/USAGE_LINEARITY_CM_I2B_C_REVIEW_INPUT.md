# UL-CM-I2B-C Corrected Contract Review Input

Status: contract-only adversarial review. No I2B-C Rust has been implemented.

## Authority

```text
entry tag:    loom-v0.3.2-ul-cm-i2b-b
entry commit: f581032597afa6e3735ea44eb89cc21244c255d7
```

Review:
`docs/compiler/USAGE_LINEARITY_CM_I2B_C_CANDIDATE_PROTOCOL_MEETS.md`.

## Corrections incorporated

The contract does not place semantic protocol bytes in declaration identity.
It separates:

```text
arm-free use-site identity
    -> compiler-generated declaration coordinate

use site + declaration + semantic protocol
    -> prospective semantic relation

relation + occurrence-local requirements
    -> candidate and protocol outcomes
```

Therefore semantic change at the same use site preserves declaration identity
but changes the relation and resulting requirement/topology authority.
`ClosedCandidateMeet` produces requirements, not declarations.

The contract also defines total propagation of candidate-level
`NoCommonProtocol`: one incompatible arm forces one canonical closed-use
`NoCommonProtocol` retaining every arm and outcome. It cannot be dropped,
reclassified as unsupported/malformed/open, or filtered from the candidate
set.

## Adversarial questions

Reject the contract if it permits any of the following:

1. semantic content, candidates, or meet output to seed declaration identity;
2. an origin declaration to substitute for the singular use declaration;
3. `ClosedCandidateMeet` to act as declaration producer;
4. candidate-level `NoCommonProtocol` to disappear before the use outcome;
5. contributor/candidate filtering to manufacture a common protocol;
6. `UnsupportedInV1`, `NoCommonProtocol`, and malformed authority to collapse;
7. traversal projection references to mint candidate usage fields;
8. V4 order, ordinals, or candidates to seed V5 identity;
9. a production consumer, V5 publication, EffectAudit migration,
   UsageLinearity, or physical/backend authority.

## Proposed implementation boundary after approval

Implementation may add only private I2B-C records, independent reconstruction,
resource/failure gates, controlled crucibles, and review documentation beneath
the existing test-only shadow. It must stop before full V5 topology assembly.
