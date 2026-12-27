# Skill maintenance

Read this when installing or updating skill forks; [WORKFLOW § Skills](WORKFLOW.md#skills) retains owner-approval rules.

### Sources

| Collection | Maintained at | Installed with | Installed revision |
|---|---|---|---|
| Engineering skills | Fork [TrainerX493/skills](https://github.com/TrainerX493/skills) of [mattpocock/skills](https://github.com/mattpocock/skills), clone at `~/Projects/skills` | skills.sh: canonical copies in `~/.agents/skills`, linked into `~/.claude/skills` | 2026-12-22 · `49eb2ec` (upstream `6634aff` plus the Z-Stack hooks and a shorter `pr` body) |
| Z-Stack | Fork [TrainerX493/z-stack](https://github.com/TrainerX493/z-stack) of [duolahypercho/z-stack](https://github.com/duolahypercho/z-stack), clone at `~/Projects/z-stack` | Claude Code and Codex plugin `z-stack@z-stack` from the fork's marketplace; pi package `git:github.com/TrainerX493/z-stack` | 2026-12-23 · `87e75d4`, version `0.10.0-fork.2` (upstream `0371b3c` plus the fork changes, without its 3D asset and lookdev skills) |
| `bdm-editor-audit` | This repository, [.claude/skills/bdm-editor-audit/](../../.claude/skills/bdm-editor-audit/) | Discovered by Claude Code in this repository only | Versioned with BDRPG |

Each fork's `FORK.md` lists its changes and update steps; after an update, record the new revision in the table above. Both forks are public, so they hold only project-neutral changes; BDRPG-specific rules live in [docs/agents/](../agents/). The engineering-skill hooks act only in repositories with `docs/agents/z-stack.md`, so other projects keep upstream behavior. The Z-Stack fork's changes apply everywhere but are generic: native-app capture guidance, commit-pinned links and no bundled provider (its `FORK.md` lists them). Each clone's `upstream` remote is fetch-only. Never push to the original authors' repositories.

Don't edit installed copies. Change a skill in its fork (or, for project rules, in [docs/agents/](../agents/)), push, and reinstall.
