# Loom, previous version (2026)

This repository is the previous version of **Loom**, an experimental programming language and compiler, written in Rust from July to November 2026. It is no longer developed. The current version, a clean-slate redesign, is at **[Gregory-Cross/LoomLang](https://github.com/Gregory-Cross/LoomLang)**.

Loom was built by Gregory Cross directing AI agents: Claude sessions and OpenAI Codex agents.

## What it tried to do

Old Loom bet that a compiler makes better decisions when it answers three questions separately and checks each answer:
- **What a value means:** the set of values, and the laws its operations obey, for example that addition is associative.
- **What the program may do with it:** its effects, how it may fail, and whether it may be copied or dropped.
- **How the machine stores it:** bytes, tags, reference counts and calling conventions.

To carry this out, it:
- **Represented programs as compositions of a few standard building blocks:** identity, "do this, then that", pairs, choices and function-making. This is a *categorical* intermediate representation, in `src/pcg/`.
- **Checked every stage:** programs passed through stages that each accept only the fully checked output of the one before. Rust's type system enforced this ("typestate").
- **Tracked ownership:** every value in its low-level form (`src/lir/`) was marked owned, borrowed or static, and cleanup was placed by checkable rules.
- **Generated native code:** x86-64 machine code, with a just-in-time compiler in `src/codegen/`.
- **Had a research side:** LoomLab looked for structure in hard problems such as the travelling-salesman problem. Tools in `tools/` translated small Lean functions and imported Lean mathematics.

## How far it got

- **Scale:** over half a million lines of Rust and more than 4,000 test functions.
- **What worked, on test routes:** native code generation, the ownership checks, the effect audit, and the checked stages up to the effect-audit stage. Demo programs in `tests/fixtures/demo/` ran natively on test-only routes. Two examples are an editable factorial and a Sierpinski-carpet image.
- **What never existed:** a complete compiler from source text to native program. The language guide (`docs/guide/LOOM_LANGUAGE_AND_COMPILER_GUIDE.md`, September 2026) says the main pipeline stops at the effect-audited stage. The rules for copying and dropping values were specified but never implemented. There was no ahead-of-time compilation, only JIT.
- **The November review:** in early November 2026, a separate AI session reviewed the code against the design (`cloud-reports/REDESIGN_REVIEW.md` on branch `cloud/redesign-review-1`). It found the central idea only thinly present in the code:
  - no part of a program was shared by content;
  - nothing tied the three questions together;
  - the compiler's laws were a fixed list of names;
  - much recent work had gone off the main path.

## Why it stopped

The owner restarted from a clean slate in November 2026, for three reasons:
- the project was not close to a working compiler to show, let alone a polished one;
- the JIT-only design was a dead end;
- the owner is not a language-design expert, and judged that the newest AI models could guide many design choices better.

## Finding your way

| Branch | What it is |
|---|---|
| `main` (default) | The state on 2026-11-05 |
| `codex/w1-cm-t-r2` | The release line, last commit 2026-11-10 |
| `mainline/w1-fnd` | The main line, last commit 2026-11-10 |
| `cloud/*` | Eight short experiments from early November, including the review |
| others | Earlier work branches from July and August |

Useful places:
- `docs/guide/`: the language and compiler guide;
- `docs/roadmaps/`: status and decisions;
- `src/`: the compiler;
- `tests/fixtures/demo/`: demo programs;
- `examples/`: Rust programs that drive LoomLab;
- `research/`.

Many documents cite paths on the author's machine (`C:\...`) and work folders that are not in this repository.

## About this copy

This public copy has the same files, history, branches and tags as the private original, with one exception: the owner's personal email address in commit and tag metadata was replaced with a GitHub no-reply address. Because of that, commit IDs differ from the ones some documents cite.

## License

MIT, copyright Gregory Cross (see `LICENSE` on `main`). It covers every branch of this repository. Three skill folders under `.agents/skills/` each carry their own upstream MIT license, in `LICENSE-upstream.txt`.
