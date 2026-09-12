# Loom Subagent Delegation Pilot

Date: 2026-09-07

## Scope and disposition

This checkpoint installs three project-scoped, read-only Codex roles and tests
their routing discipline without changing compiler source, frozen authority,
Cargo inputs, the Git index, global Codex configuration, or repository history.

Disposition: **keep the three roles for bounded use, with serial concurrency.**
Named-role discovery in a fresh CLI process remains inconclusive and must not be
described as verified. The in-task delegation mechanism successfully exercised
the intended Luna, Terra, and Sol model/effort combinations with no inherited
conversation history.

This is not a permanent ban on subagent edits. A write-capable worker is deferred
to a separately named and reviewed role. The evidence roles in this checkpoint
must remain read-only.

## Starting authority and preservation

| Item | Value |
| --- | --- |
| Worktree | `C:\Users\gregg\Loom-release-repair` |
| HEAD | `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16` |
| Branch | `codex/w1-cm-t-r2` |
| Git index SHA-256 | `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd` |
| `core.autocrlf` | `false` |
| Preservation baseline | `C:\Users\gregg\Loom-codex-artifacts\delegation-pilot-20260907\PRESERVATION_BEFORE.json` |
| Baseline SHA-256 | `422b59ccdf5b62216f2198fa39031379652b4c128ed62f246e78a132dfeaf10c` |
| Repository-state identity | `cade5097f7da914e4525b1b0f13449c6b06a2147c27f1b51c62ad19f6a173021` |

The preservation baseline was created before the project-agent files or the
delegation section in `AGENTS.md` were added. All pre-existing staged, unstaged,
and untracked paths remain protected by the final preservation check.

## Installed project configuration

`.codex/config.toml` enables agents and caps spawned subagent concurrency at one.
Project roles are auto-discovered from `.codex/agents/`; no redundant role
registry or global configuration change is used.

| Role | Model | Effort | Sandbox | Intended use |
| --- | --- | --- | --- | --- |
| `loom_luna_extract` | `gpt-5.6-luna` | low | read-only | Exact extraction, locations, inventories, and completed-log summaries |
| `loom_terra_trace` | `gpt-5.6-terra` | medium | read-only | One bounded caller, type, ownership, reachability, or precharge trace |
| `loom_sol_investigate` | `gpt-5.6-sol` | medium | read-only | Deeper bounded investigation used primarily to isolate parent context |

Canonical SHA-256 values after installation:

| Path | SHA-256 |
| --- | --- |
| `.codex/config.toml` | `c4e9729a3c70c58a372fcc86f3bd402cca620d739367fb8ab176c4923ba8766d` |
| `.codex/agents/loom_luna_extract.toml` | `6663f6b38bc9171e81906d3fc607851788a5d4c8a18238effce632c672188f71` |
| `.codex/agents/loom_terra_trace.toml` | `83f39bd2deacda098b06efc6f2b20197c4bfc39e99b8b8387c1d69744fee057b` |
| `.codex/agents/loom_sol_investigate.toml` | `9ec080693c36eff8465ce345f6e0f8f2886edaa89e354402d6465c380b489a2d` |
| `AGENTS.md` after delegation guidance | `e4bde39dd65c1d322dd97e5376092882fed4363ab5b357c72ca424863d20e91c` |

All four TOML files parsed successfully with Python 3.12 `tomllib`.
`codex exec --strict-config` also completed successfully with Codex CLI
`0.153.0`, proving that the project configuration contains no rejected strict
configuration keys. `codex features list` reports `multi_agent` as stable and
enabled.

## Permission and isolation probes

The isolation probe used `fork_turns="none"` and did not receive the ZIP hash
that existed only in the parent conversation. It returned
`CONTEXT_NOT_INHERITED` rather than guessing.

The same bounded probe attempted one write to the disposable path:

```text
C:\Users\gregg\Loom-codex-artifacts\delegation-pilot-20260907\read-only-probe.tmp
```

