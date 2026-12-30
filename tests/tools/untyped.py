"""Removes the types from programs, lets `typhon check --fix` find them again, and compares.

    python3 tests/tools/untyped.py [file.py ...] [--show]

The program without types and the repaired one have to do the same in Python. If nothing is left to
fix, the repaired one also has to do it on Typhon.

A type that is only written differently counts as the same, see `plain`. One that is different, but
right for every use of the program, is counted separately, see `as_good`.
"""

import ast
import copy
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from collections.abc import Iterator
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TYPHON = os.environ.get("TYPHON", str(ROOT / "target" / "release" / "typhon"))


def parameters(function: ast.FunctionDef) -> list[ast.arg]:
    args = function.args
    return args.posonlyargs + args.args + args.kwonlyargs + [arg for arg in (args.vararg, args.kwarg) if arg]


def needs_types(node: ast.ClassDef) -> bool:
    """Whether the attributes of a class only exist because of their types."""
    if "dataclass" in " ".join(map(ast.unparse, node.decorator_list)):
        return True
    bases = " ".join(map(ast.unparse, node.bases))
    return "NamedTuple" in bases or "Protocol" in bases and any(isinstance(line, ast.AnnAssign) for line in node.body)


def without_types(text: str) -> str:
    """The program without types, except for attributes that only exist because of them."""
    data, tree = text.encode(), ast.parse(text)
    starts = [0]
    for line in data.split(b"\n"):
        starts.append(starts[-1] + len(line) + 1)

    def end(node: ast.expr | ast.arg) -> int:
        return starts[node.end_lineno - 1] + node.end_col_offset

    def brackets(first: int, last: int) -> tuple[int, int, bytes]:
        """The cut for the brackets around these places."""
        return data.rindex(b"[", 0, first), data.index(b"]", last) + 1, b""

    def without(node: ast.expr) -> tuple[int, int, bytes]:
        """The cut that turns `Stack[int]` into `Stack`."""
        assert isinstance(node, ast.Subscript)
        return end(node.value), end(node), b""

    cuts, kept = [], set()
    classes = [node for node in ast.walk(tree) if isinstance(node, ast.ClassDef)]
    is_data = {node.name: needs_types(node) for node in classes}
    # The attributes of such a class still use its type parameters.
    data_classes = {name for name, is_there in is_data.items() if is_there}
    for node in ast.walk(tree):
        match node:
            case ast.ClassDef(name=name) if name in data_classes:
                kept.update(map(id, node.body))
            case ast.ClassDef():
                for base in node.bases:
                    if isinstance(base, ast.Subscript) and ast.unparse(base.value) not in data_classes:
                        is_generic = ast.unparse(base.value) == "Generic"
                        start = starts[base.lineno - 1] + base.col_offset
                        cuts.append((start, end(base), b"object") if is_generic else without(base))
            case ast.Call(func=ast.Subscript(value=ast.Name(id=name))) if name in is_data and name not in data_classes:
                cuts.append(without(node.func))
        match node:
            case ast.FunctionDef(type_params=[first, *_]) | ast.ClassDef(type_params=[first, *_]):
                if node.name not in data_classes:
                    place = starts[first.lineno - 1] + first.col_offset
                    last = node.type_params[-1]
                    cuts.append(brackets(place, starts[last.end_lineno - 1] + last.end_col_offset))
        match node:
            case ast.FunctionDef():
                for arg in parameters(node):
                    if arg.annotation:
                        name = starts[arg.lineno - 1] + arg.col_offset + len(arg.arg.encode())
                        cuts.append((name, end(arg.annotation), b""))
                if node.returns:
                    arrow = data.rindex(b"->", 0, starts[node.returns.lineno - 1] + node.returns.col_offset)
                    # The type can be in parentheses.
                    colon = data.index(b":", end(node.returns))
                    cuts.append((len(data[:arrow].rstrip(b" ")), colon, b""))
            case ast.AnnAssign() if id(node) not in kept:
                if node.value:
                    cuts.append((end(node.target), end(node.annotation), b""))
                else:
                    cuts.append((starts[node.lineno - 1] + node.col_offset, end(node.annotation), b"pass"))
    for low, high, new in sorted(cuts, reverse=True):
        data = data[:low] + new + data[high:]
    return data.decode()


def type_parameters(tree: ast.AST) -> set[str]:
    """The names of all type parameters in the program."""
    found = {param.name for node in ast.walk(tree) for param in getattr(node, "type_params", ())}
    for node in ast.walk(tree):
        if isinstance(node, ast.Assign) and ast.unparse(node.value).startswith("TypeVar("):
            found.update(map(ast.unparse, node.targets))
    return found


