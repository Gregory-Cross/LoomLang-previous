# LEGACY material retained for compatibility and historical reference

The files in this folder are legacy specifications. They are neither the current target nor part of the specification suite.

- The installed target specification is [docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md](../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md), as bound by the [authority routing record](../audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json).
- The [specification suite](../spec/drafts/specification-suite/README.md) is a separate, unadopted draft. It is not installed authority and has not superseded the target.
- The preserved legacy requirements manifest, [docs/requirements.toml](../requirements.toml), cites these files under their original path `docs/specfications/`. The reviewed compatibility relocation ([note](../tooling/LOOM_COMPATIBILITY_RELOCATIONS.md), [mapping](../audits/LOOM_COMPATIBILITY_RELOCATIONS_v1.json)) maps those citations to exactly this folder, and decision ADL-ADOPT-003 in [architecture-decisions.toml](../architecture-decisions.toml) keeps that path compatibility stable until a separate atomic migration.
- The files' bytes are preserved. Moving this folder belongs to that separately reviewed migration.
