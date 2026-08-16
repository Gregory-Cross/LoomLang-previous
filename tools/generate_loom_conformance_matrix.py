#!/usr/bin/env python3
"""Generate the Loom v0.3.2 implementation-conformance ledger.

The generated TSV is descriptive evidence, not a second normative specification.
Statuses are deliberately conservative: current implementation claims name a
source commit and test/audit evidence; future work remains explicit.
"""
from __future__ import annotations

import argparse
import csv
from pathlib import Path


PROFILE = Path("docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.2.tsv")
DIGESTS = Path("docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv")
CHANGES = Path("docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.1_to_v0.3.2.tsv")
OUTPUT = Path("docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv")

COMPILER_COMMIT = "69f15d6"
SEMANTIC_COMMIT = "79548b4"
SEMANTIC_INTEGRATION_COMMIT = "503889b"
RUNTIME_ABI_COMMIT = "3ac2355"
PRIMITIVE_SEMANTICS_COMMIT = "cdbe153"
INTERPRETER_BASELINE_COMMIT = "808f037"
SEMANTIC_SIGNATURE_COMMIT = "ea8911a"
CALLABLE_MATERIALIZATION_COMMIT = "75dea2a"
AUTHORITY_COMMIT = "3768751"


def load(path: Path) -> list[dict[str, str]]:
    with path.open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


CURRENT_CONFORMING = {
    "TARGET-AUTH-001", "TARGET-AUTH-002", "TARGET-AUTH-003", "TARGET-AUTH-004",
    "TARGET-AUTH-005",
    "TARGET-SEM-001", "TARGET-SEM-006", "TARGET-SEM-007", "TARGET-SEM-008",
    "TARGET-SEM-009", "TARGET-SEM-010", "TARGET-MOD-004",
    "TARGET-FN-001", "TARGET-FN-003", "TARGET-FN-004", "TARGET-FN-005",
    "TARGET-FN-006", "TARGET-CORE-001", "TARGET-CORE-003", "TARGET-CORE-007",
    "TARGET-PIPE-001", "TARGET-PIPE-002", "TARGET-PIPE-003", "TARGET-PIPE-004",
    "TARGET-PIPE-005", "TARGET-PIPE-006", "TARGET-PIPE-012",
    "TARGET-PIPE-013", "TARGET-PIPE-014", "TARGET-PIPE-015", "TARGET-PIPE-016",
    "TARGET-PIPE-017", "TARGET-PIPE-018", "TARGET-REP-001", "TARGET-REP-002",
    "TARGET-REP-004", "TARGET-REP-005", "TARGET-REP-007", "TARGET-REP-008",
    "TARGET-LIR-001", "TARGET-LIR-002", "TARGET-LIR-004", "TARGET-LIR-008",
    "TARGET-OPT-002", "TARGET-OPT-003", "TARGET-OPT-004", "TARGET-OPT-005",
    "TARGET-OPT-006", "TARGET-OPT-007",
    "TARGET-RT-001", "TARGET-RT-002", "TARGET-RT-003", "TARGET-RT-004",
    "TARGET-RT-008", "TARGET-RT-010",
}

CURRENT_DRIFT = {
    "TARGET-FN-002", "TARGET-REP-003", "TARGET-REP-009",
    "TARGET-LIR-006", "TARGET-LIR-007", "TARGET-PIPE-010",
    "TARGET-OPT-001", "TARGET-OPT-008", "TARGET-OPT-009", "TARGET-DIAG-001",
    "TARGET-DIAG-002", "TARGET-DIAG-003", "TARGET-DIAG-004",
}

PARTIAL = {
    "TARGET-SEM-002", "TARGET-SEM-003", "TARGET-SEM-004", "TARGET-SEM-005",
    "TARGET-SEM-011", "TARGET-GEN-001", "TARGET-GEN-002", "TARGET-GEN-003",
    "TARGET-GEN-004", "TARGET-GEN-005", "TARGET-AVS-003", "TARGET-AVS-004",
    "TARGET-AVS-005", "TARGET-AVS-006", "TARGET-FN-007", "TARGET-EFFECT-005",
    "TARGET-EFFECT-006", "TARGET-EFFECT-007", "TARGET-EFFECT-009",
    "TARGET-STDLIB-002", "TARGET-STDLIB-003", "TARGET-STDLIB-004",
    "TARGET-MOD-001", "TARGET-MOD-003", "TARGET-MOD-005", "TARGET-CONF-001",
    "TARGET-CONF-002",
}

