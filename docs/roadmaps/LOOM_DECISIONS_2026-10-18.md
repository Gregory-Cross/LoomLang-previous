# Loom owner decisions — 2026-10-18

Every quotation below is SOURCE: the owner's exact words in the named record. I verified each record by its file SHA-256 and found each row on exactly one physical line of Claude A's session log `05db4389…jsonl`; the raw-line SHA-256 includes the LF.

---

## D18-PUB — the owner's 10-18 publication decisions

### D18-PUB-1: what to publish, the route, and the license (O-2 A, O-3 A, MIT)

**The question** (Claude A, log line 91502, 2026-10-18T18:09:26Z, presenting Codex D's owner sheet `2026-10-18-CODEX-D-OWNER-SHEET-R3`, which Codex B checked):
- **O-2, what to publish:** "A) the memory article alone, B) the article plus one other experiment, or C) wait. [A]"
- **O-3, which files and where:** "A) a public code page with the article linked, B) a single download on a website, or C) keep it internal for now. [A] This picks the route only."
- **License:** "A) MIT …, B) GPL …, C) custom written terms, or D) no license. [A]"

**The answer:** "I'll go with A on all".
- `owner-record-2026-10-18-o2-o3-license-all-a.jsonl` `6ef82b28f6a178e49c624cebac2e933ff4560236cb76c8ab6325c1422c509d47`
- line 91509 (2026-10-18T18:11:14.799Z), raw `6ef82b28…`.

So: **O-2 A** (the memory article alone), **O-3 A** (a public code page with the article linked; the route only), and **license MIT**.

### D18-PUB-2: the final O-3 answers

`owner-record-2026-10-18-final-o3-answers.jsonl` `6e563cedd8eefea4ae738ff59b5fe601275631d4c12278043c98f0052bbceab4`

**Line 91659** (2026-10-18T19:56:04.874Z, raw `f00b8b41e256a103726c1f12bc347cf83705fadfeb05e274fb2943d5285c0aee`):
- "Whose name should go on the public copyright line?" → "Your real name"
- "What license should cover the article text?" → "MIT (Recommended)"
- "For the one bundled library file whose license label doesn't match, what do you want?" → "Ship unchanged, no lawyer"
- "How should the approved files get online?" → "we can use https://github.com/Gregory-Cross/Loom"

**Line 91687** (2026-10-18T20:03:47.005Z, raw `c4dd1d8ebd3fd8026aff19b29ff9c98764c68b9c4b88088e02265011f56ca690`):
- "Should the copyright line read exactly "Copyright (c) 2026 Gregory Cross"?" → "Yes, "Gregory Cross""
- "Where should the release go, given that Gregory-Cross/Loom already holds an older, unchecked private snapshot?" → "New empty repo (Recommended)"

**So:**
- the copyright line is **"Copyright (c) 2026 Gregory Cross"**, and the **article is MIT**;
- the one bundled library file whose license label doesn't match ships **unchanged, with no lawyer**;
- the release goes to **a new, empty public repository**, not the existing `Gregory-Cross/Loom` snapshot.

SOURCE, for the identification only (not the owner's words): the file is regalloc2 0.15.1's `src/lib.rs`, whose MPL notice differs from its manifest (Codex D owner sheet R3, OUTPUT `07d01872…`; FACTS_SINCE_G0013.md:60).

### D18-PUB-3: the final yes on R8, with the upload held

`owner-record-2026-10-18-final-yes-publish-later.jsonl` `5496cb1f6ced2d044eb3ee48ed631b227b2d4e1f595d87c6c5eacac1f6a5bcce`, line 91842 (2026-10-18T21:14:38.317Z), raw `5496cb1f…`:
- "Do you approve uploading exactly these 1,448 files (fingerprint db9f7e81…) to the new public repository?" → "Yes, upload it"
- "What should the new repository be called? …" → "Can't we do this later?  I thought we weren't publishing untile the 27th/28th?"
- "Which email should appear on the public upload?" → "Other"

**So:**
- the exact R8 release, **1,448 files with fingerprint `db9f7e81…`**, is approved;
- **the upload waits for 10-27/28**, per the owner's reply quoted above;
- the repository name and the public email stay open, to be asked about 10-26.
- The "Other" answer carries no address in the record.

**Identification of the release the question named:** `db9f7e81ff3536a624648282b43ba95f4473850659808c190b8a3a236dbb8bea` (the full fingerprint, in the HANDOFFs of Codex E `2026-10-18-CODEX-E-RELEASE-R8`, Codex C `2026-10-18-CODEX-C-CHECK-RELEASE-R8` and Claude C `2026-10-18-CLAUDE-C-RELEASE-R8-REPLAY`).

**Non-claims:** nothing is uploaded or published by this record. No compiler, release-scope or phase change follows. Codex D's sheet asked a lawyer to check the file and image terms (regalloc2's file notice; petgraph's CC BY-SA image asset). The owner's 'Ship unchanged, no lawyer' covers the one mismatched file only; these three records decide nothing about the image.
