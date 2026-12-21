---
name: sigmaos-install2-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-install2.
---

# SigmaOS-install2 — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-install2` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-install2` |
| **Kebab** | `install2` |
| **Description** | Alternate installer (ubiquity-style) |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | Utilities |
| **Language** | unknown |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 2 |
| **Provides** | None declared |
| **Depends on** | None declared |

## 2. Current Status

- **Working State:** Implemented — see STATUS.md
- **Maturity:** implemented
- **Test Evidence:** 7 cargo #[test] cases; see STATUS.md for verification evidence
- **Next Milestone:** See STATUS.md §1 and wiki REMAINING_WORK.md backlog
- **CI Workflows:** ci.yml
- **Git State:** `main` @ 005235d; uncommitted changes present

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Installer-Specific Rules
- **Dry-Run Default:** Every destructive disk/package operation requires `--dry-run` planning first and explicit confirmation (`--destructive` + `--confirm-disk <DEV>` or equivalent) to execute.
- **Preseed Parity:** Unattended-install answers must map 1:1 onto the `SigmaOS-installer-config` schema and the d-i `preseed.cfg` in `SigmaOS-ISO`; keep field names stable once shipped.
- **Firmware Coverage:** Detect UEFI vs BIOS automatically; support both ESP and BIOS boot paths; never overwrite an existing bootloader without confirmation.
- **Encryption:** Offer LUKS2 full-disk encryption on Debian targets; never store passphrases in config files — env/secret manager only.
- **Package Authority:** Debian targets install via apt/dpkg only; Arch targets via pacman — never mix package managers in one code path.
- **Recovery & Safety:** Refuse to run against the live/installer environment or mounted target disks; every failure path must exit deterministically for CI.

### 3.3 Build & Test Commands

```sh
./tools-sigmaos.sh check
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| GNU coreutils | CLI utilities | Multiple repos exist | `--json` output, deterministic exit codes | Add `--json` to all CLI tools |

## 5. Verification Gate (before any commit)

```sh
./tools-sigmaos.sh check
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-install2`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-install2-maintenance/SKILL.md
Load: skills/sigmaos-install2-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