RUNTIME_BASELINE = {
    "TARGET-RT-001", "TARGET-RT-002", "TARGET-RT-003", "TARGET-RT-004",
    "TARGET-RT-008", "TARGET-RT-010",
}

PRIMITIVE_SEMANTICS = {"TARGET-CORE-002"}
INTERPRETER_BASELINE = {"TARGET-LIR-003"}
SEMANTIC_SIGNATURE_BASELINE = {"TARGET-PIPE-006"}
CALLABLE_MATERIALIZATION_BASELINE = {"TARGET-PIPE-007"}

INTEGRATED_SEMANTIC = {
    "TARGET-ENTITY-001", "TARGET-ENTITY-002", "TARGET-ENTITY-003",
    "TARGET-ENTITY-005", "TARGET-ENTITY-006", "TARGET-ENTITY-007", "TARGET-ENTITY-008",
    "TARGET-GEN-008", "TARGET-AVS-001", "TARGET-AVS-002", "TARGET-AVS-007",
    "TARGET-MG-001", "TARGET-MG-006", "TARGET-MG-007",
}

HISTORICAL_MISSING = {
    "TARGET-CORE-004", "TARGET-CORE-006", "TARGET-AVS-008", "TARGET-REP-006",
    "TARGET-REP-010", "TARGET-LIR-005", "TARGET-LEAN-001", "TARGET-LEAN-002",
    "TARGET-LEAN-003", "TARGET-LEAN-004", "TARGET-LEAN-005",
}


def status_for(requirement_id: str) -> str:
    if requirement_id in PRIMITIVE_SEMANTICS:
        return "CURRENT_IMPLEMENTED_CONFORMING"
    if requirement_id in INTERPRETER_BASELINE:
        return "CURRENT_IMPLEMENTED_CONFORMING"
    if requirement_id in CALLABLE_MATERIALIZATION_BASELINE:
        return "CURRENT_IMPLEMENTED_CONFORMING"
    if requirement_id in CURRENT_CONFORMING:
        return "CURRENT_IMPLEMENTED_CONFORMING"
    if requirement_id in CURRENT_DRIFT:
        return "CURRENT_IMPLEMENTED_SPEC_DRIFT"
    if requirement_id in PARTIAL:
        return "PARTIAL_CURRENT_IMPLEMENTATION"
    if requirement_id in INTEGRATED_SEMANTIC:
        return "CURRENT_IMPLEMENTED_CONFORMING"
    if requirement_id in HISTORICAL_MISSING:
        return "HISTORICALLY_IMPLEMENTED_NOW_MISSING"
    return "SPEC_AHEAD_OF_CURRENT_CODE"


