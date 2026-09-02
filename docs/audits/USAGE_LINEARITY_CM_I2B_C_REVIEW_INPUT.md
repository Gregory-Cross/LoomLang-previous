# UL-CM-I2B-C C1-Corrected Contract Review Input

Status: frozen private I2B-C contract; private implementation only is
authorized. No I2B-C Rust has yet been implemented.

## Authority

```text
entry tag:    loom-v0.3.2-ul-cm-i2b-b
entry commit: f581032597afa6e3735ea44eb89cc21244c255d7
initial I2B-C contract: 9b94962
C1 corrected contract: 0aa29b2ed4ad8e7470781c0ff22466b38b92e609
final exactness amendment: 0e903ea26f3023fb8a290186a07acefea955a3d2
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

The bounded C1 correction additionally freezes four distinctions:

1. declaration creation uses a separate
   `StableCallableProtocolDeclarationProducerIdentityV1` namespace;
   requirement production remains under
   `StableCallableRequirementProducerIdentityV1` with distinct candidate and
   protocol meet-stage tags;
2. the protocol-use relation is an explicit `Closed`, `OpenUnresolved`, or
   `OpenDeclared` sum, and current open uses produce declaration-free
   `OpenUnresolved` only;
3. candidate and closed-use no-common outcomes retain complete canonically
   sorted all-field mismatch facts, exact stage, participants, values,
   contributors, candidate outcomes, and origin-declaration provenance;
4. a separately implemented satisfaction validator proves every contributor
   satisfies every successful stored meet result without reusing the meet
   constructor.

The final bounded amendment adds a second independent obligation:
`CanonicalMeetExactnessValidation`. It scans every predecessor independently
of the meet constructor and proves the stored capability conjunctions,
invocation/escape minima, exact-equality fields, and maximum disposition are
the unique canonical V1 result. Satisfaction and exactness both run at both
meet levels and again during reconstruction.

`CanonicalCandidateNoCommonProtocolV1` now explicitly binds its exact
candidate subject, use-site declaration, semantic protocol, candidate-stage
producer, complete contributors, reconstructed origin declarations, and all
canonical mismatch facts.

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
   UsageLinearity, or physical/backend authority;
10. declaration-producer and requirement-producer identities to share a
    namespace or substitute;
11. an unresolved open relation to contain any declaration;
12. first-mismatch or evaluation-order-dependent no-common identity;
13. a candidate mismatch record to omit contributor or origin-declaration
    provenance;
14. a successful meet to rely only on the same function that constructed it
    rather than independent satisfaction and canonical-exactness validation;
15. an unnecessarily restrictive but contributor-safe result to pass
    validation;
16. candidate `NoCommonProtocol` to omit its candidate subject, use
    declaration, semantic protocol, stage/producer, contributors, origin
    declarations, or mismatch facts.

## Authorized implementation boundary

Implementation is authorized to add only private I2B-C records, independent
reconstruction, resource/failure gates, controlled crucibles, and review
documentation beneath the existing test-only shadow. It must stop before full
V5 topology assembly.
