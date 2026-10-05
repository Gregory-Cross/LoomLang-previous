#!/usr/bin/env python3
"""Independent original-expression oracle for the EI25 Rust evaluator.

The history equation retains its triangular division, and reconstruction keeps
the original ``M - h`` subtraction. Python integers are unbounded; only named
Rust-visible expression values are capped to T for comparison.
"""

from __future__ import annotations

import argparse
import json
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Iterable, Mapping, Sequence


C = 12_582_912
T = C + 1
M = 1_048_576
SCHEMA = "loom.ei25.full-reservation-oracle.v1"
REFINED_SCHEMA = "loom.ei26.full-reservation-oracle.v2"
ENTRY_SCHEMA = "loom.ei35.entry-reservation-oracle.v1"
PROFILE_BASELINE = "baseline"
PROFILE_ENTRY = "entry_v1"


def cap(value: int) -> int:
    if value < 0:
        raise ValueError("expression values must be nonnegative")
    return min(T, value)


@dataclass(frozen=True)
class Stage:
    returned: int
    peak: int


class Values:
    def __init__(self) -> None:
        self.data: dict[str, int] = {}

    def put(self, name: str, value: int) -> None:
        if name in self.data:
            raise ValueError(f"duplicate oracle value {name}")
        self.data[name] = cap(value)

    def put_raw(self, name: str, value: int) -> None:
        if name in self.data:
            raise ValueError(f"duplicate oracle value {name}")
        self.data[name] = value

    def stage(self, name: str, value: Stage) -> None:
        self.put(f"{name}.returned", value.returned)
        self.put(f"{name}.peak", value.peak)


def requirement_count(definition: Mapping[str, Any]) -> int:
    k = definition["noncurrent_constructions"]
    t = definition["current_closures"]
    return 1 + k + 2 * t * k


def transport_bounds(source: Mapping[str, Any]) -> tuple[int, int]:
    transport = source.get("transport")
    if transport is None:
        return 0, 0
    modern = "b12_kinds" in transport
    if modern:
        validate_c3_transport(transport)
    if not transport["selected"]:
        # C2's root-map prefix exists even without selected generated forms.
        # Missing b12_kinds denotes an explicitly historical pre-C2 replay.
        return (transport["roots"] if modern else 0), 0
    # Dense checker population includes every allocated graph node. Occurrence
    # multiplicity is acquired separately, but only child_edges enters H.
    checker = (
        (4 if modern else 5) * transport["graph_nodes"]
        + transport["child_edges"]
        + 1
        + transport["roots"]
        + transport["stages"]
        + transport["parameters"]
        + 2 * transport["references"]
        + 3 * transport["application_calls"]
        + 4 * transport["bindings"]
        + 3 * transport["binding_uses"]
    )
    if modern:
        checker += (
            transport["origins"] + transport["census_lets"]
            + transport["census_lambdas"] + transport["census_lambda_layers"]
            + 3 * transport["definitions"]
        )
    retained = (
        transport["references"]
        + 2 * transport["application_calls"]
        + 2 * transport["bindings"]
        + transport["binding_uses"]
    )
    return checker, retained


def validate_c3_transport(transport: Mapping[str, Any]) -> None:
    """Presence of b12_kinds selects complete C2/C3 primitive operands.

    Historical records lack this marker and retain their historical equations;
    they cannot supply native C2/C3 evidence. No reported allowance is an input.
    """
    kinds = transport["b12_kinds"]
    if not isinstance(kinds, (list, tuple)) or len(kinds) != 3:
        raise ValueError("C3 b12_kinds requires exactly three u64 extents")
    if any(type(kind) is not int or not 0 <= kind < 2**64 for kind in kinds):
        raise ValueError("C3 b12_kinds requires exactly three u64 extents")
    for name in ("definitions", "origins", "census_lets", "census_lambdas",
                 "census_lambda_layers", "roots", "application_calls", "binding_uses"):
        if name not in transport:
            raise ValueError(f"C3 primitive transport extent missing: {name}")
        value = transport[name]
        if type(value) is not int or not 0 <= value < 2**64:
            raise ValueError(f"C3 primitive transport extent is not u64: {name}")
    if type(transport["selected"]) is not bool:
        raise ValueError("C3 selected must be boolean")


