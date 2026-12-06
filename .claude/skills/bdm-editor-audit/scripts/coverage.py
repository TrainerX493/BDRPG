#!/usr/bin/env python3
"""List GLOSSARY.md terms that no audit item names in its head.

    python3 coverage.py <GLOSSARY.md> [<vocabulary.md>]

An item's head is the text of a vocabulary bullet before its " — " description. A term
counts as covered only when it appears (case-insensitive) in some item's head, so a passing
mention in a description doesn't hide an ungraded requirement. Exits 1 and prints the
missing terms otherwise.
"""
import re
import sys
from pathlib import Path


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__.strip().splitlines()[2].strip())
    glossary = Path(sys.argv[1]).read_text()
    vocab_path = Path(sys.argv[2]) if len(sys.argv) == 3 else Path(__file__).parent.parent / "references" / "vocabulary.md"
    heads = " ".join(line.split(" — ", 1)[0] for line in vocab_path.read_text().splitlines()
                     if line.startswith("- ")).lower()
    terms = re.findall(r"^\*\*([^*]+)\*\*:", glossary, flags=re.M)
    if not terms:
        sys.exit(f"error: no **Term**: entries found in {sys.argv[1]}")
    missing = [t for t in terms if t.lower() not in heads]
    print(f"{len(terms) - len(missing)} of {len(terms)} glossary terms named in an audit item")
    for term in missing:
        print(f"missing: {term}")
    sys.exit(1 if missing else 0)


if __name__ == "__main__":
    main()
