"""Walks through random objects that link to each other, on Typhon and on CPython.

    python3 tests/fuzz/fuzz_links.py <programs> [first seed] [--build]

The loops change the links while they follow them, and often hold the only reference to the current
object. So these programs find memory that is freed too early, and attributes that are `None` again
after a test. A debug build of Typhon overwrites freed memory, which makes such mistakes visible.
"""

import collections
import os
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TYPHON = os.environ.get("TYPHON", os.path.join(ROOT, "target/debug/typhon"))
START = '''class Node:
    def __init__(self, n: int, a: "Node | None" = None, b: "Node | None" = None) -> None:
        self.n = n
        self.a = a
        self.b = b


class Leaf(Node):
    pass


class Tired(Exception):
    pass


clock = [0]


def tick() -> int:
    clock[0] += 1
    if clock[0] > 300:
        raise Tired()
    return clock[0]


def risky() -> None:
    if tick() % 2 == 0:
        raise ValueError("no")


def maybe(n: int) -> Node | None:
    return None if n % 3 == 0 else Node(n, Node(n + 1))


def size(node: Node | None, deep: int = 4) -> int:
    if node is None or deep == 0:
        return 0
    return node.n + size(node.a, deep - 1) + size(node.b, deep - 1)


xs: list[Node] = []
keep = Node(1, Node(2, Node(3), Leaf(4)))
'''


class Writer:
    def __init__(self, seed: int) -> None:
        self.r = random.Random(seed)
        self.lines: list[str] = []
        self.functions: list[tuple[str, bool]] = []

    def new(self, names: list[str], deep: int = 0) -> str:
        """A new object without other references, with links to others."""
        links = [
            self.new(names, deep + 1)
            if deep < 2 and self.r.random() < 0.5 else self.r.choice([*names, "None"])
            for _ in "ab"
        ]
        return f"{self.r.choice(['Node', 'Node', 'Leaf'])}({self.r.randrange(99)}, {', '.join(links)})"

    def link(self, name: str) -> str:
        return f"{name}.{self.r.choice('ab')}"

    def test(self, name: str, other: str) -> str:
        tests = [
            f"{name} is not None", f"{name} is not None and {other} is not None", f"{name}", f"isinstance({name}, Leaf)"
        ]
        return self.r.choice([*tests, f"{name} is not None and {self.link(name)} is not None", f"{name} is None"])

    def body(self, indent: int, names: list[str], sure: set[str], in_loop: bool) -> None:
        """Lines that use the names in `sure` without a test. The compiler can still refuse that."""
        r, space, start = self.r, "    " * indent, len(self.lines)
        for _ in range(r.randint(1, 4)):
            name, other = r.choice(names), r.choice(names)
            known = r.choice(sorted(sure)) if sure and r.random() < 0.97 else name
            kind = r.random()
            if kind < 0.3:
                value = r.choice([other, "None", self.new(names), "maybe(tick())", self.link(known), self.link(known)])
                if self.functions and r.random() < 0.3:
                    function, is_sure = r.choice(self.functions)
                    value = f"{function}({known if is_sure else other}, {self.new(names)})"
                self.lines.append(f"{space}{name} = {value}")
                sure = sure | {name} if value[:4] in ("Node", "Leaf") or value in sure else sure - {name}
            elif kind < 0.45 and sure:
                self.lines.append(f"{space}{self.link(known)} = {r.choice([other, 'None', self.new(names)])}")
            elif kind < 0.58 and sure:
                self.lines.append(space + r.choice([f"print({known}.n)", f"{known}.n += 1", f"xs.append({known})"]))
            elif kind < 0.64:
                self.lines.append(
                    space + r.choice(["xs.clear()", "keep.a = None", f"keep.b = {name}", f"print(size({name}))"])
                )
            elif kind < 0.78 and indent < 4:
                test = self.test(name, other)
                self.lines.append(f"{space}if {test}:")
                self.body(indent + 1, names, sure - {name} if "is None" in test else sure | {name}, in_loop)
                sure = set() if r.random() < 0.9 else sure
            elif kind < 0.92 and indent < 4:
                self.lines += [f"{space}while {name} is not None:", f"{space}    tick()"]
                self.body(indent + 1, names, {name}, True)
                self.lines += [f"{space}    if {name} is not None:", f"{space}        {name} = {self.link(name)}"]
                sure = set()
            elif kind < 0.95 and indent < 4:
                self.lines.append(f"{space}try:")
                self.body(indent + 1, names, sure, in_loop)
                self.lines += [f"{space}    risky()", f"{space}except ValueError:"]
                self.body(indent + 1, names, set(), in_loop)
                sure = set()
            elif in_loop:
                self.lines.append(f"{space}if {name} is None:\n{space}    {r.choice(['break', 'continue'])}")
                sure = sure | {name}
        if len(self.lines) == start:
            self.lines.append(f"{space}pass")

    def search(self, name: str) -> None:
        """A typical search. Its first object can be one that only this call refers to."""
        r = self.r
        self.lines += [
            f"def {name}(first: Node, other: Node | None) -> Node:", "    p = first", f"    k = p.{r.choice('ab')}"
        ]
        self.lines += ["    while k is not None:", "        tick()"]
        for _ in range(r.randint(1, 3)):
            changes = [
                "p = k",
                "p = k",
                "k.n += 1",
                "first = k",
                "p.a = None",
                "keep.b = p",
                "xs.append(k)",
                "other = p",
                "print(k.n)",
            ]
            self.lines.append(f"        {r.choice(changes)}")
        self.lines += [
            f"        k = {r.choice('kkkp')}.{r.choice('ab')}", f"    return {r.choice(['p', 'p', 'first'])}", "", ""
        ]
        self.functions.append((name, True))

    def program(self) -> str:
        r = self.r
        self.lines = [START, ""]
        for number in range(r.randint(2, 5)):
            if r.random() < 0.5:
                self.search(f"f{number}")
                continue
            self.lines += [f"def f{number}(p: Node | None, q: Node | None) -> Node | None:", "    s: Node | None = p"]
            self.body(1, ["p", "q", "s"], set(), False)
            self.lines += [f"    return {r.choice('pqs')}", "", ""]
            self.functions.append((f"f{number}", False))
        for number in range(r.randint(2, 6)):
            function, is_sure = r.choice(self.functions)
            first = self.new(["keep"]) if is_sure or r.random() < 0.7 else r.choice(["keep", "None"])
            self.lines += [
                "try:",
                "    clock[0] = 0",
                f"    r{number} = {function}({first}, {r.choice(['keep.a', 'None', self.new(['keep'])])})",
            ]
            self.lines += [f"    print(size(r{number}), size(keep), len(xs))", "except Tired:", "    print('tired')"]
        return "\n".join(self.lines) + "\n"