def b12_retained_bound(source: Mapping[str, Any]) -> int:
    transport = source.get("transport")
    if transport is None or "b12_kinds" not in transport:
        if transport is not None and ("b12_retained_allowance" in transport or "c4_checked_weights" in transport):
            raise ValueError("C3 allowance diagnostic requires b12_kinds marker")
        return 0  # Explicitly historical record, before C3's resident allowance.
    validate_c3_transport(transport)
    c4_weights = transport.get("c4_checked_weights", False)
    if type(c4_weights) is not bool:
        raise ValueError("C4 checked-weight marker must be boolean")
    # C3 kept three census arrays. C4 Slice 1 also retains the two checked
    # c-prime/K-prime arrays. An explicit diagnostic marker preserves replay
    # of older C3 records; the reported allowance never selects this formula.
    columns = 5 if c4_weights else 3
    arrays = columns * transport["definitions"] + 1 if any(transport["b12_kinds"]) else 0
    seeds = transport["application_calls"] + transport["binding_uses"] if transport["selected"] else 0
    return arrays + seeds


def c4_slice3_scan_window(source: Mapping[str, Any]) -> int | None:
    """C4 Slice 3 records carry scan_max_depth; historical records lack it.

    The source scanner's live window is max_depth + 2 logical records. Its
    presence also selects the post-A uniqueness index stage and the ScanTotals
    resident record; absence keeps the historical equations unchanged.
    """
    if "scan_max_depth" not in source:
        return None
    depth = source["scan_max_depth"]
    if type(depth) is not int or not 0 <= depth < 2**64:
        raise ValueError("C4 Slice 3 scan_max_depth must be a u64")
    return depth + 2


def evaluate_a(
    values: Values,
    definitions: Sequence[Mapping[str, Any]],
    mode: str,
    reverse: bool,
    invocations: int,
    catalogue_union: int,
    projection_seed_nodes: int = 0,
    transport_checker: int = 0,
    transport_retained: int = 0,
    scan_window: int = 0,
) -> dict[str, Any]:
    ordered = list(reversed(definitions)) if reverse else list(definitions)
    order_name = "reverse" if reverse else "forward"
    prefix = f"a.{mode}.{order_name}"
    prior = 0
    rows: list[dict[str, int]] = []
    active_key = f"{mode}_active"
    for ordinal, definition in enumerate(ordered):
        active = bool(definition[active_key])
        if active:
            q = definition["callable_leaf_max"]
            if q == 0:
                raise ValueError(f"active definition {definition['key']} has Q_d=0")
            # Original EI22 expressions, without the Rust monotone rewrites.
            doubling_events = definition.get("amplifying_fanouts", definition["fanouts"])
            if not 0 <= doubling_events <= definition["fanouts"]:
                raise ValueError("amplifying fanouts outside exact fanout extent")
            generation = q * (definition["injections"] + 1) * (2 ** doubling_events)
            breadth = generation * definition["origin_catalogue"]
            raw_history = 2 * definition["structural_occurrences"] * (
                breadth * (breadth + 1) // 2 + generation * breadth
            )
            retained = min(M, raw_history)
            reconstruction = (
                min(prior, M - retained)
                + 4 * retained
                + 2 * max(retained, definition["max_origin_list"])
            )
            effective_k = definition["max_origin_list"]
            path = (2 * definition["structural_occurrences"] + 5) * generation
        else:
            generation = breadth = raw_history = retained = 0
            reconstruction = effective_k = path = 0
        row = {
            "key": definition["key"],
            "nodes": definition["structural_occurrences"],
            "G": generation,
            "B": breadth,
            "H": raw_history,
            "h": retained,
            "R": reconstruction,
            "K": effective_k,
            "L": path,
        }
        rows.append(row)
        prior += retained
        values.put_raw(f"{prefix}.definition[{ordinal}].key", row["key"])
        for component in ("G", "B", "H", "h", "R", "K", "L"):
            values.put(f"{prefix}.definition[{ordinal}].{component}", row[component])

    j = min(M, prior)
    total_nodes = sum(definition["structural_occurrences"] for definition in definitions)
    ordinary_flag = 1 if mode == "ordinary" else 0
    returned = 2 + invocations + (2 + ordinary_flag) * j
    collision = catalogue_union + 2 * j + invocations + 1
    current_max = max(
        (
            5 * row["nodes"]
            + row["h"]
            + 2 * row["R"]
            + row["K"]
            + row["L"]
            + 13
            for row in rows
        ),
        default=0,
    )
    projection_workspace = max((
        (2 * d["structural_occurrences"] + 6)
        * (projection_seed_nodes + 2 * d["structural_occurrences"] + 1)
        * (d["injections"] + 1) * 2 ** d["fanouts"]
        + 4 * projection_seed_nodes
        for d in definitions if d[active_key] and projection_seed_nodes
    ), default=0)
    old_raw_workspace = (
        4 * total_nodes + len(definitions) + 2 + current_max + projection_workspace + scan_window
    )
    # Checker temporaries precede replay; its returned maps coexist with raw
    # replay and drop before finalization. Neither depends on mode activity.
    raw_workspace = max(transport_checker, transport_retained + old_raw_workspace)
    final_workspace = total_nodes + 4 * j + invocations + 12
    native_peak = 1 + collision + max(raw_workspace, final_workspace, returned)
    comparison = max(2 * j, j + 5)
    wrapped_peak = max(native_peak, returned + comparison)
    values.put(f"{prefix}.j", j)
    values.put(f"{prefix}.Z", collision)
    values.put(f"{prefix}.W_raw", raw_workspace)
    values.put(f"{prefix}.W_final", final_workspace)
    values.put(f"{prefix}.v", comparison)
    native = Stage(returned, native_peak)
    wrapped = Stage(returned, wrapped_peak)
    values.stage(f"{prefix}.native", native)
    values.stage(f"{prefix}.wrapped", wrapped)
    return {"j": j, "native": native, "wrapped": wrapped, "rows": rows}


