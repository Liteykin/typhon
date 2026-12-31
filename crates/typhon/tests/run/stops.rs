//! Typhon stops where Python would go on with a value that the types don't allow.

use super::*;

/// The test in `f` doesn't hold any more after `forget`, which only the running program can notice.
const AGAIN: &str = "
class Node:
    def __init__(self, next: Node | None) -> None:
        self.next = next

    def forget(self) -> None:
        self.next = None

def is_last(node: Node) -> bool:
    return node is None or node.next is None

def f(node: Node) -> None:
    if node.next is not None:
        print(1)
        node.forget()
        print(is_last(node.next))

f(Node(Node(None)))
";

const AGAIN_OUTSIDE: &str = "
count: int | None = 3

def clear() -> None:
    global count
    count = None

def add() -> None:
    global count
    if count is not None:
        print(1)
        clear()
        count += 2

add()
";

/// The source has no types, so nothing in it says that `twice` never gets `None`.
const NOTHING_TWICE: &str = "
import sys

class Box:
    def __init__(self):
        self.count = None

    def put(self, count):
        self.count = count

def twice(count):
    return count * 2

box = Box()
box.put(3)
print(1)
box.count = None if len(sys.argv) < 9 else 4
twice(box.count)
";

#[test]
fn stops_where_python_would_go_further() {
    let cases = [
        (NOTHING_TWICE, "has found for this program"),
        ("data = bytearray(b\"ab\")\nview = memoryview(data)\nprint(view[0])\ndata.append(1)\n", "`memoryview` of it"),
        (
            "def grow(data: bytearray) -> int:\n    data.append(1)\n    return 1\n\ndata = bytearray(b\"ab\")\nprint(1)\n\
             memoryview(data)[0] += grow(data)\n",
            "`memoryview` of it",
        ),
        (
            "import io\ndata = io.BytesIO(b\"ab\")\nview = data.getbuffer()\nprint(view[0])\ndata.write(b\"c\")\n",
            "`getbuffer()` can",
        ),
        ("print(1)\nprint(memoryview(bytes(8)).cast(\"dfP\"[:1])[0])\n", "anything but whole numbers"),
        ("for x in [-8.0]:\n    print(1)\n    print(x**0.5)\n", "complex"),
        ("import sys\n\nn = -len(sys.argv)\nprint(1)\nprint(2**n)\n", "negative power"),
        ("from math import inf\nxs = [1.0]\nprint(1)\nxs.append(inf - inf)\nprint(xs == xs.copy())\n", "NaN"),
        ("from math import inf\nxs = [inf - inf, 1.0]\nprint(1)\nxs.sort()\n", "order of a list with NaN"),
        ("from math import inf\nxs = (inf - inf, 1.0)\nprint(1)\nprint(inf - inf in xs)\n", "NaN"),
        ("xs = [1.0][1:]\nprint(1)\nprint(sum(xs))\n", "the int 0"),
        (
            "class Key:\n    pass\n\nages: dict[Key, int] = {}\nprint(1)\ntry:\n    print(ages[Key()])\n\
             except KeyError as error:\n    print(error.args)\n",
            "an exception that Python raised with this value",
        ),
        ("import math\nxs = [1.0][1:]\nprint(1)\nprint(math.prod(xs))\n", "is an int here"),
        (
            "from typing import Any\n\ndef f(a: Any, b: Any) -> bool:\n    return type(a) is type(b)\n\nkind: Any = int\n\
             print(f(1, 2))\nprint(f(f, f))\n",
            "keeping the type of a function",
        ),
        ("counts = {\"a\": 1}\nprint(1)\nprint(max([\"a\", \"b\"], key=counts.get))\n", "a `get` that finds nothing"),
        (
            "from typing import Literal\n\ndef f(x: Literal[\"a\", \"b\"]) -> int:\n    match x:\n        \
             case \"a\":\n            return 1\n        case \"b\":\n            return 2\n\n\
             name = \"abc\"[2:]\nprint(1)\nprint(f(name))\n",
            "its `Literal` type names",
        ),
        (
            "from typing import cast\n\ndef f(x: int | str) -> int:\n    return cast(int, x)\n\nprint(f(1))\nf(\"a\")\n",
            "a `cast` names a type",
        ),
        (
            "from typing import cast\n\ndef f(x: str | None) -> str:\n    return cast(str, x)\n\nwords = [\"a\", None][1:]\nprint(len(f(\"a\")))\nf(words[0])\n",
            "a `cast` names a type",
        ),
        (
            "from typing import Any, TypedDict\n\nclass A(TypedDict):\n    x: int\n\ndef f(x: Any) -> None:\n    \
             x.clear()\n\na: A = {\"x\": 1}\nprint(a[\"x\"])\nf(a)\n",
            "changing a `TypedDict` that is an `Any`",
        ),
        (
            "import json\nfrom typing import TypedDict\n\nclass A(TypedDict):\n    x: int\n    y: str\n\nprint(1)\n\
             a: A = json.loads('{\"x\": 1}')\n",
            "has no `y` at line 1 column 8, and every `A` needs that",
        ),
        (
            "import json\nfrom typing import TypedDict\n\nclass A(TypedDict):\n    x: int\n\nprint(1)\n\
             a: A = json.loads('{\"x\": \"1\"}')\n",
            "has a string at line 1 column 7, where its type has `int`",
        ),
        (
            "import json\nfrom typing import TypedDict\n\nclass A(TypedDict):\n    x: int\n\nprint(1)\n\
             a: A = json.loads('{\"x\": 1, \"more\": [1]}')\n",
            "has an array at line 1 column 18 for `more`, a key that `A` doesn't have",
        ),
        (
            "import sys\nfrom typing import TypeGuard\n\ndef is_text(x: int | str) -> TypeGuard[str]:\n    \
             return bool(sys.argv)\n\nfor x in [\"a\", 3]:\n    if is_text(x):\n        print(x.upper())\n",
            "this has another type",
        ),
        (AGAIN, "`None` again"),
        (AGAIN_OUTSIDE, "`None` again"),
        (
            "f = open(\"{folder}/stop.txt\", \"w+\")\nf.write(\"one\\ntwo\\n\")\nf.seek(0)\nprint(f.read(3))\nf.write(\"!\")\n",
            "needs a `seek` first",
        ),
        ("print(1)\nfor mode in [\"rb\"]:\n    f = open(\"{folder}/stop.txt\", mode)\n", "has to be written out"),
        ("import sys\nprint(\"a\" * 9000)\nsys.stdout.buffer.write(b\"b\")\n", "without `sys.stdout.flush()`"),
        (
            "name = \"latin\" + \"-1\"\nprint(1)\nf = open(\"{folder}/stop.txt\", \"w\", encoding=name)\n",
            "only reads and writes UTF-8",
        ),
        (
            "import json\nprint(1)\nxs: list[int] = json.loads('[1, \"a\"]')\n",
            "the JSON has a string at line 1 column 5, where its type has `int`",
        ),
        ("import re\nprint(1)\nfor text in ['(a)(b)']:\n    print(re.findall(text, 'ab'))\n", "other groups than"),
        (
            "from typing import Any\nprint(1)\nthing: list[Any] = [\"a\"]\nnumber: int = thing[0]\n",
            "an `Any` is used as something that it isn't",
        ),
        (
            "from typing import Any\n\nclass A: ...\n\ndef f(x: int) -> None: ...\n\n\
             def show(kind: Any) -> None:\n    try:\n        print(kind.__name__)\n    \
             except AttributeError as error:\n        print(error)\n\nshow(A)\nshow(f)\n",
            "this attribute of a value that is an `Any`",
        ),
        (
            "from typing import Any\n\nclass A:\n    def __init__(self) -> None:\n        self.__doc__ = \"help\"\n\n\
             def show(value: Any) -> None:\n    try:\n        print(value.__doc__)\n    \
             except AttributeError as error:\n        print(error)\n\nshow(A())\nshow(\"text\")\n",
            "this attribute of a value that is an `Any`",
        ),
        (
            "from collections.abc import Callable\nfrom functools import wraps\nfrom typing import Any\n\n\
             class A:\n    def __init__(self) -> None:\n        self.__wrapped__ = 1\n\n\
             def twice(f: Callable[[], int]) -> Callable[[], int]:\n    @wraps(f)\n    def inner() -> int:\n        \
             return 2 * f()\n    return inner\n\n@twice\ndef one() -> int:\n    return 1\n\n\
             def show(value: Any) -> None:\n    try:\n        print(value.__wrapped__)\n    \
             except AttributeError as error:\n        print(error)\n\nshow(A())\nshow(one)\n",
            "`__wrapped__` of a function",
        ),
        (
            "from decimal import Decimal\nfrom typing import Any\n\ndef show(value: Any) -> None:\n    try:\n        \
             print(f\"{value:.2f}\")\n    except TypeError as error:\n        print(error)\n\nshow(2.5)\nshow(Decimal(\"1.5\"))\n",
            "a format for an object in an `Any`",
        ),
        (
            "from fractions import Fraction\nfrom typing import Any\n\ndef show(value: Any) -> None:\n    try:\n        \
             print(\"%.2f\" % value)\n    except TypeError as error:\n        print(error)\n\nshow(2.5)\nshow(Fraction(3, 2))\n",
            "a format for this number in an `Any`",
        ),
        (
            "class A:\n    def __eq__(self, other: object) -> bool:\n        return other is not None\n\nprint(1)\n\
             xs: list[A | int] = [A()]\nys: list[A | int] = [1]\nprint(xs == ys)\n",
            "an `__eq__` gets something",
        ),
        (
            "import sys\nfrom enum import IntEnum\n\nclass Level(IntEnum):\n    LOW = 1\n\nclass A:\n    \
             def __eq__(self, other: object) -> bool:\n        return type(other) is int\n\n\
             def f(a: A | Level, b: A | Level) -> bool:\n    return a == b\n\nprint(1)\nprint(f(A(), Level(len(sys.argv))))\n",
            "an `__eq__` gets something",
        ),
        (
            "import sys\nfrom enum import Enum\n\nclass Color(Enum):\n    RED = 1\n\nclass A:\n    \
             def __eq__(self, other: object) -> bool:\n        same = other\n        return isinstance(same, A)\n\n\
             def f(a: A | Color, b: A | Color) -> bool:\n    return a == b\n\nprint(1)\nprint(f(A(), Color(len(sys.argv))))\n",
            "an `__eq__` gets something",
        ),
        (
            "class A:\n    def __eq__(self, other: object) -> bool:\n        return isinstance(other, list)\n\n\
             class B(A):\n    def __eq__(self, other: object) -> bool:\n        return super().__eq__(other)\n\nprint(1)\n\
             xs: list[B | list[int]] = [B()]\nys: list[B | list[int]] = [[1]]\nprint(xs == ys)\n",
            "an `__eq__` gets something",
        ),
        (
            "import sys\n\nprint(1)\nxs: list[object] = [2, 1 + len(sys.argv)]\nif xs[0] is xs[1]:\n    print(3)\n",
            "depends on how they were made",
        ),
        (
            "import sys\n\ndef f(n: int) -> int | None:\n    return n or None\n\nprint(1)\n\
             print(f(len(sys.argv)) is f(len(sys.argv[1:]) + 1))\n",
            "depends on how they were made",
        ),
        ("import json\nprint(1)\ntext: str = json.loads('\"\\\\ud800\"')\n", "half of a surrogate pair"),
        (
            "from dataclasses import asdict, dataclass\nfrom typing import Any\n\nclass Names(list[str]):\n    pass\n\n\
             @dataclass\nclass Group:\n    names: Any\n\nprint(1)\nprint(asdict(Group(Names([\"Ada\"]))))\n",
            "a class below `list` inside a data class",
        ),
        (
            "from functools import singledispatch\n\n@singledispatch\ndef f(x) -> str:\n    return \"else\"\n\n\
             @f.register\ndef _(x: int) -> str:\n    return \"int\"\n\nxs: list[object] = [1, True]\nfor x in xs:\n    print(f(x))\n",
            "add a version for its class",
        ),
        (
            "import sys\nfrom dataclasses import dataclass\n\n@dataclass\nclass A:\n    x: int\n\n    \
             def __post_init__(self) -> None:\n        sys.setrecursionlimit(self.x)\n\nA(5000)\nprint(1)\nA(3 + len(sys.argv))\n",
            "a lower recursion limit, where",
        ),
        (
            "import sys\n\ndef put(limit: int) -> int:\n    sys.setrecursionlimit(limit)\n    return limit\n\n\
             print(1)\n\nclass A:\n    x = put(2 + len(sys.argv))\n",
            "a lower recursion limit, where",
        ),
        (
            "import sys\nfrom functools import reduce\n\ndef put(limit: int, other: int) -> int:\n    \
             sys.setrecursionlimit(limit)\n    return other\n\nprint(1)\nprint(reduce(put, [3, 4]))\n",
            "a lower recursion limit, where",
        ),
        (
            "import sys\n\ndef put(limit: int) -> int:\n    try:\n        sys.setrecursionlimit(limit)\n    \
             except RecursionError:\n        return 0\n    return limit\n\n\
             print(1)\nprint(sum(put(limit) for limit in [5000, 2000]))\n",
            "a lower recursion limit, where",
        ),
    ];
    let folder = std::env::temp_dir();
    for (i, (code, reason)) in cases.into_iter().enumerate() {
        let code = &code.replace("{folder}", &folder.to_string_lossy().replace('\\', "/"));
        let (file, built) = (Temporary::new(&format!("stop{i}.py")), Temporary::program(&format!("stop{i}")));
        file.write(code);
        for ours in [run_typhon("run", &file.0), build_and_run(&file.0, &built.0)] {
            assert_eq!(ours.code, Some(3), "{code}\n{}{}", ours.out, ours.err);
            assert_eq!(ours.out.lines().count(), 1, "{code}");
            assert!(ours.err.lines().last().is_some_and(|l| l.contains(reason)), "{code}\n{}", ours.err);
        }
    }
}

