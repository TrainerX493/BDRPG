#!/usr/bin/env python3
"""List GLOSSARY.md terms that the audit vocabulary neither audits nor explicitly skips.

    python3 coverage.py <GLOSSARY.md> [<vocabulary.md>]

A term counts as covered when it appears (case-insensitive) anywhere in the vocabulary,
including its "Covered elsewhere" list. Exit 1 and print the missing terms otherwise, so a
full audit can't look complete while a glossary requirement goes ungraded.
"""
import re
import sys
from pathlib import Path


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__.strip().splitlines()[2].strip())
    glossary = Path(sys.argv[1]).read_text()
    vocab_path = Path(sys.argv[2]) if len(sys.argv) == 3 else Path(__file__).parent.parent / "references" / "vocabulary.md"
    vocab = vocab_path.read_text().lower()
    terms = re.findall(r"^\*\*([^*]+)\*\*:", glossary, flags=re.M)
    if not terms:
        sys.exit(f"error: no **Term**: entries found in {sys.argv[1]}")
    missing = [t for t in terms if t.lower() not in vocab]
    print(f"{len(terms) - len(missing)} of {len(terms)} glossary terms covered")
    for term in missing:
        print(f"missing: {term}")
    sys.exit(1 if missing else 0)


if __name__ == "__main__":
    main()