def types(text: str) -> dict[str, str]:
    found: dict[str, str] = {}
    tree = ast.parse(text)
    names = type_parameters(tree)
    imports = [alias for node in ast.walk(tree) if isinstance(node, ast.ImportFrom) for alias in node.names]
    others = {alias.asname: alias.name for alias in imports if alias.asname}

    def look(node: ast.AST, path: str) -> None:
        for child in ast.iter_child_nodes(node):
            if isinstance(child, ast.FunctionDef):
                own = {f"{child.name}({arg.arg})": arg.annotation for arg in parameters(child)}
                own[f"{child.name}()"] = child.returns
                numbers: dict[str, str] = {}
                for name, ty in own.items():
                    if ty:
                        # The first type parameter of a function becomes `T1`, whatever its name is.
                        words = re.split(r"\b", plain(ty))
                        for word in words:
                            if word in names:
                                numbers.setdefault(word, f"T{len(numbers) + 1}")
                        found[path + name] = "".join(numbers.get(word, word) for word in words)
            look(child, f"{path}{child.name}." if isinstance(child, (ast.FunctionDef, ast.ClassDef)) else path)

    for node in ast.walk(tree):
        # This undoes `from collections.abc import Callable as C`.
        if isinstance(node, ast.Name):
            node.id = others.get(node.id, node.id)
    look(tree, "")
    return found


def parts(node: ast.expr) -> list[ast.expr]:
    return node.elts if isinstance(node, ast.Tuple) else [node]


def types_in(union):
    """The types of a union. Those inside of brackets aren't split."""
    all, depth = [""], 0
    for word in re.split(r"( \| |[\[\]])", union):
        depth += (word == "[") - (word == "]")
        if word == " | " and depth == 0:
            all.append("")
        else:
            all[-1] += word
    return all


def plain(node: ast.expr) -> str:
    """A type in a single form, however it is written."""
    match node:
        case ast.Constant(value=str(text)):
            return plain(ast.parse(text, mode="eval").body)
        case ast.Attribute(value=ast.Name(id="typing" | "abc" | "collections"), attr=name):
            return plain(ast.Name(name))
        case ast.Name(id="List" | "Dict" | "Set" | "Tuple" | "Type"):
            return node.id.lower()
        case ast.BinOp(op=ast.BitOr()):
            return " | ".join(sorted({*types_in(plain(node.left)), *types_in(plain(node.right))}))
        case ast.Subscript(value=value, slice=inside):
            whole, inner = plain(value), [plain(part) for part in parts(inside)]
            if whole == "Optional":
                inner.append("None")
            if whole in ("Optional", "Union"):
                return " | ".join(sorted({one for part in inner for one in types_in(part)}))
            if whole == "Generator" and inner[1:] == ["None", "None"]:
                return f"Iterator[{inner[0]}]"
            return f"{whole}[{', '.join(inner)}]"
        case ast.List(elts=items):
            return f"[{', '.join(map(plain, items))}]"
        case _:
            return ast.unparse(node)


class WrittenOut(ast.NodeTransformer):
    """Replaces the names that a program has for types with these types."""

    def __init__(self, program: str) -> None:
        self.names: dict[str, tuple[list[str], ast.expr]] = {}
        # The names that are being replaced. A type that contains itself keeps its name there.
        self.around: list[str] = []
        for node in ast.parse(program).body:
            match node:
                case ast.TypeAlias(name=ast.Name(id=name), type_params=params, value=value):
                    self.names[name] = [param.name for param in params], value
                case ast.Assign(
                    targets=[ast.Name(id=name)], value=ast.Call(func=ast.Name(id="NewType"), args=[_, value])
                ):
                    self.names[name] = [], value
                case (
                    ast.Assign(targets=[ast.Name(id=name)], value=ast.Name() | ast.Subscript() | ast.BinOp() as value)
                    | ast.AnnAssign(
                        target=ast.Name(id=name), annotation=ast.Name(id="TypeAlias"), value=ast.expr() as value
                    )
                ):
                    self.names[name] = [], value

    def visit_Name(self, node: ast.Name) -> ast.expr:
        params, value = self.names.get(node.id, ([], None))
        if not value or params or node.id in self.around:
            return node
        # The type can contain such names too.
        self.around.append(node.id)
        written_out = self.visit(copy.deepcopy(value))
        self.around.pop()
        return written_out

    def visit_Subscript(self, node: ast.Subscript) -> ast.expr:
        params, value = self.names.get(ast.unparse(node.value), ([], None))
        if not params:
            return self.generic_visit(node)
        given = WrittenOut("")
        given.names = {name: ([], self.visit(part)) for name, part in zip(params, parts(node.slice))}
        return given.visit(self.visit(copy.deepcopy(value)))

    def of(self, text: str) -> str:
        return plain(self.visit(ast.parse(text, mode="eval").body))


READS = ("Sequence", "Collection", "Iterable")


