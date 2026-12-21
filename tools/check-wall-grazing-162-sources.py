"""Check the fixed #162 wall-grazing source package; do not run Bend."""
from hashlib import sha256
from pathlib import Path, PurePosixPath
import re
from stat import S_ISDIR, S_ISREG
import sys


MODEL = re.compile(r"model/(?:approved_contact/)?[a-z][a-z0-9_]*\.bend")
IDENT = r"[A-Za-z_][A-Za-z_0-9]*"
DECL = re.compile(rf"(def|type) ({IDENT})\b")
IMPORT = re.compile(rf"import \./([a-z][a-z0-9_]*(?:/[a-z][a-z0-9_]*)?\.bend) as ({IDENT})")
QUALIFIED = re.compile(rf"(?<![A-Za-z_0-9.])({IDENT})(?:\.{IDENT})+(?![A-Za-z_0-9.])")
CONSTRUCTOR = re.compile(r"  ([A-Z][A-Za-z0-9_]*)\{")
BASE_PREFIXES = {"Nat", "Bool", "List", "Maybe", "Cmp", "Equal"}
DIRECTORIES = {"laws", "model", "model/approved_contact", "evidence"}
MAX_BYTES = 64 * 1024
MEMBER_TABLE_SHA256 = "3e08da09d38ae808b38053bf84d024eb4e00790cbcf7ec68a9b03d3fe72d4784"
FROZEN_ROOTS = {
    ("model/w500_actual_closed_trace.bend", "w500_actual_closed_out_and_back"): "W500",
    ("model/w600_actual_closed_halted_trace.bend", "w600_actual_run_halts_retaining_west"): "W600",
}


class GateError(ValueError):
    """A checked source or expectation differed."""


def require(ok, reason):
    if not ok:
        raise GateError(reason)


def digest(data):
    return sha256(data).hexdigest()


def pinned_files(root, expected):
    """Exact regular-file inventory and full-file evidence pins."""
    require(root.is_absolute() and root.resolve() == root and S_ISDIR(root.lstat().st_mode),
            "expected a canonical package directory")
    want_dirs = set()
    for name in expected:
        rel = PurePosixPath(name)
        require(not rel.is_absolute() and ".." not in rel.parts and rel.as_posix() == name and
                bool(rel.name), f"noncanonical pinned path: {name}")
        want_dirs.update(p.as_posix() for p in rel.parents if p != PurePosixPath("."))
    require(want_dirs <= DIRECTORIES, "out-of-scope expected directory")
    actual = {}
    pending = [root]
    while pending:
        for path in pending.pop().iterdir():
            name = path.relative_to(root).as_posix()
            mode = path.lstat().st_mode
            if S_ISDIR(mode):
                require(name in want_dirs, f"unexpected directory: {name}")
                pending.append(path)
            else:
                require(S_ISREG(mode), f"not a regular file: {name}")
                actual[name] = path
    require(actual.keys() == expected.keys(),
            f"inventory mismatch: missing {sorted(expected.keys()-actual.keys())}, "
            f"extra {sorted(actual.keys()-expected.keys())}")
    data = {}
    for name, path in actual.items():
        with path.open("rb") as source:
            raw = source.read(MAX_BYTES + 1)
        require(len(raw) <= MAX_BYTES and digest(raw) == expected[name], f"full-file pin: {name}")
        data[name] = raw
    return data


def lines(raw):
    require(raw.endswith(b"\n") and b"\r" not in raw, "expected LF-terminated source")
    return [line + "\n" for line in raw.decode("utf-8").split("\n")[:-1]]


