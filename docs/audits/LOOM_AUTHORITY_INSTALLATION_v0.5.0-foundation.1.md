# Loom authority installation record: v0.5.0-foundation.1 (W0-B)

Status: **PROPOSED POSTIMAGE TEMPLATE.** `{{...}}` fields are filled by Codex A at the transaction: the five W0-A fields come only from the fresh entry receipt. No final-verification receipt path or hash is inserted into this record. The owner approves the filled, concrete bytes before any commit (S-3). This record installs **documentary routing only**.

## 1. Entry state (W0-A)

| Field | Value |
|---|---|
| HEAD | `3cdcffca78b10f2359265ca80d427aaf572245a1` |
| Index SHA-256 | `64c1832c731626e2158687641c8595d0280fb7c20dcae3b411f21eb0b26cd629` |
| Source inventory SHA-256 | `cb3b5f4f17fe21040b7fffe54a0c434139741303e8b0ccb505c113bdbe6043df` |
| W0-A receipt | `C:/Users/grego/.codex/reviews/2026-10-02-CODEX-A-W0B-TRANSACTION/W0A_RECEIPT.json`, SHA-256 `8b28f86cd3b32102c39ee9316b55568372bda8a0ee239bcfea21ea3bf6f4383d` |

## 2. Installed route

| Field | Value |
|---|---|
| Route | `docs/audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json`, SHA-256 `9d0b7610d88ca5d8c72c6f5614fa0d01d6257acc2bcc545a3ecd11758b708eab` (unchanged) |
| Route version and schema | `0.5.0-foundation.1`; `loom.authority-routing.v0.5-foundation.1` |
| Payload identity | `b40bcac60d2207711a314f4f5c0403575bc50940a12ef2d0c2d1dbd727e006b2` |
| Adoption record | embedded in ROUTE: file `901013ae30072f55c9774a9ffc618da3b04bbbc97a0cb109efc2e708d0b02c2b`, identity `cc466629467ae19775b796c2a66733a4d23fc855a76fb0e82d1399636906f445` (ADOPTED 2026-09-08T06:53:55Z) |
| Foundation ZIP / selected ZIP | `f06f1fb88ba97d27fc8e6851950f9b239577adad5333551e8a1501f69d29d0a3` / `4a44299290a6184b43417d0b71f0698b82fae6280365e9f72a7043c98bb1a346`: **UNVERIFIABLE_ON_THIS_HOST** (s12) |
| Routed records | 41 = 14 `input` + 17 `foundation` + 10 `preserved`; all match their pins at the transaction (RJ-4) |

## 3. Meaning

Routing for the documentary successor scope only. Retained exactly as ROUTE states: `DOCUMENTARY_SUCCESSOR_AUTHORITY_ONLY`, `implementation_authorized: false`, `conformance_claim: NONE`, no gate completion claims, `old_evidence_transferred: false`. This record authorizes no implementation, conformance, freeze or phase advancement.

## 4. Label supersession

The profile map's immutable `status = PROPOSED_NOT_ADOPTED` labels (185 rows) and `UMBRELLA_INTERPRETATION_ADDENDUM` L6 are superseded by A0-ADOPT `cc466629...` (2026-09-08T06:53:55Z). No routed byte is edited.

## 5. Scope selector

After W0-B acceptance, these records bind v0.5: the C10/I3-E and W1-CM-V5 record (owner S-4, 2026-10-01: binds v0.5 because W0-B is installed before the cutover record); the W1-UL increments, W1-TARGET, W1-O0, W1-NATIVE, W1-INTEGRATION and W1-FND records; the R4 suite freeze, R5/R12 preregistration and W4-CONF claim records. Records made before acceptance keep their stated authority and need explicit rows (M-3/M-4).

## 6. Retained predecessors

v0.3.2 compatibility (`docs/audits/LOOM_AUTHORITY_INSTALLATION_v0.3.2.md`, unchanged), the Draft.5 snapshots (never relabelled), and predecessor-lane records at their exact subjects.

## 7. Pin dispositions and carriers

Both pinned predecessors are at their pins; their approved text lives in separate, unrouted carriers:

| Record | Pin | Carrier | Carrier SHA-256 | Authority |
|---|---|---|---|---|
| I2B-D prospective topology (route [40]) | `9dee9849...` | `docs/compiler/USAGE_LINEARITY_CM_I2B_D_EI77_PRODUCER_AMENDMENT.md` | `70fed71cb42cce45d3874471eaf32f802a33827dd0ea95d335eb9ec570bfd9d8` | S-1 = R-A, owner 2026-10-01; EI77 approval `OWNER-AR2-AR3.txt` `ea7c7c1a...` |
| I2-P-A production-shaped authority (route [38]) | `a75405e0...` | `docs/compiler/USAGE_LINEARITY_CM_I2_P_A_C2_GRAMMAR_ADDENDUM.md` | `79399e897204d9ee11351e14d8ff961006715eda3037107c4692f31bd2bf9166` | P38 placement, Codex A; C2 audit |
| Placement record | — | `docs/audits/LOOM_S1_P38_DOCUMENT_PLACEMENT_2026-10-01.md` | `ab0fb40382477ee841114787ab9fdcbe4e528f7b9cd145284de835b44b51c318` | Records both placements |

Neither addendum is a forty-second routed record.

## 8. Crosswalk and ledger

| File | SHA-256 |
|---|---|
| `docs/audits/LOOM_APPLICABILITY_CROSSWALK_v0.5.0-foundation.1.tsv` | `ba397d07d9333ec4d5edbc7e2b8f9acb80aeaa2950ace4e30c115a4cb5e4c58a` |
| `docs/audits/LOOM_EVIDENCE_DISPOSITION_v0.5.0-foundation.1.tsv` | `aa6ab5a3661c64536711f79f188dfea8938d8f62f02ac30e1b4b2bda235e0f25` |

## 9. Verification receipt

The single final verification receipt is stored outside the repository. This record contains no path or hash for that final receipt, and neither a later result nor an approval is written back into this record.

After all document fields and both policy postimages are final, the external receipt binds their complete bytes, the final repository inventory, HEAD, index, both policy hashes, and each command/log result. Its hash may be recorded in a later external handoff only. The receipt is not a member of the inventory it hashes. Any postimage change after verification invalidates that verification subject and requires a fresh receipt. The entry W0-A receipt remains a separate predecessor receipt, not a final-state claim.

S-6 = M+P: `context` checks the installation record and three Markdown carriers by exact path, heading and SHA-256 under both policies. It does not follow embedded hashes or check the TSVs. Every combined installation/readiness check must also hash the actual M-3 and M-4 files directly, require the two independently reviewed SHA-256 values in section 8, and require those declarations to agree. A PASSED context result alone establishes neither TSV integrity nor W0-B completion. Required controls (corrected per Codex C C-INST-1/2): RJ-1 W0-A census; RJ-2 preimages; RJ-3 postimages and no other path; RJ-4 direct VER exit 0 with the exact nine-field success object; RJ-5 all 43 VT tests, no skip; RJ-6 XT `spec-check manifest` exit 1 with exactly the 101 legacy lines and no Foundation line; RJ-7 route digest and count from the same direct VER stdout; RJ-8 addendum reconstruction; RJ-9 no completion/authorization/conformance/transfer claim in this record; RJ-10 existing lane CURRENT/PASSED and RJ-10b installation lane CURRENT/PASSED under both policies, plus RJ-10c both direct TSV hash comparisons; RJ-11 `git diff --check`; RJ-12 carriers named here by exact hash and unrouted.

## 10. W0-B completion

**Not claimed.** W0-B completion is a separate owner decision after this record and its receipt are reviewed.

## 11. Draft.5 disposition D18

D18 listed W0-B as a blocked consumer ("Owner selects exact documentary scope; install routing separately"). This transaction installs routing for exactly the documentary scope in s3 and s5; D01-D18 keep `PROPOSED_FOR_OWNER_REVIEW` and are re-bound per row in M-3 (row X26).

## 12. Adoption payload (owner decision G3-D, 2026-10-01)

