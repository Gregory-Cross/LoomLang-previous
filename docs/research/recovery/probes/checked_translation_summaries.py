#!/usr/bin/env python3
"""New finite illustration for the CORE9 plan review; not recovered Loom code.

A source block is a finite list of fixed mathematical-integer offsets. Each
source step adds one offset and reports IntegerOverflow if its result leaves
[LOW, HIGH]. The chosen observation is only the final value or that status:
there are no effects, resource observations, or observable failure positions.

The summary retains total offset and minimum/maximum prefix offsets, including
zero. Its calculations use exact Python integers, not the simulated source
arithmetic. No compiler, production authorization, or speed benchmark is tested.
"""
from __future__ import annotations

import argparse
import hashlib
import itertools
import json
import platform
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable

LOW, HIGH = -4, 3
OFFSETS = (-2, -1, 0, 1, 2)
Observation = tuple[str, int | None]


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


@dataclass(frozen=True)
class Summary:
    delta: int
    minimum_prefix: int
    maximum_prefix: int

    def then(self, other: Summary) -> Summary:
        return Summary(
            self.delta + other.delta,
            min(self.minimum_prefix, self.delta + other.minimum_prefix),
            max(self.maximum_prefix, self.delta + other.maximum_prefix),
        )

    def interval(self) -> tuple[int, int]:
        # lower > upper denotes the empty successful-input domain.
        return LOW - self.minimum_prefix, HIGH - self.maximum_prefix

    def execute(self, value: int) -> Observation:
        require(LOW <= value <= HIGH, 'input outside declared source carrier')
        lower, upper = self.interval()
        if lower <= value <= upper:
            return ('Success', value + self.delta)
        return ('IntegerOverflow', None)


IDENTITY = Summary(0, 0, 0)


def summarize(offsets: Iterable[int]) -> Summary:
    # Direct prefix accumulation, independent of Summary.then.
    total = minimum = maximum = 0
    for offset in offsets:
        total += offset
        minimum, maximum = min(minimum, total), max(maximum, total)
    return Summary(total, minimum, maximum)


def direct(offsets: Iterable[int], value: int) -> Observation:
    require(LOW <= value <= HIGH, 'input outside declared source carrier')
    for offset in offsets:
        value += offset
        if value < LOW or value > HIGH:
            return ('IntegerOverflow', None)
    return ('Success', value)


def first_failure(offsets: Iterable[int], value: int) -> int | None:
    for index, offset in enumerate(offsets, 1):
        value += offset
        if value < LOW or value > HIGH:
            return index
    return None


def sequences(max_length: int) -> list[tuple[int, ...]]:
    return [seq for n in range(max_length + 1)
            for seq in itertools.product(OFFSETS, repeat=n)]


def power(summary: Summary, repetitions: int) -> tuple[Summary, int]:
    require(type(repetitions) is int and repetitions >= 0,
            'repetitions must be a nonnegative integer')
    result, base, count = IDENTITY, summary, 0
    remaining = repetitions
    while remaining:
        if remaining & 1:
            result = result.then(base)
            count += 1
        remaining >>= 1
        if remaining:
            base = base.then(base)
            count += 1
    return result, count


def run() -> dict:
    blocks = sequences(5)
    comparisons = split_checks = 0
    for block in blocks:
        summary = summarize(block)
        for value in range(LOW, HIGH + 1):
            require(direct(block, value) == summary.execute(value),
                    f'direct/summary mismatch: {block}, {value}')
            comparisons += 1
        for split in range(len(block) + 1):
            joined = summarize(block[:split]).then(summarize(block[split:]))
            require(joined == summary, f'composition mismatch: {block}, {split}')
            split_checks += 1
        require(IDENTITY.then(summary) == summary == summary.then(IDENTITY),
                'identity failed')

    short = sequences(2)
    associativity_checks = 0
    for a, b, c in itertools.product(short, repeat=3):
        sa, sb, sc = summarize(a), summarize(b), summarize(c)
        require(sa.then(sb).then(sc) == sa.then(sb.then(sc)), 'associativity failed')
        require(sa.then(sb).then(sc) == summarize(a + b + c),
                'composed summary disagrees with concatenated source')
        associativity_checks += 1

    repetition_cases = repetition_comparisons = 0
    max_compositions = 0
    for block in sequences(3):
        for repetitions in range(17):
            summary, compositions = power(summarize(block), repetitions)
            max_compositions = max(max_compositions, compositions)
            require(summary == summarize(block * repetitions), 'power mismatch')
            for value in range(LOW, HIGH + 1):
                require(summary.execute(value) == direct(block * repetitions, value),
                        'repeated execution mismatch')
                repetition_comparisons += 1
            repetition_cases += 1

    up_down, down_up = (1, -1), (-1, 1)
    require(direct(up_down, HIGH) != IDENTITY.execute(HIGH),
            'net-offset-only negative failed')
    require(summarize(up_down).interval() == (-4, 2), 'wrong up/down domain')
    require(summarize(down_up).interval() == (-3, 3), 'wrong down/up domain')
    left, right = (1, -1), (0, 1, -1)
    require(summarize(left) == summarize(right), 'negative requires equal summaries')
    require(first_failure(left, HIGH) == 1 and first_failure(right, HIGH) == 2,
            'failure-position negative failed')

    return {
        'scope': 'NEW_FINITE_REFERENCE_EXPERIMENT_NOT_LOOM_CONFORMANCE',
        'python': platform.python_version(),
        'source_range': [LOW, HIGH],
        'offset_alphabet': list(OFFSETS),
        'maximum_block_length': 5,
        'blocks': len(blocks),
        'direct_summary_observation_comparisons': comparisons,
        'split_composition_checks': split_checks,
        'short_block_associativity_checks': associativity_checks,
        'repetition_cases': repetition_cases,
        'repetition_observation_comparisons': repetition_comparisons,
        'maximum_power_compositions_in_tested_cases': max_compositions,
        'controls': {
            'up_then_down_summary': [0, 0, 1],
            'up_then_down_success_interval': [-4, 2],
            'down_then_up_summary': [0, -1, 0],
            'down_then_up_success_interval': [-3, 3],
            'net_offset_alone_loses_overflow': True,
            'failure_position_is_not_preserved_by_this_summary': True,
        },
        'status': 'PASS',
        'limitations': [
            'Only final value or one common overflow status is observed.',
            'Offsets are fixed; no effectful or failing offset expressions are modeled.',
            'Summary arithmetic is exact, not bounded source arithmetic.',
            'No runtime, compiler, storage, or speedup measurements were made.',
            'The finite tests illustrate the separate general prefix argument; they do not prove arbitrary compiler correctness.',
        ],
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    result = run()
    result['probe_source_sha256'] = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    text = json.dumps(result, indent=2, sort_keys=True) + '\n'
    if args.output:
        with args.output.open('x', encoding='utf-8', newline='\n') as handle:
            handle.write(text)
    print(text, end='')


if __name__ == '__main__':
    main()