def imports(module, source):
    """Recognize only the real two import forms in the frozen package."""
    require(MODEL.fullmatch(module) is not None, f"out-of-scope module: {module}")
    out = {}
    seen_decl = False
    for line in lines(source):
        if DECL.match(line):
            seen_decl = True
        if not line.strip().startswith("import "):
            continue
        require(not seen_decl, f"late import in {module}")
        if line == "import Base\n":
            alias, target = "-", "Base"
        else:
            match = IMPORT.fullmatch(line[:-1])
            require(match is not None, f"unsupported import in {module}")
            rel, alias = match.groups()
            target = (PurePosixPath(module).parent / rel).as_posix()
            require(MODEL.fullmatch(target) is not None, f"out-of-scope import in {module}")
        require(alias not in out, f"duplicate import alias {alias} in {module}")
        out[alias] = target
    require(out.get("-") == "Base", f"missing Base import in {module}")
    return out


def physical_closure(sources, entry):
    """Return the exact reachable files and directed (file, alias, target) rows."""
    reached, edges, active = set(), set(), set()

    def visit(module):
        require(module not in active, f"cyclic import: {module}")
        if module in reached:
            return
        require(module in sources, f"missing import: {module}")
        active.add(module)
        for alias, target in imports(module, sources[module]).items():
            edges.add((module, alias, target))
            if target != "Base":
                visit(target)
        active.remove(module)
        reached.add(module)

    visit(entry)
    return reached, edges


def blocks(source):
    """Source blocks, including interior comments, excluding trailing top-level notes."""
    src = lines(source)
    heads = [(i, match.group(1), match.group(2)) for i, line in enumerate(src)
             if (match := DECL.match(line))]
    out = {}
    for j, (start, kind, name) in enumerate(heads):
        end = heads[j + 1][0] if j + 1 < len(heads) else len(src)
        while end > start and (not src[end - 1].strip() or src[end - 1].startswith("#")):
            end -= 1
        require(name not in out, f"duplicate declaration: {name}")
        out[name] = (kind, "".join(src[start:end]).encode("utf-8"))
    return out


def root_type(block, name):
    """Extract delimited header bytes; do not validate the type or equality."""
    src = lines(block)
    require(src[0].rstrip("\n").rstrip() == f"def {name}() ->", f"wrong root form: {name}")
    pairs = {"{": "}", "(": ")", "[": "]"}
    stack = []
    opened = False
    for i, line in enumerate(src[1:], 1):
        code = line.split("#", 1)[0].strip()
        require(not any(q in code for q in "\"'"), f"unsupported root text: {name}")
        for j, ch in enumerate(code):
            if not opened:
                require(ch == "{", f"missing outer type braces: {name}")
                opened = True
            if ch in pairs:
                stack.append(pairs[ch])
            elif ch in pairs.values():
                require(bool(stack) and stack.pop() == ch, f"unbalanced headers: {name}")
            elif not stack and ch == ":":
                require(not code[j + 1:] and any(x.strip() for x in src[i + 1:]),
                        f"expected standalone signature and body: {name}")
                return "".join(src[:i + 1]).encode("utf-8")
            elif not stack:
                require(ch.isspace(), f"unexpected text after root type: {name}")
    raise GateError(f"missing outer signature colon: {name}")


def owner(declarations, symbol):
    candidates = {symbol} if symbol in declarations else set()
    for name, (kind, data) in declarations.items():
        if kind == "type" and any((m := CONSTRUCTOR.match(line)) and m[1] == symbol
                                  for line in lines(data)[1:]):
            candidates.add(name)
    require(len(candidates) == 1, f"missing or ambiguous target: {symbol}")
    return candidates.pop()


def frozen_members(entry, raw):
    """Use the independently enumerated membership from checked package bytes."""
    require(entry in FROZEN_ROOTS, "not a frozen wall-grazing root")
    require(len(raw) <= MAX_BYTES and digest(raw) == MEMBER_TABLE_SHA256,
            "detached membership table pin mismatch")
    heading, *rows = raw.decode("ascii").splitlines()
    require(heading == "case\tmodule\tdeclaration", "wrong membership table heading")
    sets = {"W500": set(), "W600": set()}
    for row in rows:
        case, module, declaration = row.split("\t")
        require(case in sets and MODEL.fullmatch(module) and re.fullmatch(IDENT, declaration),
                "invalid frozen membership row")
        member = (module, declaration)
        require(member not in sets[case], "duplicate frozen membership row")
        sets[case].add(member)
    return frozenset(sets[FROZEN_ROOTS[entry]])


