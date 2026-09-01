# UL-CM-I2A Specialization Multiplicity Verification

Status: mandatory bounded verification gate complete. UL-CM-I2A is frozen
without an architecture R1.

## Authority

```text
e827317684b0e2130d97ef4947c68897808c3e1c
Prove source specialization identity multiplicity
```

This checkpoint responds only to the frozen implementation crucible requiring
one source declaration to remain stable across distinct future semantic
specializations. It adds no generic source syntax, generic monomorphizer,
production specialization producer, V5 publication, EffectAudit migration,
UsageLinearity, or physical/backend consumer.

## Sealed grammar

`StableSemanticSpecializationIdentityV1` now has internal canonical forms for:

```text
MonomorphicNoSubstitutionV1

ExplicitSemanticSubstitutionV1(
    ordered [
        dense semantic-parameter ordinal
        -> stable semantic-object identity
    ]
)
```

The monomorphic bytes remain the pre-gate `[version=1, tag=1]` payload, so the
current production identity does not change. Explicit substitution uses a
distinct tag, framed ordered entries, explicit semantic-parameter role tags,
dense `u32` ordinals, and complete stable semantic-object bytes under
`LOOM\0SEMANTIC_OBJECT\0V1`.

The explicit constructor is compiled only under `cfg(test)`. The form and
entry records are private, have no raw-parts or deserialization route, and are
absent from linker, binding, monomorphization, and callable-materialization
production sources. Independent production module validation additionally
rejects any non-monomorphic source origin.

## Executable separation proof

The private test constructs one source declaration and these controlled forms:

```text
S0 = [parameter 0 -> I64, parameter 1 -> Bool]
S1 = [parameter 0 -> Bool, parameter 1 -> I64]
S2 = [parameter 0 -> I64, parameter 1 -> Unit]
```

It proves:

```text
source(D, S0) == source(D, S1) == source(D, S2)
S0 != S1 != S2
Executable(D, S0) != Executable(D, S1)
Executable(D, S0) != Executable(D, S2)
MonomorphicNoSubstitutionV1 != S0
```

It also proves that an empty explicit substitution rejects, non-dense or
reordered coordinates reject, changing an association changes complete bytes,
stored-fingerprint tampering rejects reconstruction, and digest equality with
unequal canonical bytes fails closed.

## Validation

Environment:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
toolchain=stable-x86_64-pc-windows-msvc
```

Results:

```text
pcg::source_identity::tests
    7 passed

focused i2a linker tests
    9 passed

private I1 substrate
    15 passed

default library
    1234 passed

all-features library
    1632 passed; 1 ignored

LIR golden regression
    24 passed

native-JIT regression
    67 passed

cargo check
cargo fmt --all -- --check
cargo xtask spec-check manifest
git diff --check
    passed
```

## Freeze boundary

```text
UL-CM-I1:                         FROZEN
UL-CM-I2A:                        FROZEN

General UL-CM-I2:                 BLOCKED
CallableTopology V5 publication:  NOT AUTHORIZED
EffectAudit I3 migration:         NOT AUTHORIZED
UsageLinearity:                    NOT IMPLEMENTED
target/backend:                    SEALED
```