def resident(fields: Mapping[str, Any]) -> int:
    return (
        2
        + fields["protocol_requirements"]
        + fields["definition_identities"]
        + fields["protocol_identities"]
        + fields["constructions"]
        + fields["calls"]
        + fields["iterations"]
        + 2 * fields["traversals"]
        + fields["values"]
        + fields["sccs"]
        + fields["captures"]
        + fields["candidate_slots"]
        + fields["scc_members"]
        + fields["index_entries"]
        + fields["structural_path_elements"]
    )


def evaluate_input(
    data: Mapping[str, Any], profile: str = PROFILE_BASELINE
) -> dict[str, int]:
    if profile not in (PROFILE_BASELINE, PROFILE_ENTRY):
        raise ValueError(f"unknown derivation profile {profile!r}")
    entry = profile == PROFILE_ENTRY
    values = Values()
    source = data["source"]
    definitions = data["definitions"]
    a_input = data["a"]
    d_input = data["d"]
    terminal_input = data["terminal"]
    transport_checker, transport_retained = transport_bounds(source)
    keys = [definition["key"] for definition in definitions]
    if len(keys) != len(set(keys)):
        raise ValueError("duplicate definition key")
    by_key = {definition["key"]: definition for definition in definitions}
    for definition in definitions:
        if definition["max_origin_list"] > definition["origin_catalogue"]:
            raise ValueError(f"definition {definition['key']} has K_d>c_d")

    definition_count = len(definitions)
    total_nodes = sum(definition["structural_occurrences"] for definition in definitions)
    entry_owners = definition_count if entry else 0
    entry_aggregate = 1 if entry else 0
    semantic_objects = source["semantic_objects"]
    semantic_links = source["semantic_links"]
    entry_workspace = (
        4
        + 4 * semantic_objects * semantic_objects
        + semantic_objects * semantic_links
        + 3 * definition_count
        + semantic_objects
        + semantic_links
        + 12
        if entry
        else 0
    )
    profile_records = 12 if entry else 7
    profile_with_eligibility = profile_records + 1
    profile_sort = 3 if entry else 0
    profile_peak = profile_with_eligibility + profile_sort
    spec_records = 10 if entry else 6
    pre_profile_spec = profile_records + spec_records
    native_validator_residue = spec_records + 1

    source_returned = 1 + definition_count
    if source["mode"] == "fixture":
        source_peak = definition_count + 4
    elif source["mode"] == "production":
        source_peak = source_returned + max(
            20 + 8 * source["imports"] + 2 * source["units"],
            20 + 7 * source["required_definitions"],
        )
    else:
        raise ValueError(f"unknown source mode {source['mode']!r}")
    source_stage = Stage(source_returned, source_peak)

    semantic_total = source["semantic_objects"] + source["protocol_entries"]
    sigma = (
        semantic_total
        + 5 * definition_count
        + 2 * source["noncurrent_occurrence_paths"]
        + entry_owners
    )
    shadow_returned = (
        5
        + source["semantic_objects"]
        + source["protocol_entries"]
        + 5 * definition_count
        + 5 * source["noncurrent_occurrence_paths"]
        + source["user_parameters"]
        + source["occurrence_weighted_capture_paths"]
        + entry_aggregate
        + entry_owners
    )
    shadow_workspace = max(max(
        4 * semantic_total + 2 * source["semantic_links"] + 2,
        source["topology_constructions"]
        + source["topology_capture_paths"]
        + 5 * source["noncurrent_occurrence_paths"]
        + 5 * definition_count
        + 10,
        source["topology_constructions"]
        + source["topology_capture_paths"]
        + 2 * source["noncurrent_occurrence_paths"]
        + 2 * definition_count
        + 10,
        definition_count
        + source["user_parameters"]
        + source["semantic_objects"]
        + source["semantic_links"]
        + 10,
        2 * definition_count
        + 3 * source["noncurrent_occurrence_paths"]
        + source["occurrence_weighted_capture_paths"]
        + 10,
        sigma + 10,
    ) + 2 * entry_owners, entry_workspace)
    slice3_window = c4_slice3_scan_window(source)
    scan_window = slice3_window or 0
    shadow_peak = 1 + shadow_returned + shadow_workspace + scan_window
    shadow_stage = Stage(shadow_returned, shadow_peak)
    shadow_validator = Stage(
        0,
        max(shadow_peak, shadow_returned + sigma + 1, shadow_returned + entry_workspace),
    )

    a_traversal_forward = evaluate_a(
        values,
        definitions,
        "traversal",
        False,
        a_input["traversal_invocations"],
        a_input["traversal_catalogue_union"],
        source.get("projection_seed_nodes", 0) if entry else 0,
        transport_checker,
        transport_retained,
        scan_window,
    )
    a_traversal_reverse = evaluate_a(
        values,
        definitions,
        "traversal",
        True,
        a_input["traversal_invocations"],
        a_input["traversal_catalogue_union"],
        source.get("projection_seed_nodes", 0) if entry else 0,
        transport_checker,
        transport_retained,
        scan_window,
    )
    a_ordinary_forward = evaluate_a(
        values,
        definitions,
        "ordinary",
        False,
        a_input["ordinary_invocations"],
        a_input["ordinary_catalogue_union"],
        source.get("projection_seed_nodes", 0) if entry else 0,
        transport_checker,
        transport_retained,
        scan_window,
    )
    a_ordinary_reverse = evaluate_a(
        values,
        definitions,
        "ordinary",
        True,
        a_input["ordinary_invocations"],
        a_input["ordinary_catalogue_union"],
        source.get("projection_seed_nodes", 0) if entry else 0,
        transport_checker,
        transport_retained,
        scan_window,
    )

    traversal_tail = a_traversal_reverse["native"].returned + 2 * a_input["traversal_invocations"]
    traversal_native_validator = Stage(
        0, max(a_traversal_reverse["native"].peak, traversal_tail)
    )
    traversal_wrapped_validator = Stage(
        0, max(a_traversal_reverse["wrapped"].peak, traversal_tail)
    )
    ordinary_tail = a_ordinary_reverse["native"].returned + 2 * a_input["ordinary_invocations"]
    ordinary_native_validator = Stage(
        0, max(a_ordinary_reverse["native"].peak, ordinary_tail)
    )
    ordinary_wrapped_validator = Stage(
        0, max(a_ordinary_reverse["wrapped"].peak, ordinary_tail)
    )

    requirements_total = 0
    current_requirements = 0
    requirement_records = 0
    for definition in definitions:
        count = requirement_count(definition)
        records = count * (3 + definition["profile_arity"])
        requirements_total += count
        current_requirements += (
            2 * definition["current_closures"] * definition["noncurrent_constructions"]
        )
        requirement_records += records
        values.put(f"b.definition[{definition['key']}].R", count)
        values.put(f"b.definition[{definition['key']}].records", records)
    b_m_t = a_traversal_forward["j"]
    b_m_u = a_ordinary_forward["j"]
    b_p_t = b_m_t
    b_returned = 1 + requirement_records + b_m_t + b_m_u + b_p_t + entry_owners
    b_peak = max(b_returned + entry_owners + 3 + scan_window, entry_workspace)
    b_stage = Stage(b_returned, b_peak)
    b_validator = Stage(0, b_peak)

    c_returned = 1
    c_extra = 0
    potential_owners = {}
    for use_ordinal, use_input in enumerate(data["c_uses"]):
        if use_input["kind"] == "open":
            use_bound = 4
            arm_count = contributor_total = arity_total = 0
            c_extra = max(c_extra, 1)
        elif use_input["kind"] in ("closed", "potential"):
            arms = use_input["arms"]
            if use_input["kind"] == "potential":
                owner = use_input["owner"]
                if owner not in by_key:
                    raise ValueError(f"missing definition key {owner}")
                keys = tuple(arm["definition_key"] for arm in arms)
                if any(a >= b for a, b in zip(keys, keys[1:])):
                    raise ValueError("non-increasing helper keys")
                if owner in potential_owners and potential_owners[owner] != keys:
                    raise ValueError("owner helper population changed")
                potential_owners[owner] = keys
            arm_count = len(arms)
            contributor_total = 0
            arity_total = 0
            arm_sum = 0
            max_contributors = 0
            for arm_ordinal, arm in enumerate(arms):
                key = arm["definition_key"]
                try:
                    definition = by_key[key]
                except KeyError as error:
                    raise ValueError(f"missing definition key {key}") from error
                z = requirement_count(definition)
                arity = definition["profile_arity"]
                arm_bound = max(5 + arity + 3 * z, 7 + 7 * z)
                contributor_total += z
                arity_total += arity
                arm_sum += arm_bound
                max_contributors = max(max_contributors, z)
                values.put_raw(f"c.use[{use_ordinal}].arm[{arm_ordinal}].key", key)
                values.put(f"c.use[{use_ordinal}].arm[{arm_ordinal}].l", arity)
                values.put(f"c.use[{use_ordinal}].arm[{arm_ordinal}].z", z)
                values.put(f"c.use[{use_ordinal}].arm[{arm_ordinal}].e", arm_bound)
            use_bound = 5 + 2 * arm_sum + max(
                2 + arity_total + arm_count,
                4 + 4 * contributor_total,
            )
            extra = 1 + 3 * arm_count + 2 * max_contributors
            if use_input["kind"] == "potential":
                use_bound = max(4, use_bound)
                extra = max(1, extra)
            c_extra = max(c_extra, extra)
        else:
            raise ValueError(f"unknown use kind {use_input['kind']!r}")
        c_returned += use_bound
        values.put(f"c.use[{use_ordinal}].c", use_bound)
        values.put(f"c.use[{use_ordinal}].a", arm_count)
        values.put(f"c.use[{use_ordinal}].Z", contributor_total)
        values.put(f"c.use[{use_ordinal}].L", arity_total)
    c_peak = c_returned + 1 + c_extra
    c_stage = Stage(c_returned, c_peak)
    c_validator = Stage(
        0,
        max(
            c_peak,
            c_returned + ((8 + 6 * requirements_total) if data["c_uses"] else 0),
        ),
    )

    frozen_components = [
        source_stage,
        shadow_stage,
        a_traversal_forward["wrapped"],
        a_ordinary_forward["wrapped"],
    ]
    if slice3_window is not None:
        # C4 Slice 3: one post-A uniqueness index at a time, released before B.
        frozen_components.append(
            Stage(
                0,
                max(a_input["traversal_invocations"], a_input["ordinary_invocations"]) + 2,
            )
        )
    frozen_components += [b_stage, c_stage]
    frozen_returned = 1 + sum(component.returned for component in frozen_components)
    prefix_returned = 0
    frozen_inner_peak = 0
    for component in frozen_components:
        frozen_inner_peak = max(frozen_inner_peak, prefix_returned + component.peak)
        prefix_returned += component.returned
    frozen_stage = Stage(frozen_returned, 1 + frozen_inner_peak)
    frozen_validator = Stage(
        0,
        max(
            shadow_validator.peak,
            traversal_wrapped_validator.peak,
            ordinary_wrapped_validator.peak,
            b_validator.peak,
            c_validator.peak,
        ),
    )

    owners = d_input["topology_owners"]
    direct = d_input["direct"]
    direct_count = len(direct)
    all_calls = direct_count + d_input["prospective_uses"]
    concrete_edges = d_input["concrete_edges"]
    open_dependencies = d_input["open_dependencies"]
    iterations = d_input["iterations"]
    cross_relations = concrete_edges + open_dependencies
    sccs = d_input["sccs"]
    constructions = d_input["lookup"]["construction_relations"]
    recursive = d_input["lookup"]["recursive_authorities"]
    protocol_refs = owners + constructions
    captures = constructions
    lookup_l = (
        3 * owners
        + protocol_refs
        + requirements_total
        + current_requirements
        + constructions
        + captures
        + recursive
        + 2 * entry_owners
    )

    direct_sum = 0
    direct_max = direct_prefix_max = direct_copy_max = direct_local_max = 0
    for ordinal, item in enumerate(direct):
        bundle = (
            14
            + 3 * item["profile_arity"]
            + 3 * item["arguments"]
            + 2 * item["inherited_current"]
        )
        prefix_bound = max(bundle + item["max_product_width"] + 8, entry_workspace)
        copy_bound = max(2, 1 + item["profile_arity"] + item["arguments"])
        direct_sum += bundle
        direct_max = max(direct_max, bundle)
        direct_prefix_max = max(direct_prefix_max, prefix_bound)
        direct_copy_max = max(direct_copy_max, copy_bound)
        direct_local_max = max(direct_local_max, item["max_product_width"] + 8)
        values.put(f"d.direct[{ordinal}].b", bundle)
        values.put(f"d.direct[{ordinal}].U_direct", prefix_bound)
        values.put(f"d.direct[{ordinal}].z", copy_bound)
    if d_input["has_protocol_uses"]:
        direct_local_max = max(direct_local_max, 3)
    if entry and direct:
        direct_local_max = max(direct_local_max, entry_workspace)
    assembly_returned = (
        1
        + all_calls
        + concrete_edges
        + open_dependencies
        + iterations
        + cross_relations
        + direct_sum
    )
    assembly_peak = lookup_l + 1 + 2 * total_nodes + assembly_returned + direct_local_max
    assembly_stage = Stage(assembly_returned, assembly_peak)
    graph_stage = Stage(1, owners + 1)
    scc_returned = 2 + sccs + owners + concrete_edges + open_dependencies
    scc_peak = scc_returned + 13 * owners + 5 * concrete_edges + open_dependencies + 2
    scc_stage = Stage(scc_returned, scc_peak)
    core_identity_stage = Stage(1, owners + 1)
    blocker_returned = (
        d_input["prospective_uses"] + open_dependencies + requirements_total + direct_count
    )
    blocker_stage = Stage(blocker_returned, blocker_returned + open_dependencies + 1)
    index_input = d_input["index"]
    index_body = (
        2 * owners
        + direct_count
        + constructions
        + captures
        + recursive
        + index_input["direct_edges"]
        + index_input["candidate_edges"]
        + index_input["open_edges"]
        + index_input["cross_relations"]
        + blocker_returned
        + 4
        + (entry_owners + 3 + direct_count if entry else 0)
    )
    index_stage = Stage(index_body + 1, lookup_l + index_body + 2)

    predecessor_returned = (
        1
        + shadow_returned
        + a_traversal_forward["native"].returned
        + a_ordinary_forward["native"].returned
        + b_returned
        + c_returned
    )
    predecessor_peak = 1 + max(
        entry_workspace,
        traversal_native_validator.peak,
        ordinary_native_validator.peak,
        b_validator.peak,
        c_validator.peak,
        predecessor_returned,
    )
    predecessor_stage = Stage(predecessor_returned, predecessor_peak)
    copy_workspace = lookup_l + 1 + assembly_returned + max(
        cross_relations,
        direct_copy_max,
        open_dependencies,
        all_calls + direct_prefix_max,
    )
    validator_pre_peak = 1 + max(
        predecessor_peak,
        predecessor_returned + index_stage.peak,
        predecessor_returned + pre_profile_spec + max(1, profile_sort),
        predecessor_returned + pre_profile_spec + copy_workspace,
        predecessor_returned + pre_profile_spec + assembly_returned + assembly_peak,
        predecessor_returned + pre_profile_spec + assembly_returned + graph_stage.peak,
        predecessor_returned + pre_profile_spec + assembly_returned + 1 + scc_peak,
        predecessor_returned
        + pre_profile_spec
        + assembly_returned
        + 1
        + scc_returned
        + core_identity_stage.peak,
        assembly_returned + spec_records + blocker_stage.peak,
    )
    core_returned = (
        1 + predecessor_returned + profile_records + assembly_returned + 1 + scc_returned
    )
    native_returned = core_returned + blocker_returned + index_stage.returned + 4
    native_peak = 1 + max(
        profile_peak,
        profile_with_eligibility + assembly_peak,
        profile_with_eligibility + assembly_returned + graph_stage.peak,
        profile_with_eligibility + assembly_returned + 1 + scc_peak,
        profile_with_eligibility + assembly_returned + 1 + scc_returned + predecessor_peak,
        profile_with_eligibility
        + assembly_returned
        + 1
        + scc_returned
        + predecessor_returned
        + core_identity_stage.peak,
        profile_with_eligibility
        + 2 * assembly_returned
        + 1
        + scc_returned
        + predecessor_returned
        + 1,
        assembly_returned + core_returned + 1 + blocker_stage.peak,
        assembly_returned
        + core_returned
        + 1
        + blocker_returned
        + index_stage.peak
        + 3,
        assembly_returned + native_returned,
    )
    native_stage = Stage(native_returned, native_peak)
    validator_returned = 2 + blocker_returned
    validator_post_peak = assembly_returned + native_validator_residue + max(
        core_identity_stage.peak, 2 + blocker_returned
    )
    validator_peak = max(
        validator_pre_peak,
        assembly_returned + native_validator_residue + native_peak,
        validator_post_peak,
    )
    validator_stage = Stage(validator_returned, validator_peak)

    native_projection_returned = (
        1
        + 2 * owners
        + 2 * all_calls
        + terminal_input["native_candidate_edges"]
        + iterations
        + constructions
        + sccs
    )
    native_projection_peak = (
        native_projection_returned
        + 2 * all_calls
        + terminal_input["native_direct_edges"]
        + 2 * terminal_input["native_candidate_edges"]
        + open_dependencies
        + 2
    )
    native_projection_stage = Stage(native_projection_returned, native_projection_peak)
    v4_projection_returned = (
        1
        + owners
        + 2 * terminal_input["v4_call_paths_and_traversals"]
        + terminal_input["v4_candidate_slots"]
        + terminal_input["v4_iteration_paths"]
        + terminal_input["v4_construction_paths"]
        + terminal_input["v4_sccs"]
        + terminal_input["v4_scc_members"]
    )
    v4_projection_peak = (
        v4_projection_returned + 2 + terminal_input["v4_max_ordinary_candidates"]
    )
    v4_projection_stage = Stage(v4_projection_returned, v4_projection_peak)
    terminal_stage = Stage(
        1,
        1
        + max(
            native_projection_peak,
            native_projection_returned + v4_projection_peak,
            native_projection_returned + v4_projection_returned + 1,
        ),
    )
    wrapper_returned = native_returned + blocker_returned + 4
    wrapper_peak = max(
        native_peak,
        native_returned + validator_peak,
        native_returned + validator_returned + terminal_stage.peak,
        wrapper_returned,
    )
    wrapper_stage = Stage(wrapper_returned, wrapper_peak)
    independent_stage = Stage(
        0,
        max(
            validator_peak,
            validator_returned + terminal_stage.peak,
            validator_returned + terminal_stage.returned + spec_records + wrapper_peak,
        ),
    )

    old_resident = 0 if data["original_v4"] is None else resident(data["original_v4"])
    new_resident = resident(data["fresh_v4"])
    resident_base = (
        source["source_records"]
        + old_resident
        + new_resident
        + 16
        + data["fixture_ordinals"]
        + b12_retained_bound(source)
        # C4 Slice 3: the ScanTotals record, resident until reverse F returns.
        + (1 if slice3_window is not None else 0)
    )
    top_terms = {
        "top.U_F": frozen_stage.peak,
        "top.f_plus_U_Fv": frozen_stage.returned + frozen_validator.peak,
        (
            "top.f_plus_10_plus_U_W" if entry else "top.f_plus_6_plus_U_W"
        ): frozen_stage.returned + spec_records + wrapper_peak,
        "top.f_plus_r_W": frozen_stage.returned + wrapper_returned,
        "top.r_W_plus_U_I": wrapper_returned + independent_stage.peak,
        "top.r_W": wrapper_returned,
    }
    top_max = max(top_terms.values())
    interval = resident_base + top_max

    values.stage("source", source_stage)
    values.put("shadow.sigma", sigma)
    values.put("shadow.workspace", shadow_workspace)
    values.stage("shadow", shadow_stage)
    values.stage("shadow.validator", shadow_validator)
    values.stage("a.traversal.native_validator", traversal_native_validator)
    values.stage("a.traversal.wrapped_validator", traversal_wrapped_validator)
    values.stage("a.ordinary.native_validator", ordinary_native_validator)
    values.stage("a.ordinary.wrapped_validator", ordinary_wrapped_validator)
    values.put("b.R", requirements_total)
    values.put("b.R_current", current_requirements)
    values.put("b.requirement_records", requirement_records)
    values.put("b.m_T", b_m_t)
    values.put("b.m_U", b_m_u)
    values.put("b.p_T", b_p_t)
    values.stage("b", b_stage)
    values.stage("b.validator", b_validator)
    values.stage("c", c_stage)
    values.stage("c.validator", c_validator)
    values.stage("frozen", frozen_stage)
    values.stage("frozen.validator", frozen_validator)
    values.put("d.N", total_nodes)
    values.put("d.n", all_calls)
    values.put("d.F", protocol_refs)
    values.put("d.R", requirements_total)
    values.put("d.R_current", current_requirements)
    values.put("d.K", constructions)
    values.put("d.H", captures)
    values.put("d.T", recursive)
    values.put("d.L", lookup_l)
    values.put("d.q", direct_max)
    values.put("d.u", direct_prefix_max)
    values.put("d.z", direct_copy_max)
    values.put("d.d", direct_local_max)
    values.put("d.c_copy", copy_workspace)
    values.put("d.v_pre", validator_pre_peak)
    values.put("d.core_c", core_returned)
    values.stage("d.profile", Stage(profile_with_eligibility, profile_peak))
    values.stage("d.assembly", assembly_stage)
    values.stage("d.graph", graph_stage)
    values.stage("d.scc", scc_stage)
    values.stage("d.predecessor", predecessor_stage)
    values.stage("d.core_identity", core_identity_stage)
    values.stage("d.blocker", blocker_stage)
    values.put("d.J", index_body)
    values.stage("d.index", index_stage)
    values.stage("d.native", native_stage)
    values.stage("d.validator", validator_stage)
    values.stage("terminal.native_projection", native_projection_stage)
    values.stage("terminal.v4_projection", v4_projection_stage)
    values.stage("terminal", terminal_stage)
    values.stage("wrapper", wrapper_stage)
    values.stage("independent", independent_stage)
    values.put("resident.original", old_resident)
    values.put("resident.fresh", new_resident)
    values.put("resident.base", resident_base)
    for name, value in top_terms.items():
        values.put(name, value)
    values.put("top.max", top_max)
    values.put("interval", interval)
    return values.data