def meaning(sources, root, def_pins, expected_imports, expected_uses, member_bytes):
    """Verify one frozen root against the separate project membership pin."""
    members = frozen_members((root[0], root[1]), member_bytes)
    _check_meaning(sources, root, def_pins, expected_imports, expected_uses, members)


def _check_meaning(sources, root, def_pins, expected_imports, expected_uses, members):
    """Core check; the real entry point chooses the named set, not its caller."""
    supplied = def_pins.keys()
    require(supplied == members,
            f"meaning member set mismatch: missing {sorted(members-supplied)}, "
            f"extra {sorted(supplied-members)}")
    module, name, header_digest = root
    entry = (module, name)
    need = {module} | {mod for mod, _ in def_pins}
    require(need <= sources.keys(), "missing definition module")
    parsed = {mod: blocks(sources[mod]) for mod in need}

    def block(mod, symbol):
        require(symbol in parsed[mod], f"missing declaration: {mod}:{symbol}")
        return parsed[mod][symbol][1]

    header = root_type(block(*entry), name)
    require(digest(header) == header_digest, f"root-type pin: {module}:{name}")
    selected = {entry: header}
    for (mod, symbol), expected in def_pins.items():
        require((mod, symbol) != entry, "root must not also pin the proof body")
        definition = block(mod, symbol)
        require(digest(definition) == expected, f"definition pin: {mod}:{symbol}")
        selected[mod, symbol] = definition

    bindings, uses = set(), set()
    for (mod, symbol), data in selected.items():
        aliases = imports(mod, sources[mod])
        code = "\n".join(line.split("#", 1)[0] for line in lines(data))
        require(not any(q in code for q in "\"'"), f"unsupported quoted text: {mod}:{symbol}")
        for match in QUALIFIED.finditer(code):
            spelling = match[0]
            parts = spelling.split(".")
            require(len(parts) == 2, f"unsupported qualified name: {spelling}")
            alias, target_symbol = parts
            if alias not in aliases:
                require(alias in BASE_PREFIXES, f"unknown alias {alias} in {mod}")
                continue
            target = aliases[alias]
            bindings.add((mod, alias, target))
            if target not in parsed:
                require(target in sources, f"missing signed import: {target}")
                parsed[target] = blocks(sources[target])
            target_owner = owner(parsed[target], target_symbol)
            uses.add((mod, symbol, spelling, target, target_symbol, target_owner))
    require(bindings == expected_imports, "meaning import binding mismatch")
    require(uses == expected_uses, "meaning qualified target/use mismatch")
    for _, _, _, target, _, owning_name in uses:
        require((target, owning_name) in def_pins, f"unbound target declaration: {target}:{owning_name}")

PACKAGE_ROOT = "verification/wall-grazing-162"
PACKAGE = "PACKAGE.sha256"
MODEL_PINS = "evidence/MODEL-SOURCES.sha256"
MEMBER_TABLE = "laws/FROZEN-MEMBERS.tsv"
LOCK_PINS = "laws/LOCKS.sha256"
SPEC = "laws/SPEC.md"
FORMAT = "WG-project-semantic-lock-v1"
SHA256 = re.compile(r"[0-9a-f]{64}")
PIN_ROW = re.compile(r"([0-9a-f]{64})  ([A-Za-z0-9_./-]+)")
COUNT = {"W500": (48, 207), "W600": (28, 124)}


def lock_name(case):
    return f"WG-{case}.lock.tsv"