def run(*command: str) -> tuple[str, int, str]:
    result = subprocess.run(command, capture_output=True, text=True, timeout=120)
    return result.stdout, result.returncode, result.stderr


def compare(seed: int) -> tuple[str, str]:
    with tempfile.TemporaryDirectory() as folder:
        path, program = os.path.join(folder, "program.py"), os.path.join(folder, "program")
        with open(path, "w") as file:
            file.write(Writer(seed).program())
        out, code, err = run(TYPHON, "run", path)
        if code == 2:
            return "rejected", ""
        theirs = run(sys.executable, path)
        if (out, code) != theirs[:2]:
            return "different", f"seed {seed}\n{err[-500:]}{theirs[2][-500:]}"
        if "--build" in sys.argv:
            run(TYPHON, "build", path, "-o", program)
            out, code, err = run(program)
            if (out, code) != theirs[:2]:
                return "different", f"seed {seed}, built\n{err[-500:]}"
        return "same", ""


def main() -> None:
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    if args[1:] == ["show"]:
        print(Writer(int(args[0])).program())
        return
    first = int(args[1]) if len(args) > 1 else 0
    counts: collections.Counter[str] = collections.Counter()
    with ThreadPoolExecutor(8) as pool:
        for result, details in pool.map(compare, range(first, first + int(args[0]))):
            counts[result] += 1
            if details:
                print(details)
    print(", ".join(f"{count} {result}" for result, count in counts.most_common()))
    sys.exit(counts["different"] > 0)


if __name__ == "__main__":
    main()
