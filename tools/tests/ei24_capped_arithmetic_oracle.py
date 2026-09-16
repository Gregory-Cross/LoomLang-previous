#!/usr/bin/env python3
"""Deterministic arbitrary-precision oracle for the EI24 stdin adapter."""

from __future__ import annotations

import subprocess
import sys


C = 12_582_912
T = C + 1
M = 1_048_576
U64_MAX = (1 << 64) - 1


def original_history(nodes, q, explicit, free, constructions):
    # A zero factor decides the original expression without materializing 2**free.
    if nodes == 0 or q == 0 or constructions == 0:
        return 0
    # With all factors positive and free > 4096, B >= 2**4097, hence H > M.
    if free > 4096:
        return M
    generation = q * (explicit + 1) * 2**free
    breadth = generation * constructions
    raw = 2 * nodes * (
        breadth * (breadth + 1) // 2 + generation * breadth
    )
    return min(M, raw)


def original_reconstruction(prior, h, k):
    if h > M:
        return "ERROR"
    raw = min(prior, M - h) + 4 * h + 2 * max(h, k)
    return str(min(T, raw))


def original_raw_history(nodes, q, explicit, free, constructions):
    generation = q * (explicit + 1) * 2**free
    breadth = generation * constructions
    return 2 * nodes * (
        breadth * (breadth + 1) // 2 + generation * breadth
    )


def bad_capped_before_division_raw(nodes, q, explicit, free, constructions):
    generation = q * (explicit + 1) * 2**free
    breadth = generation * constructions
    bad_triangle = min(T, breadth * (breadth + 1)) // 2
    return 2 * nodes * (bad_triangle + generation * breadth)


def main():
    if len(sys.argv) != 2:
        print("usage: oracle.py COMPILED_EXECUTABLE", file=sys.stderr)
        return 2

    cases = []
    counts = {name: 0 for name in ("add", "mul", "pow2", "history", "reconstruction")}

    def add_case(command, expected):
        operation = command.split(" ", 1)[0]
        counts[operation] += 1
        cases.append((command, str(expected)))

    boundaries = [0, 1, M - 1, M, M + 1, C - 1, C, T, U64_MAX]
    for left in boundaries:
        for right in boundaries:
            add_case(f"add {left} {right}", min(T, left + right))
            add_case(f"mul {left} {right}", min(T, left * right))

    for exponent in list(range(0, 81)) + [255, 4096, U64_MAX]:
        expected = T if exponent >= 24 else 2**exponent
        add_case(f"pow2 {exponent}", expected)

    for nodes in [0, 1, 2, 17, M, U64_MAX]:
        for q in [0, 1, 2, 31, U64_MAX]:
            for explicit in [0, 1, 7, C, U64_MAX]:
                for free in [0, 1, 9, 10, 23, 24, 63, U64_MAX]:
                    for constructions in [0, 1, 2, 1024, U64_MAX]:
                        expected = original_history(
                            nodes, q, explicit, free, constructions
                        )
                        add_case(
                            f"history {nodes} {q} {explicit} {free} {constructions}",
                            expected,
                        )

    # A dense finite construction range keeps the original division expression
    # in the differential corpus instead of sharing Rust's normalized rewrite.
    for constructions in range(0, 4097):
        add_case(
            f"history 1 1 0 0 {constructions}",
            original_history(1, 1, 0, 0, constructions),
        )

    for prior in boundaries:
        for h in [0, 1, M - 1, M, M + 1, U64_MAX]:
            for k in boundaries:
                add_case(
                    f"reconstruction {prior} {h} {k}",
                    original_reconstruction(prior, h, k),
                )

    distinguishing = sum(
        original_raw_history(1, 1, 0, 0, constructions)
        != bad_capped_before_division_raw(1, 1, 0, 0, constructions)
        for constructions in range(1, 4097)
    )
    if distinguishing == 0:
        raise AssertionError("finite range did not distinguish capped-before-division raw H")
    if len(cases) < 1000:
        raise AssertionError("deterministic differential corpus is too small")

    process = subprocess.run(
        [sys.argv[1]],
        input="\n".join(command for command, _ in cases) + "\n",
        text=True,
        capture_output=True,
        check=False,
    )
    actual = process.stdout.splitlines()
    failures = []
    if process.returncode != 0:
        failures.append(f"adapter exit={process.returncode} stderr={process.stderr!r}")
    if len(actual) != len(cases):
        failures.append(f"line count actual={len(actual)} expected={len(cases)}")
    for index, ((command, expected), observed) in enumerate(zip(cases, actual), 1):
        if observed != expected:
            failures.append(
                f"case {index}: {command!r}: actual={observed!r} expected={expected!r}"
            )
            if len(failures) == 10:
                break
    if failures:
        print("FAILED", file=sys.stderr)
        print("\n".join(failures), file=sys.stderr)
        return 1

    summary = " ".join(f"{name}={counts[name]}" for name in counts)
    print(
        f"OK cases={len(cases)} {summary} "
        f"raw_division_distinguishers={distinguishing}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