def case_files(case):
    return (
        f"evidence/{case}.source.sha256",
        f"evidence/{case}.physical-imports.tsv",
        f"laws/{lock_name(case)}",
        f"evidence/WG-{case}.root-type.bend.txt",
    )


METADATA = {"README.md", SPEC, MODEL_PINS, MEMBER_TABLE, LOCK_PINS, "evidence/RECEIPTS.md"}
METADATA.update(name for case in COUNT for name in case_files(case))


def ascii_lines(data, label):
    require(data.endswith(b"\n") and b"\r" not in data, f"{label}: expected ASCII/LF")
    rows = data[:-1].decode("ascii").split("\n")
    require(all(row and all(c == "\t" or " " <= c <= "~" for c in row) for row in rows),
            f"{label}: blank line or invalid character")
    return rows


def pins(data, label):
    out = {}
    for row in ascii_lines(data, label):
        match = PIN_ROW.fullmatch(row)
        require(match is not None, f"{label}: invalid pin row")
        seal, name = match.groups()
        require(name not in out, f"{label}: duplicate path {name}")
        out[name] = seal
    return out


def model_path(path):
    require(MODEL.fullmatch(path) is not None, f"invalid model path: {path}")
    return path


def repository_model_path(path):
    prefix = PACKAGE_ROOT + "/"
    require(path.startswith(prefix), f"unexpected package prefix: {path}")
    return model_path(path.removeprefix(prefix))


def is_symbol(name):
    return re.fullmatch(IDENT, name) is not None


def is_hash(seal):
    return SHA256.fullmatch(seal) is not None


def lock_inputs(raw, case, entry, spec):
    """Parse the candidate rows. An internally consistent table is not approval."""
    rows = [row.split("\t") for row in ascii_lines(raw, f"{case} lock inputs")]
    module, name = entry
    require(rows[:3] == [
        ["format", FORMAT], ["id", f"WG-{case}"],
        ["readable-spec", PACKAGE_ROOT + "/" + SPEC, digest(spec)],
    ], f"{case}: wrong format, ID or readable specification pin")
    require(len(rows) > 3 and len(rows[3]) == 4
            and rows[3][:3] == ["root-type", PACKAGE_ROOT + "/" + module, name]
            and is_hash(rows[3][3]), f"{case}: wrong literal root row")
    root = (module, name, rows[3][3])
    definitions, bindings, uses = {}, {}, {}
    for row in rows[4:]:
        if row[0] == "def" and len(row) == 4:
            _, path, symbol, seal = row
            key = (repository_model_path(path), symbol)
            require(is_symbol(symbol) and is_hash(seal) and key not in definitions,
                    f"{case}: invalid or duplicate definition row")
            definitions[key] = seal
        elif row[0] == "import" and len(row) == 4:
            _, path, alias, target = row
            key = (repository_model_path(path), alias)
            require(is_symbol(alias) and key not in bindings,
                    f"{case}: invalid or duplicate meaning import row")
            bindings[key] = repository_model_path(target)
        elif row[0] == "use" and len(row) == 7:
            _, path, declaration, spelling, target, target_symbol, owner_name = row
            key = (repository_model_path(path), declaration, spelling)
            require(is_symbol(declaration) and is_symbol(owner_name)
                    and re.fullmatch(rf"{IDENT}\.{IDENT}", spelling)
                    and spelling.split(".")[1] == target_symbol and key not in uses,
                    f"{case}: invalid or duplicate qualified-use row")
            uses[key] = (repository_model_path(target), target_symbol, owner_name)
        else:
            raise GateError(f"{case}: malformed meaning row: {row[0]}")
    return (root, definitions,
            {(*key, target) for key, target in bindings.items()},
            {(*key, *value) for key, value in uses.items()})