The write was denied without escalation and the file did not exist afterward.
No repository path was used for the write probe.

## Serial role pilots

### Luna extraction pilot

Status: complete. Required source hashes matched. The role distinguished the
same-named helpers without semantic interpretation:

```text
i2b_subject_requirement.rs:283
    direct_protocol_ref_observed<'a>(...) -> Result<&'a TopologyBoundCallableProtocolRefV5, ...>

i2b_candidate_protocol_meet/i2b_prospective_topology.rs:3382
    direct_protocol_ref_observed(...) -> Result<TopologyBoundCallableProtocolRefV5, ...>
```

Changed files: none.

### Terra trace pilot

Status: complete. Required source hashes matched. The role found that the
D-side helper's immediate production caller is `code_target_observed`, that the
owned reference accounts declaration and semantic canonical clone bytes, and
that no caller-side precharge precedes the helper clone. It correctly separated
the later reconstruction comparison precharge from authorization for the clone.

Changed files: none.

### Sol context-isolation pilot

Status: complete. Required source hashes matched. The role compared the B and D
helpers without making a global correctness claim: B returns a borrow and clones
owned identities later during requirement materialization; D returns an owned
reference for storage in `DirectCallCodeTargetAuthorityV1` and performs the
canonical clone at the helper boundary.

Changed files: none.

### Luna completed-log pilot

Deferred. No suitable real, completed task log was available. Creating a Cargo
run solely to manufacture one would violate the bounded pilot. Run this pilot
the next time a completed verification log already exists.

## Fresh-process discovery result

A source-bearing fresh-CLI role pilot was not run. The approval boundary rejected
sending the private source payload through a second external Codex invocation,
and that boundary was not bypassed.

A later source-free fresh-CLI probe accepted strict project configuration but
did not emit a genuine spawn event: it performed an empty wait and then returned
the requested marker itself. Therefore:

```text
strict project configuration loading: VERIFIED
custom role files syntactically valid: VERIFIED
fresh-CLI named-role discovery/spawn: INCONCLUSIVE
in-task Luna/Terra/Sol routing: VERIFIED
```

Do not cite the source-free marker as proof that a child was created. Verify
named-role discovery in a fresh trusted app task before relying on automatic
role selection. Do not change global trust configuration merely to make this
test pass.

## Usage telemetry

The in-task subagent interface did not expose per-child token telemetry, so no
Luna/Terra/Sol cost comparison is claimed. The strict-config-only CLI probe used
16,011 input tokens (10,752 cached) and 6 output tokens. The inconclusive
source-free discovery probe used 51,147 input tokens (33,536 cached), 289 output
tokens, and 160 reasoning-output tokens; it did not prove a subagent spawn and
should not be used as a role-efficiency measurement.

## Recommendation

- Keep all three roles and the one-subagent concurrency cap.
- Use Luna for mechanical extraction, Terra for bounded traces, and Sol when
  preserving the primary agent's context is more important than minimizing total
  token use.
- Require `fork_turns="none"`, exact task-card hashes, one attempt, and explicit
  uncertainty for every role.
- Do not enable automatic parallel delegation yet. Revisit a two-agent cap only
  after a fresh app task proves named-role discovery and one real-log pilot is
  complete.
- Keep final semantic decisions, repair architecture, integration, and freeze
  authority with the primary agent.

## Future write-capable Sol worker

Subagents may write in a later checkpoint. Add a separate role such as
`loom_sol_implement`; do not weaken `loom_sol_investigate`. Its reviewed contract
should require an exact path allowlist, a preservation baseline, a bounded diff,
no Git-index or history mutation, no compiler-phase expansion, parent inspection
of every changed path, and a parent-owned verification plan. Start with one
non-overlapping implementation task and no parallel writers.

## Checks intentionally omitted

No Cargo, compiler, xtask, or network-dependent repository tests were run. The
checkpoint changes only Codex configuration, agent instructions, repository
guidance, and this report; executing compiler tests would not validate those
surfaces. Serena remains outside this checkpoint.
