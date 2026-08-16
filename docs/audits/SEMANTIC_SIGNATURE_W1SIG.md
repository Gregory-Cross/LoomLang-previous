# W1-SIG Semantic Signature Derivation Audit

Baseline: `c5fd2a9` / tag `loom-v0.3.2-wave0`  
Authority: target v0.3.2, roadmap v0.2.2

## Result

The production semantic-signature pass was already a real consuming transition:
`EvidenceErasedMonoCatProgram -> SemanticallyTypedMonoCatProgram`. It derives
definition and node types from categorical constraints, rejects unresolved
variables, creates concrete structures, builds callable semantic objects, and
does not default unknown values to integers.

W1-SIG adds an explicit production postcondition audit before the sealed artifact
is published. It reconstructs definition-reachable topology and proves:

- every definition has an exact concrete signature whose structures exist;
- every reachable executable node has an exact concrete signature;
- static evidence is absent;
- every child and helper definition resolves;
- every callable function/closure has a declared protocol identity.

Hidden environment-bearing nodes may omit a source-visible semantic-object
side-table entry. They still require a concrete semantic signature. This avoids
fabricating an environment as a source-visible value-space object.

## Hand-authored defensive fixtures

`validate_existing` remains a separately documented fixture boundary. It does
not derive facts, and its node-disposition policy deliberately permits selected
internal signature omissions so malformed downstream classifier/lowerer
contracts can be tested without an unchecked typestate constructor. It validates
the exact tables consumed by the boundary under test and is not used by the
canonical source pipeline.

The canonical `CompilerPipeline` calls `semantic_signature::derive`. The new
postcondition applies to that production path. The all-feature matrix preserves
the defensive fixture tests while ensuring source compilation cannot publish an
incomplete derived artifact.

Two sum-layout fixtures carried contradictory `Unit -> Unit` concrete roots plus
sum semantic roots. They now use matching concrete sum structures; no production
behavior changed.

## Wave-1 entry guardrails

- Interpreter step/depth exhaustion remains oracle exhaustion, not Loom failure.
- Dynamic dictionary lifecycle remains mechanically source-unreachable; W1-CM
  must fail closed if that changes.
- Runtime descriptor callbacks remain outside language-call topology.
- The interpreter consumes the canonical LIR validator stack and does not define
  a second logical-LIR validity contract.

## Validation

```text
cargo +stable-x86_64-pc-windows-msvc test --lib compiler::semantic_signature -j 2
    11 passed

cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2
    731 passed

cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1
    24 passed

cargo +stable-x86_64-pc-windows-msvc test --test native_jit --all-features -j 2 -- --test-threads=1
    69 passed

cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
    passed
```

The existing compiler warning inventory is unchanged.