def graph_rows(raw, case):
    rows = ascii_lines(raw, f"{case} physical imports")
    require(rows[0] == "module\talias\ttarget", f"{case}: wrong physical import heading")
    edges = {}
    for row in rows[1:]:
        fields = row.split("\t")
        require(len(fields) == 3, f"{case}: malformed physical import row")
        source, alias, target = fields
        key = (model_path("model/" + source), alias)
        require(key not in edges and ((alias == "-" and target == "Base")
                                     or (is_symbol(alias) and target != "Base")),
                f"{case}: invalid or duplicate physical import")
        edges[key] = "Base" if target == "Base" else model_path("model/" + target)
    return {(*key, target) for key, target in edges.items()}


def verify(expected_package_pin):
    require(is_hash(expected_package_pin), "expected the lowercase PACKAGE.sha256 digest from Verify")
    repo = Path(__file__).resolve().parents[1]
    verification = repo / "verification"
    package = repo / PACKAGE_ROOT
    for path in (verification, package):
        require(S_ISDIR(path.lstat().st_mode), f"{path.name}: expected a regular directory")

    index = package / PACKAGE
    require(S_ISREG(index.lstat().st_mode), "expected a regular PACKAGE.sha256 file")
    with index.open("rb") as source:
        raw = source.read(MAX_BYTES + 1)
    require(len(raw) <= MAX_BYTES and digest(raw) == expected_package_pin,
            "PACKAGE.sha256: wrong bytes")
    expected = pins(raw, PACKAGE)
    model = {name: seal for name, seal in expected.items() if MODEL.fullmatch(name)}
    require(len(model) == 67 and expected.keys() == METADATA | model.keys(),
            "PACKAGE.sha256: unexpected or missing package members")
    # No manifest other than the externally pinned one is interpreted before
    # all local bytes and the exact complete inventory have been authenticated.
    data = pinned_files(package, {**expected, PACKAGE: expected_package_pin})
    lock_pins = pins(data[LOCK_PINS], LOCK_PINS)
    require(lock_pins.keys() == {lock_name(case) for case in COUNT},
            f"{LOCK_PINS}: unexpected or missing lock names relative to laws/")
    for name, seal in lock_pins.items():
        require(digest(data[f"laws/{name}"]) == seal, f"{LOCK_PINS}: wrong lock pin for {name}")
    sources = {name: data[name] for name in model}
    require(pins(data[MODEL_PINS], MODEL_PINS) == model, "full model inventory differs from package")

    reached = {}
    for entry, case in FROZEN_ROOTS.items():
        source_table, graph_table, lock_table, header_file = case_files(case)
        entry_module, name = entry
        members, edges = physical_closure(sources, entry_module)
        require((len(members), len(edges)) == COUNT[case], f"{case}: wrong per-entry scope size")
        entry_pins = pins(data[source_table], source_table)
        require(entry_pins == {path: model[path] for path in members},
                f"{case}: per-entry source inventory differs")
        require(graph_rows(data[graph_table], case) == edges, f"{case}: physical import graph differs")
        reached[case] = members
        root, definitions, bindings, uses = lock_inputs(data[lock_table], case, entry, data[SPEC])
        require(all(mod in members for mod, _ in definitions), f"{case}: meaning member outside entry")
        meaning(sources, root, definitions, bindings, uses, data[MEMBER_TABLE])
        _, block = blocks(sources[entry_module])[name]
        require(root_type(block, name) == data[header_file], f"{case}: detached root header differs")
    require(reached["W500"] | reached["W600"] == sources.keys()
            and len(reached["W500"] & reached["W600"]) == 9,
            "incorrect union or shared sources")
    print("Wall grazing #162: 67 pinned sources, two exact entry graphs and two meaning inputs; no proof replay.")


if __name__ == "__main__":
    try:
        require(len(sys.argv) == 2, "supply only the PACKAGE.sha256 digest from Verify")
        verify(sys.argv[1])
    except (OSError, ValueError) as error:
        raise SystemExit(f"FAIL: wall grazing #162: {error}") from None
