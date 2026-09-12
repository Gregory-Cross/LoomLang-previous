# Loom public preview: release and disclosure plan

Recorded 2026-09-10. **Internal operational plan, not a public artifact.**
This records owner preferences and a working packaging direction. It does not
adopt language semantics, close a development gate, declare a supported subset,
authorize a public upload, or make the repository public.

## 1. Decisions and working direction

The owner's latest instruction controls the publication sequence:

| Round | Intended communities | Readiness and emphasis |
| --- | --- | --- |
| First publication | `r/vibecoding` and `r/AIprogramminglanguage` together | One usable, bounded preview; demonstrations and the factual AI-assisted development story |
| Second iteration | `r/accelerate` | Incorporate first-round feedback; explain the wider engineering motivation using demonstrated results |
| Third iteration | `r/Compilers` and `r/SideProject`, at W2-PREVIEW or later | A technically defensible language/compiler account and polished onboarding; distinct posts for the two audiences |

These are owner-selected audiences, not verified claims about their current size,
rules, or reception. Check each community's live rules immediately before posting;
adapt timing/content or ask the owner if a venue no longer fits. Do not post
identical promotional text everywhere or conceal AI involvement. The rounds are
release/feedback iterations, not automatic scheduled posts or compiler wave IDs.

Each round gets its own approved bundle and an explicit change list from the
previous public release. A later, more technical audience does not automatically
authorize deeper disclosure. Previously approved bytes do not approve new ones.

The owner favors deciding what to keep confidential rather than spending time on
a patent program. No patent-investigation or filing workstream is introduced.
This is a project priority, not a legal conclusion or permanent waiver. Speculation
about particular organizations monitoring filings is not a premise of this plan.

**Working distribution direction:** binary-only compiler, necessary runtime/library
payload, examples and release-scoped public documentation. Keep the Rust compiler
source and full internal design corpus private by default. This is not an
open-source commitment, an approved license choice, or approval to ship particular
files. Reconsider individual disclosures when their user/feedback benefit warrants
it; implementation alone is not a reason to publish a mechanism.

## 2. Release claims remain separate from publication rounds