def evidence_for(requirement_id: str, status: str) -> tuple[str, str, str, str]:
    if requirement_id.startswith("TARGET-AUTH-"):
        return (
            AUTHORITY_COMMIT,
            "canonical v0.3.2 authority package; tools/verify_loom_authority_package.py",
            "python tools/verify_loom_authority_package.py --repo <root>",
            "Authority installation and content-identity checks are executable.",
        )
    if requirement_id in RUNTIME_BASELINE:
        return (
            RUNTIME_ABI_COMMIT,
            "src/compiler/runtime_contract.rs; src/compiler/target_layout.rs; src/lir/status.rs; src/codegen/native_jit; docs/compiler/RUNTIME_FFI_SPEC.md",
            "runtime/status/target/pipeline unit tests; tests/native_jit.rs; cargo test --all-features -j 2",
            "W0-RT0 freezes the current thread-confined native ABI. Expanded FFI operations remain deferred; W0-D installs the separately versioned checked-default primitive profile.",
        )
    if requirement_id in PRIMITIVE_SEMANTICS:
        return (
            PRIMITIVE_SEMANTICS_COMMIT,
            "src/pcg/primitive.rs; src/pcg/phases/binding.rs; src/compiler/primitive_semantics.rs; src/compiler/ssa_lowerer.rs; src/lir/interpreter.rs; src/codegen/native_jit; docs/compiler/PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md",
            "primitive evaluator/binding/reassociation tests; 728 all-feature library tests; 69 native-JIT tests; 24 LIR goldens",
            "W0-D reconciles checked source defaults, explicit wrapping/saturating identities, exact LIR/interpreter/JIT behavior, and wrapping-only algebraic evidence under CheckedDefaultExplicitIntegerFamiliesV2.",
        )
    if requirement_id in INTERPRETER_BASELINE:
        return (
            INTERPRETER_BASELINE_COMMIT,
            "src/lir/interpreter.rs; src/lir/validator.rs; src/compiler/pipeline.rs; src/compiler/linker.rs; docs/compiler/LIR_REFERENCE_INTERPRETER_CONTRACT.md",
            "729 all-feature library tests; 24 canonical LIR goldens; 69 native-JIT differentials; workspace/all-features/all-targets matrix",
            "W0-E makes validation mandatory before interpretation, installs deterministic recursion/step limits, preserves symbolic sum semantics, and classifies physical cleanup/native-only kernels under separate explicit oracles.",
        )
    if requirement_id in SEMANTIC_SIGNATURE_BASELINE:
        return (
            SEMANTIC_SIGNATURE_COMMIT,
            "src/compiler/semantic_signature.rs; src/compiler/mono_cat_phase.rs; src/compiler/pipeline.rs; docs/audits/SEMANTIC_SIGNATURE_W1SIG.md",
            "11 focused semantic-signature tests; 731 all-feature library tests; 24 LIR goldens; 69 native-JIT tests",
            "W1-SIG independently reconstructs production definition-reachable topology and rejects missing node, definition, helper, structure, callable-protocol, and residual-evidence authority before publishing SemanticallyTypedMonoCatProgram.",
        )
    if requirement_id in CALLABLE_MATERIALIZATION_BASELINE:
        return (
            CALLABLE_MATERIALIZATION_COMMIT,
            "src/compiler/callable_materialization.rs; src/pcg/callable_topology.rs; src/compiler/mono_cat_phase.rs; src/compiler/pipeline.rs; docs/audits/CALLABLE_MATERIALIZATION_W1CM.md",
            "11 focused callable-materialization tests; 742 all-feature library tests; 24 LIR goldens; 67 native-JIT tests",
            "W1-CM atomically publishes target-independent callable constructions, protocol-bound direct/indirect/recursive calls, ordered logical captures, Iterate topology, deterministic recursion SCCs, canonical semantic bytes, and independently reconstructed indexes; optimization must preserve the exact topology.",
        )
    if requirement_id in INTEGRATED_SEMANTIC:
        return (
            SEMANTIC_INTEGRATION_COMMIT,
            f"tools/master_graph_types; docs/compiler semantic kernel; source baseline {SEMANTIC_COMMIT}",
            "cargo test -p master_graph_types --offline -j 2 (67 passed); cargo test --all-features -j 2",
            "MG1-MG4 is integrated as an isolated workspace crate; global compiler resolution remains disabled.",
        )
    if status in {"CURRENT_IMPLEMENTED_CONFORMING", "CURRENT_IMPLEMENTED_SPEC_DRIFT", "PARTIAL_CURRENT_IMPLEMENTATION"}:
        prefix = requirement_id.split("-")[1]
        evidence = {
            "SEM": (
                "src/compiler/evidence.rs; src/compiler/pipeline.rs; docs/audits/monocat-typestate-sealing-p2a.md",
                "compiler unit tests; tests/characterization.rs; tests/lir_golden.rs",
            ),
            "MOD": (
                "src/compiler/linker.rs; src/compiler/pipeline.rs; docs/audits/canonical-monocat-lir-driver-p2b2.md",
                "compiler linker/pipeline unit tests; tests/characterization.rs; tests/native_jit.rs",
            ),
            "FN": (
                "src/compiler/categorical_elaboration.rs; src/compiler/ssa_lowerer.rs; docs/audits/categorical-elaboration-p1b1.md",
                "compiler elaboration/lowering unit tests; tests/characterization.rs; tests/lir_golden.rs",
            ),
            "CORE": (
                "src/compiler/categorical_elaboration.rs; src/lir/interpreter.rs; src/codegen/native_jit",
                "compiler primitive unit tests; tests/lir_golden.rs; tests/native_jit.rs",
            ),
            "PIPE": (
                "src/compiler/pipeline.rs; docs/audits/canonical-monocat-lir-driver-p2b2.md; docs/audits/ownership-validated-lir-sealing-p7c.md",
                "compiler pipeline/architecture-guard unit tests; tests/lir_golden.rs; tests/native_jit.rs",
            ),
            "REP": (
                "src/compiler/representation_classifier.rs; src/compiler/vector_element_layout.rs; src/compiler/vector_element_ownership.rs",
                "representation/vector unit tests; tests/negative_abi.rs; tests/native_jit.rs",
            ),
            "LIR": (
                "src/lir/validator.rs; src/lir/ownership_validator.rs; docs/audits/lir-ssa-dominance-validator-p7b1.md",
                "lir::validator and ownership_validator unit tests; tests/lir_golden.rs; tests/native_jit.rs",
            ),
            "RT": (
                "src/compiler/runtime_contract.rs; src/lir/status.rs; src/codegen/native_jit/abi.rs; src/codegen/native_jit/runtime.rs; docs/compiler/RUNTIME_FFI_SPEC.md",
                "native runtime/status unit tests; tests/native_jit.rs; tests/storage_legalization.rs",
            ),
            "OPT": (
                "src/compiler/categorical_egraph.rs; src/compiler/site_alternatives.rs",
                "categorical_egraph/site_alternatives unit tests; tests/lir_golden.rs; tests/native_jit.rs",
            ),
            "DIAG": (
                "src/compiler; src/lir; docs/audits/monocat-pipeline-characterization-8b3e5a6.md",
                "compiler/lir negative unit tests; tests/characterization.rs; tests/negative_abi.rs",
            ),
        }.get(prefix, (
            "current compiler source and SPEC-R0 authority matrix",
            "cargo test --lib; cargo test --all-targets",
        ))
        return (
            COMPILER_COMMIT,
            evidence[0],
            evidence[1],
            "W0-B classification is conservative; changed requirements still require digest-specific revalidation.",
        )
    if status == "HISTORICALLY_IMPLEMENTED_NOW_MISSING":
        return (
            "Bertram-R0 archival corpus",
            "C:/Users/gregg/Bertram-R0/extracted; SPEC-R0 historical evidence",
            "none in current integration workspace",
            "Historical implementation evidence is not current conformance and must not be restored unchanged.",
        )
    return (
        "",
        "frozen target and roadmap only",
        "none",
        "No current implementation claim is made.",
    )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", type=Path, required=True)
    args = parser.parse_args()
    root = args.repo.resolve()

    profiles = load(root / PROFILE)
    digests = {row["requirement_id"]: row for row in load(root / DIGESTS)}
    changes = {row["requirement_id"]: row for row in load(root / CHANGES)}

    fieldnames = [
        "specification_version", "requirement_id", "normative_text_sha256", "title",
        "primary_profile", "first_roadmap_gate", "change_kind",
        "conformance_disposition", "current_status", "evidence_commit",
        "source_evidence", "test_evidence", "notes",
    ]
    rows: list[dict[str, str]] = []
    for profile in profiles:
        requirement_id = profile["requirement_id"]
        digest = digests[requirement_id]
        change = changes[requirement_id]
        status = status_for(requirement_id)
        commit, source, tests, notes = evidence_for(requirement_id, status)
        rows.append({
            "specification_version": "0.3.2",
            "requirement_id": requirement_id,
            "normative_text_sha256": digest["normative_text_sha256"],
            "title": profile["title"],
            "primary_profile": profile["primary_profile"],
            "first_roadmap_gate": profile["first_roadmap_gate"],
            "change_kind": change["change_kind"],
            "conformance_disposition": change["conformance_disposition"],
            "current_status": status,
            "evidence_commit": commit,
            "source_evidence": source,
            "test_evidence": tests,
            "notes": notes,
        })

    output = root / OUTPUT
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames, delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    print(f"GENERATED_LOOM_CONFORMANCE_MATRIX rows={len(rows)} path={OUTPUT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
