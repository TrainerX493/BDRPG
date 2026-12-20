# Domain Docs

How the engineering skills should consume this repo's domain documentation when exploring the codebase.

## Before exploring, read these

- **`GLOSSARY.md`** at the repo root.
- **`docs/adr/`**: the ADRs that touch the area you're about to work in.

## Use the glossary's vocabulary

When your output names a domain concept (in an issue title, a refactor proposal, a hypothesis, a test name), use the term as defined in `GLOSSARY.md`. Don't drift to synonyms the glossary explicitly avoids.

If the concept you need isn't in the glossary yet, that's a signal: either you're inventing language the project doesn't use (reconsider) or there's a real gap (note it for `/domain-modeling`).

## Flag ADR conflicts

If your output contradicts an existing ADR, surface it explicitly rather than silently overriding:

> _Contradicts ADR-0007 (persistent identity retirement), but worth reopening because…_

## BDRPG precedence

`docs/MASTER-DEVELOPMENT-DIRECTIVE.md`, as amended by owner decisions in `docs/DESIGN-DECISIONS.md`, is authoritative. `GLOSSARY.md` names its concepts and `docs/adr/` records settled decisions with their rationale. Neither overrides the Master. If a glossary entry or ADR appears to conflict with the Master, flag it; don't act on it. `docs/DESIGN-DECISIONS.md` remains the evidence register and links to the ADRs.