/// Between two steps of a generator, other code can put another tuple where a test has looked.
#[test]
fn stops_when_an_item_has_another_type() {
    let types = [
        "tuple[int, str] | tuple[str, str]",
        "tuple[int | str, str] | tuple[float, str]",
        "tuple[int | str, ...] | tuple[float, str]",
        "tuple[int | str, str]",
    ];
    let attribute = "
from collections.abc import Iterator

class Holder:
    def __init__(self, value: TYPE) -> None:
        self.value = value

def show(holder: Holder) -> Iterator[str]:
    if isinstance(holder.value[0], str):
        yield f\"before {holder.value[0]}\"
        yield f\"after {holder.value[0]}\"

holder = Holder((\"a\", \"b\"))
steps = show(holder)
print(next(steps))
holder.value = (7, \"x\")
print(next(steps))
";
    let variable = "
from collections.abc import Iterator

def pick(n: int) -> TYPE:
    return (\"a\", \"b\") if n == 0 else (7, \"x\")

value = pick(0)

def show() -> Iterator[str]:
    if isinstance(value[0], str):
        yield value[0]
        yield value[0].upper()

steps = show()
print(next(steps))
value = pick(1)
print(next(steps))
";
    for (i, ty) in types.into_iter().enumerate() {
        for (kind, code) in [attribute, variable].into_iter().enumerate() {
            let code = code.replace("TYPE", ty);
            let name = format!("item{i}{kind}");
            let (file, built) = (Temporary::new(&format!("{name}.py")), Temporary::new(&name));
            file.write(&code);
            for ours in [run_typhon("run", &file.0), build_and_run(&file.0, &built.0)] {
                assert_eq!((ours.code, ours.out.lines().count()), (Some(3), 1), "{code}\n{}{}", ours.out, ours.err);
                assert!(ours.err.contains("this has another type"), "{code}\n{}", ours.err);
            }
        }
    }
}

/// A number outgrows 64 bits while more values are needed than can move to the wide version.
#[test]
fn too_many_values_stop() {
    let list = |line: fn(usize) -> String| (0..4200).map(line).collect::<String>();
    let code = format!(
        "def f(x: int, xs: list[int]) -> int:\n{}    y = 1\n    for i in range(100):\n        y = y * (x + 7)\n{}    \
         return y\n\nprint(1)\nprint(f(len(\"\"), [1] * 8))\n",
        list(|i| format!("    a{i} = xs[{}] ^ {i}\n", i % 8)),
        list(|i| format!("    y ^= a{i}\n")),
    );
    let (file, built) = (Temporary::new("many.py"), Temporary::program("many"));
    file.write(&code);
    for ours in [run_typhon("run", &file.0), build_and_run(&file.0, &built.0)] {
        assert_eq!((ours.code, ours.out.trim_end()), (Some(3), "1"), "{}", ours.err);
        let err = ours.err.replace('\r', "");
        assert!(err.contains("line 4204, in f\n    y = y * (x + 7)"), "{}", ours.err);
        assert!(err.ends_with("this whole number needs more than 64 bits\n"), "{}", ours.err);
    }
}