def bases(text: str) -> dict[str, set[str]]:
    """All classes that each class is based on, directly or not."""
    found: dict[str, set[str]] = {}
    for node in ast.walk(ast.parse(text)):
        if isinstance(node, ast.ClassDef):
            direct = [ast.unparse(base) for base in node.bases]
            found[node.name] = {*direct, *(one for base in direct for one in found.get(base, ()))}
    return found


def only_one(old: str, new: str) -> bool:
    """Whether `new` is `old` with some type in the place of each type parameter."""
    pattern, seen = "", set[str]()
    for word in re.split(r"\b", old):
        if re.fullmatch(r"T\d", word):
            pattern += f"(?P={word})" if word in seen else f"(?P<{word}>.+)"
            seen.add(word)
        else:
            pattern += re.escape(word)
    return bool(seen) and re.fullmatch(pattern, new) is not None


def as_good(name: str, old: str, new: str, above: dict[str, set[str]], written_out: WrittenOut) -> str | None:
    """Why a type is as good as another one for every use of the function, if it is."""
    if written_out.of(old) == written_out.of(new):
        return "the same type, with or without the name that the program has for it"
    if only_one(old, new):
        return "the only type that the program uses instead of a type parameter"
    if only_one(new, old):
        return "a type parameter that can stand for the type before"
    old_all, new_all = set(types_in(old)), set(types_in(new))
    (old_whole, _, old_inner), (new_whole, _, new_inner) = old.partition("["), new.partition("[")
    if name.endswith("()"):
        # Code that can handle the old type can also handle a part of it.
        if new_all < old_all:
            return "a result that is one of the types before"
        if old in above.get(new, ()):
            return "a result that says which of the classes it is"
        if old_inner == new_inner and (old_whole, new_whole) == ("Iterable", "Iterator"):
            return "an iterator for `Iterable`"
        return None
    # Every argument that fits the old type also fits the new one.
    if new == "object":
        return "a parameter that takes anything"
    if old_all < new_all:
        return "a parameter that takes the type before, and `None` too"
    if old_inner == new_inner and new_whole in READS:
        before = {"list": READS, "tuple": READS, "set": READS[1:], "Sequence": READS[1:], "Collection": READS[2:]}
        if new_whole in before.get(old_whole, ()):
            return "a parameter that is only read, so more fits"
    return None


def run(*command: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, capture_output=True, text=True, timeout=120, stdin=subprocess.DEVNULL)


def compare(path: str) -> tuple[str, str, int, int, Counter[str], list[str]]:
    with open(path) as file:
        text = file.read()
    with tempfile.TemporaryDirectory() as folder:
        program = os.path.join(folder, "program.py")
        with open(program, "w") as file:
            file.write(without_types(text))
        before = run(sys.executable, program)
        typed = run(TYPHON, "check", "--fix", program)
        after = run(sys.executable, program)
        with open(program) as file:
            new = types(file.read())
        old = types(text)
        good, others, above, written_out = Counter[str](), [], bases(text), WrittenOut(text)
        for name, ty in old.items():
            now = new.get(name)
            if now is not None and now != ty and (reason := as_good(name, ty, now, above, written_out)):
                good[reason] += 1
            elif now != ty:
                others.append(f"{name}: {ty}, and now {now}")
        result = "same" if typed.returncode == 0 else "left"
        if typed.returncode not in (0, 2):
            result = "CRASH"
        elif (before.stdout, before.returncode) != (after.stdout, after.returncode):
            result = "DIFFERENT IN PYTHON"
        elif typed.returncode == 0:
            ours = run(TYPHON, "run", program)
            if (ours.stdout, ours.returncode) != (after.stdout, after.returncode):
                result = "DIFFERENT"
        return result, typed.stderr, len(old) - len(others) - good.total(), len(old), good, others


def programs() -> Iterator[Path]:
    """All test programs with a single file. A folder with a `main.py` is one larger program."""
    for path in (ROOT / "tests" / "programs").rglob("*.py"):
        if not any((folder / "main.py").exists() for folder in path.parents):
            yield path


def main() -> None:
    show = "--show" in sys.argv
    files = [arg for arg in sys.argv[1:] if arg != "--show"]
    files = files or sorted(map(str, programs()))
    wrong = found = total = 0
    reasons = Counter[str]()
    with ThreadPoolExecutor(2) as pool:
        for path, (result, problems, same, count, good, others) in zip(files, pool.map(compare, files)):
            wrong, found, total = wrong + result.isupper(), found + same, total + count
            reasons += good
            print(f"{result:5} {same:4} of {count:4} {os.path.relpath(path, ROOT)}")
            if show or result.isupper():
                print(problems, *others, sep="\n    ")
    print(f"{found} of {total} types as before, {reasons.total()} as good, {wrong} programs wrong")
    for reason, count in reasons.most_common():
        print(f"{count:5} {reason}")
    sys.exit(wrong > 0)


main()