Use the [documentary authority route](../audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json),
the selected [roadmap, section 7](LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md#7-three-release-claims),
and the applicable version-scoped [gate registry](LOOM_DEVELOPMENT_GATE_REGISTRY_v0.4-review.2.tsv).
Those records retain their authority and predecessor/migration limits; this plan
does not override them or transfer a same-spelled gate's evidence.

- Foundation Executable Preview is an owner-declared narrower release claim,
  not completion of the full `PublicLanguage` profile. Its supported constructs,
  required cases, justified departures, expected outcomes and applicable bounds
  must be fixed before choosing favorable tests. All applicable gates still apply.
- W1-FND is the first-release planning target, not a claim that it is ready now.
  W2-PREVIEW or a later accepted scope remains the owner's floor for round three.
  Earlier marketing success cannot close either gate.
- A distributed compiler executable need not be self-hosted. Shipping that
  executable does not promise that Loom programs can be emitted as standalone
  AOT executables: execution mode and generated-artifact support are separate
  advertised capabilities. No AOT, cross-platform or dynamic-model promise is made.
- Public compiler guarantees describe what is established for the named release.
  Do not present future audit stages, optimizer demonstrations, reproducibility,
  universal correctness, or test-only backend reachability as delivered guarantees.

Call the initial document **Loom Preview Language Guide** or **Public Preview
Specification**, qualified by its release claim. Do not label a Foundation-only
export “the Public Language Profile.” The existing
[profile register](../spec/drafts/specification-suite/profiles.json) explicitly
distinguishes these concepts; the draft suite itself remains unadopted.

## 3. Disclosure boundary

This is a candidate boundary for later exact approval, not an approved public file
allowlist. Unclassified material stays private. Even a language chapter can expose
future semantics or implementation strategy; “Volume I” is not a release filter.

| Candidate public material, within the selected release | Private by default |
| --- | --- |
| Tested compiler binary, required runtime/library files, version and checksums | Compiler source; developer builds, symbols and source maps; unneeded future machinery |
| Supported syntax and complete user-observable meaning, including relevant failure, effects, cleanup and limitations | Future-profile specification, research directions and unreleased capabilities |
| Getting started, tested examples, small supported library reference | Recovery/history corpus, development logs and internal review packages |
| Evidence-backed user-facing compiler contract, supported platforms/modes and a useful high-level outline | Detailed phase/typestate contracts, identity encodings, authority-transfer and optimizer algorithms |
| Reviewed public design notes explaining necessary externally visible decisions | Full ADRs, rejected alternatives, internal counterexamples and adversarial infrastructure |
| Selected conceptual explanations necessary for advertised capabilities | MasterGraph/SSG/PSG implementation and storage design; SRE, MAE and LoomLab internals |

Private mechanisms cannot justify an incomplete or misleading public contract.
Readers still need all conditions that change the meaning, acceptance or observed
outcome of advertised programs. Withhold the capability if its necessary public
explanation is not approved; do not quietly remove a caveat to make it publishable.
Binary-only delivery is not a secrecy guarantee. Published semantics and shipped
behavior also disclose information. Do not sacrifice required checks or useful
user diagnostics merely to remove implementation detail.

## 4. One internal corpus; reviewed release projections

Retain the full linear two-volume specification and private ADR corpus internally.
Build a reviewed public projection from that corpus rather than a separately
maintained sanitized specification fork. The existing guide, suite ZIPs and
review handoffs are **not approved public projections**.

An initial manually curated export can suffice if it has an exact allowlist and
binding manifest. Automated projection is a proposed later tooling increment,
not implemented by this plan. Keep disclosure metadata separate from normative
profile/applicability metadata: confidentiality is not semantic authority.

For each candidate section/file, a future inventory should identify its source
revision/anchor/hash, purpose (language contract, compiler contract, implementation
or research), disclosure status (private/unreviewed, candidate public, approved for
a named release), relevant release claim and required explanatory dependencies.
“Candidate public” is never export permission. Exact approval binds public
postimages and the final bundle, not merely a mutable source pathname.

The projection review must preserve complete definitions, assumptions, exceptions,
outcome distinctions, examples and claim qualifications. Dependency closure does
not authorize automatically copying private dependencies. If a dependency is
private, supply a separately reviewed faithful public explanation, obtain explicit
disclosure approval, or omit the affected capability. The public reader must not
need an inaccessible internal document to interpret an advertised guarantee.

The private derivation manifest can retain internal paths and mappings. Its public
counterpart should contain only approved release identifiers, public artifact
names/hashes and public links. Inspect the rendered pages and the finished archive,
including comments, embedded metadata, generated indexes, links, filenames and
assets; a scan of visible Markdown text is insufficient. An allowlist checker
can prove membership/hash/link properties, not the absence of all inferable secrets
or the semantic adequacy of an edited explanation. Those need scoped review.

## 5. Before any public upload

This checklist implements the packaging direction; it is not a new compiler gate
registry or evidence that any item has passed.

1. Pin the actual release binary/build inputs, supported platform/mode, selected
   claim and its completed applicable evidence. Run meaningful positive and
   negative examples and onboarding against the exact distribution payload on a
   clean supported environment, not only inside a developer checkout.
2. Choose distribution terms and check third-party notices/redistribution needs
   for the actual bundled payload. This plan makes no legal eligibility claim.
3. Enumerate the minimum shipped files. Review binaries and package contents for
   debug/source-path leakage, embedded internal material and unnecessary features.
   Retain private diagnostic symbols where needed. Test after final stripping or
   other packaging transformations; any later byte change needs updated binding.
4. Approve the public projection, claims, examples, release notes and posts. Bind
   hashes/version identities to the final artifacts, after signing if signing is
   selected. Checksums establish byte identity, not publisher authenticity by
   themselves; authenticity and signing choices remain to be decided.
5. Reopen the exact archive and inspect the actual public rendering and links.
   Public download pages, issue templates, CI artifacts and repository history
   count as disclosures too. Use a separately scoped distribution location; never
   turn the development repository public as a shortcut.
6. Obtain the owner's release/publication go-ahead for those exact materials,
   recheck community rules, then publish the appropriate round. Collect feedback
   before selecting the next iteration; no posting or monitoring is scheduled here.

## 6. Open choices and next useful work

The sequence and confidentiality preference are recorded; the exact first subset,
release date/name, platforms, distribution host, terms, signing/authenticity method,
public technical detail and section-level disclosure approvals remain open.
No release readiness assessment was performed for this plan.

Continue the internal specification/compiler work under its existing scope. At
the first-preview boundary, select the actual supported subset and create the
small release/disclosure inventory above. That is the next useful release task;
there is no need to build a publishing system, sanitize the whole ultimate target,
or draft all five community posts now.

Basis: owner's 2026-09-10 publication-order/confidentiality instruction and two
supplied advisory discussions. Their legal and live-community assertions were
not adopted as facts or independently researched for this internal plan.