W0-B relies on the embedded A0-ADOPT record. Bounded searches (this host's user folders and the migration archive `C:\Loom`, including long paths) found no exact-byte copy of the fifteen members in the first table. Those fifteen are **UNVERIFIABLE_ON_THIS_HOST**; absence is not proof of non-existence, and no acceptance is inferred. The separate recovered review-evidence member below is not missing and does not replace any payload member.

| Member | SHA-256 |
|---|---|
| FOUNDATION_ZIP | `f06f1fb88ba97d27fc8e6851950f9b239577adad5333551e8a1501f69d29d0a3` |
| SELECTED_ZIP | `4a44299290a6184b43417d0b71f0698b82fae6280365e9f72a7043c98bb1a346` |
| A0_PACKAGE_ACCEPTANCE.json | `2959b43b3b1f554ba11751e4e6a0b2010a5f2dadd6f6afce7d511688485d7b23` |
| A0_IMPACT_ACCEPTANCE.json | `6008473bc284396611c7d8d2e2f64ebccb87a6148bf820fc26e65187b83a6dd0` |
| VALIDATION_RECEIPT.json | `e06aa10cc8546613a3b6d94f62c130cd9cac1122256f297e0becde4774b8cd1d` |
| AUTHORITY_BINDINGS.json | `81e334cc67145b5b9505a0077f126fdc2ad96b17ec2ee1e52b26ffb218976f1e` |
| ACCEPTANCE_POLICY.json | `bce0e865837d5adc05607089da358ed236823edcc84f6cfdc36d90590469d07c` |
| OWNER_DECISION.json | `871ca1707af3df680e575d4777b3307040221cbec71f3b19fe7a8ce883bf1aeb` |
| evidence/ACCEPTANCE_EVIDENCE.json | `6e97db5b2047957c3f48448d8bb55c3fefdb3369183a50653c67a0ea74caebcc` |
| evidence/REVIEW.md | `1de57f64445aeaf09449323b71c2cab2514702eb116c2f1a61142561cbd243be` |
| PAYLOAD_INDEX.json | `b40bcac60d2207711a314f4f5c0403575bc50940a12ef2d0c2d1dbd727e006b2` |
| SELECTED_POSTIMAGE:LOCAL_STATIC_ALGEBRA_SELECTION_PAYLOAD.md | `ec62bb2718ae4421d10fe7bb4650165ef4f6dbe51c0df8fcd30481f09af08dcc` |
| SELECTED_POSTIMAGE:LOCAL_STATIC_ALGEBRA_ADAPTER_CONTRACT.md | `15e7b2496c8170d5bc728e3047cd9de98966fcf37dac961b288e12b527da8964` |
| SELECTED_POSTIMAGE:LOCAL_STATIC_ALGEBRA_MIGRATION_MATRIX.tsv | `6ef4e62471fe26c1902dac380cfeadf83ce770958c76a90b93aca27f95e3fd57` |
| SELECTED_POSTIMAGE:FIXTURE_INVENTORY.json | `bb3ac938e54500ce6648411b84aa67c720379fbcdf47f8c45afad475f4b311d0` |

Recovered separately as review evidence only:

| Member | SHA-256 |
|---|---|
| evidence/SUPPLIED_PASS_REVIEW.txt (recovered as review evidence only) | `1bd301d18739932e74b1e341398bdb56c426f478163517589724997c9c227e1f` |

## 13. R1C (owner decision T-1, 2026-10-01)

R1C is **SCHEDULED FOR THE CUTOVER SNAPSHOT**, not passed. A current read-only presence check found stable MSVC Rust 1.99.0, VS 2022 C++ Build Tools, the compiler/linker libraries and Windows SDK libraries; its receipt is `C:/Users/grego/.codex/reviews/2026-10-01-CODEX-A-W0B-S4-S5-S6-RECEIPT/MSVC_PREREQUISITE_PRESENCE.json`, SHA-256 `472bbb4058b8b3e4e9405fd26e2a1e7575d8a330242f6606671694cf567d5992`. This verifies installation metadata/file presence only, not a successful build, link or R1C execution, and does not change an earlier receipt's pending status. GNU 1.96.1 remains the build baseline. RJ-6 is not R1C-equivalent evidence.