def verify_record(record: Mapping[str, Any]) -> tuple[int, int]:
    schema = record.get("schema")
    if schema not in (SCHEMA, REFINED_SCHEMA, ENTRY_SCHEMA):
        raise AssertionError(f"unexpected schema {schema!r}")
    if schema == ENTRY_SCHEMA:
        if record.get("profile") != PROFILE_ENTRY:
            raise AssertionError("EntryV1 schema requires explicit profile='entry_v1'")
        profile = PROFILE_ENTRY
    else:
        if "profile" in record:
            raise AssertionError("legacy Baseline schemas must remain profile-free")
        profile = PROFILE_BASELINE
    for definition in record["input"]["definitions"]:
        if ("amplifying_fanouts" in definition) != (schema != SCHEMA):
            raise AssertionError("amplification dimension must match the explicitly versioned schema")
    expected = evaluate_input(record["input"], profile)
    transport = record["input"]["source"].get("transport")
    if transport is not None and "b12_retained_allowance" in transport:
        independent_allowance = cap(b12_retained_bound(record["input"]["source"]))
        reported = transport["b12_retained_allowance"]
        if type(reported) is not int or reported != independent_allowance:
            raise AssertionError("reported b12_retained_allowance differs from primitive extents")
    output = record["output"]
    names = [entry["name"] for entry in output]
    if len(names) != len(set(names)):
        raise AssertionError("Rust output contains duplicate names")
    actual = {entry["name"]: entry["value"] for entry in output}
    missing = sorted(expected.keys() - actual.keys())
    extra = sorted(actual.keys() - expected.keys())
    wrong = sorted(
        name for name in expected.keys() & actual.keys() if expected[name] != actual[name]
    )
    if missing or extra or wrong:
        details = {
            "missing": missing,
            "extra": extra,
            "wrong": {
                name: {"expected": expected[name], "actual": actual[name]}
                for name in wrong
            },
        }
        raise AssertionError(json.dumps(details, indent=2, sort_keys=True))
    return len(actual), actual["interval"]


def records(lines: Iterable[str]) -> Iterable[Mapping[str, Any]]:
    decoder = json.JSONDecoder()
    for line in lines:
        marker = next(
            (
                item
                for item in ("EI25_ORACLE ", "EI26_ORACLE ", "EI35_ENTRY_ORACLE ", "C4_SLICE2_ORACLE ")
                if item in line
            ),
            None,
        )
        if marker is not None:
            payload = line.split(marker, 1)[1].lstrip()
        elif line.lstrip().startswith("{\"schema\":"):
            payload = line.lstrip()
        else:
            continue
        record, _ = decoder.raw_decode(payload)
        yield record


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="*", type=Path)
    args = parser.parse_args(argv)
    sources = (
        (path.open("r", encoding="utf-8") for path in args.paths)
        if args.paths
        else [sys.stdin]
    )
    checked = 0
    for source_lines in sources:
        try:
            for record in records(source_lines):
                count, interval = verify_record(record)
                print(f"ok components={count} interval={interval}")
                checked += 1
        finally:
            if source_lines is not sys.stdin:
                source_lines.close()
    if checked == 0:
        raise SystemExit("no oracle records supplied")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
