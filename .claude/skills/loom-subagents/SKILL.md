---
name: loom-subagents
description: Use in a Loom Claude session before a long read, a wide search or bulky mechanical work. Sends it to a Haiku or Sonnet subagent and checks the result, which keeps the session's context small and saves usage. Not for judgment, assigned reviews, measurement or commits.
---

# Cheap subagents for Claude sessions

A subagent's reading stays out of your context, and every later message of yours pays for that context, so a cheap child saves twice. The catch: a `general-purpose` child inherits your model unless you say otherwise, which is why most past subagent use still ran on the parent's Opus or Fable. **Always name the model.**

## What to send

- **Send:** listing, counting, hashing and byte checks over many files; finding where something is across many files; reading a long document or package to pull out named facts; summarizing a finished log; checking a list of citations against their sources.
- **Keep:** verdicts, design, findings you will sign, owner or authority questions, and a review or measurement your card gives you. Also keep anything you can finish in a few tool calls, and any read you need in your own context to do the work.

## Which child

| Work | Agent tool call |
|---|---|
| Fully specified, rote | `subagent_type: "rote-haiku"` (it sets its own model and effort) |
| Finding things across many files | `subagent_type: "Explore"`, `model: "haiku"`, `effort: "xhigh"` |
| Bounded reading that needs some sense | `subagent_type: "general-purpose"`, `model: "sonnet"`, `effort: "medium"` |
| The same, with intricate rules | `subagent_type: "general-purpose"`, `model: "sonnet"`, `effort: "high"`; never Sonnet above high |

Set `effort` as the table says; this skill is the instruction the tool asks for. For anything harder, do it yourself rather than spawning Opus or Fable.

Top-level Claude sessions (owner, 2026-11-09; moved from AGENTS.md) run Fable 5.2 (`claude-fable-5-2`) at `low` to `high`, or Opus 5.5 at `low` or `medium` for cheaper work. Claude A sets this when it starts a lane; you don't change your own.

## The brief

The child knows only what you tell it. Give it one goal, exact paths, what you've already ruled out, and the output's shape and size limit. Ask for conclusions with paths and line numbers, not file dumps. Batch related questions into one child, and run independent ones in parallel.

Pass on your card's limits, plus these: read-only unless told to write one named file outside the repository; no Git mutation, builds, slots, network, settings changes or messages to other agents; delete or move nothing; stay out of `withheld\`, `ANSWERS\`, credential files and anything else the card excludes.

## Check before relying on it

Re-derive a sample yourself, such as a re-hash, a grep or a spot read, and check everything decisive in full. A child's word isn't evidence. If the sample fails, do that part yourself.

## What this doesn't change

- A child under you isn't an independent reviewer.
- Non-author measurements stay with Claude C, or a Claude on Fable `high`. Native builds and slots stay with the session holding the card.
- Commits stay with Claude D.

## Report

One line in your HANDOFF: what went to which child, and what you checked. No grades or telemetry.
