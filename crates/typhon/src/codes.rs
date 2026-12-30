//! Explains every error code. A test compiles all examples, so they stay correct.

pub struct Code {
    pub code: &'static str,
    pub title: &'static str,
    pub why: &'static str,
    /// A program that gives exactly this error.
    pub wrong: &'static str,
    /// The same program without the error.
    pub right: &'static str,
}

pub const CODES: &[Code] = &[
    Code {
        code: "E0101",
        title: "the text can't be split into words",
        why: "A quote or bracket has no partner, the indentation doesn't line up, or a character has no meaning in Python.",
        wrong: "total = (1 + 2\n",
        right: "total = (1 + 2)\n",
    },
    Code {
        code: "E0102",
        title: "the words don't form a statement",
        why: "Python's own grammar doesn't allow this. Many of these come from habits in other languages, so the message shows how Python writes it.",
        wrong: "ready = True\nif ready\n    print(1)\n",
        right: "ready = True\nif ready:\n    print(1)\n",
    },
    Code {
        code: "E0201",
        title: "a value has another type than its place",
        why: "An `int` is never turned into a `float` silently, and a `bool` never into an `int`. Python would keep the original type and print it differently (`1` and not `1.0`), so a silent conversion would change your program's output.",
        wrong: "def half(x: float) -> float:\n    return x / 2\n\nprint(half(3))\n",
        right: "def half(x: float) -> float:\n    return x / 2\n\nprint(half(3.0))\n",
    },
    Code {
        code: "E0202",
        title: "a variable changes its type",
        why: "A variable keeps one type for its whole life, unless you give it a union such as `int | str`. That is what lets it live in a register, and it catches a sum that starts as `0` and turns into a `float` halfway.",
        wrong: "total = 0\nfor i in range(3):\n    total += i * 0.5\nprint(total)\n",
        right: "total = 0.0\nfor i in range(3):\n    total += i * 0.5\nprint(total)\n",
    },
    Code {
        code: "E0203",
        title: "an operator doesn't work on these types",
        why: "Python would raise a `TypeError` here, or do something that is almost never meant, such as `is` between numbers or `~` on a `bool`.",
        wrong: "x = 2.5\nprint(x << 1)\n",
        right: "x = 2\nprint(x << 1)\n",
    },
    Code {
        code: "E0204",
        title: "a definition needs a type",
        why: "Every parameter and every result has a written type. Types inside a function are worked out for you. With the types at its edges, a function can be checked and compiled without looking at any other. Where they are missing, `typhon run` and `typhon build` work them out from how the whole program uses each value, and refuse it only where nothing says what a type is. `typhon check --fix` writes them into the file. It also turns `Point = namedtuple(\"Point\", \"x y\")` into a `class Point(NamedTuple):` with a type for each part.",
        wrong: "def double(n) -> int:\n    return n * 2\n\nprint(double(2))\n",
        right: "def double(n: int) -> int:\n    return n * 2\n\nprint(double(2))\n",
    },
    Code {
        code: "E0205",
        title: "a call doesn't fit the function",
        why: "The number of arguments or one of their names doesn't match the definition, or the thing that is called isn't a function. Python would only find out when the line runs.",
        wrong: "def area(width: int, height: int) -> int:\n    return width * height\n\nprint(area(2))\n",
        right: "def area(width: int, height: int) -> int:\n    return width * height\n\nprint(area(2, 3))\n",
    },
    Code {
        code: "E0206",
        title: "a value might be `None`",
        why: "The type says that there can be `None`, and nothing before this line rules it out. Python would raise an `AttributeError` or a `TypeError`, but only when it happens. After a test like `if node is not None:`, Typhon knows better, until something sets the variable again.",
        wrong: "class Node:\n    def __init__(self, value: int, next: Node | None) -> None:\n        self.value = value\n        self.next = next\n\ndef second(node: Node) -> int:\n    return node.next.value\n\nprint(second(Node(1, Node(2, None))))\n",
        right: "class Node:\n    def __init__(self, value: int, next: Node | None) -> None:\n        self.value = value\n        self.next = next\n\ndef second(node: Node) -> int:\n    if node.next is None:\n        return 0\n    return node.next.value\n\nprint(second(Node(1, Node(2, None))))\n",
    },
    Code {
        code: "E0207",
        title: "a format doesn't work for this value",
        why: "What comes after the colon in an f-string says how to write the value, and not every format works for every type. Python would raise a `ValueError`, but only when it gets there. The formats of `struct` are read while compiling too, if they are written out or in a variable that is set only once: from `\">2I\"`, Typhon knows that `unpack` gives a `tuple[int, int]`.",
        wrong: "price = 2.5\nprint(f\"{price:d}\")\n",
        right: "price = 2.5\nprint(f\"{price:.2f}\")\n",
    },
    Code {
        code: "E0208",
        title: "a regular expression has a mistake",
        why: "`re` reads the pattern when the program gets there, and then raises a `PatternError`, or an `IndexError` for a group that isn't in it. Typhon reads every pattern that is written out while it compiles. From that it also knows which groups a match always has: those are a `str`, and the others a `str | None`.",
        wrong: "import re\n\nprint(re.findall(\"(a|b\", \"cab\"))\n",
        right: "import re\n\nprint(re.findall(\"(a|b)\", \"cab\"))\n",
    },
    Code {
        code: "E0301",
        title: "something has no value yet",
        why: "The program needs a variable or an attribute that nothing has set by then, so Python would raise a `NameError`, an `UnboundLocalError` or an `AttributeError`. If only some of the paths to a line leave a variable without a value, the program fails like in Python, when it comes that way. The same goes for an attribute that `__init__` only sets sometimes, that another method sets later, or that a `del` takes away. Strict mode wants a value on every path.",
        wrong: "def show() -> None:\n    print(total)\n\nshow()\ntotal = 3\n",
        right: "def show() -> None:\n    print(total)\n\ntotal = 3\nshow()\n",
    },
    Code {
        code: "E0302",
        title: "a function can end without its result",
        why: "Some path reaches the end of the function without a `return`. Python would return `None` there, which isn't the type that the function promises.",
        wrong: "def sign(n: int) -> int:\n    if n < 0:\n        return -1\n\nprint(sign(2))\n",
        right: "def sign(n: int) -> int:\n    if n < 0:\n        return -1\n    return 1\n\nprint(sign(2))\n",
    },
    Code {
        code: "E0303",
        title: "a name isn't defined",
        why: "Nothing with this name exists in the function, in the file or in Python. Usually it's a typing mistake, so the message offers the closest name.",
        wrong: "radius = 2\nprint(raduis)\n",
        right: "radius = 2\nprint(radius)\n",
    },
    Code {
        code: "E0304",
        title: "a name is defined twice",
        why: "In Python the second definition replaces the first while the program runs, so what a call does would depend on when it runs. In Typhon a function's name always means one function.",
        wrong: "def size() -> int:\n    return 1\n\ndef size() -> int:\n    return 2\n\nprint(size())\n",
        right: "def size() -> int:\n    return 1\n\ndef new_size() -> int:\n    return 2\n\nprint(size() + new_size())\n",
    },
    Code {
        code: "E0305",
        title: "there is no module with this name",
        why: "An import looks for a file next to the program that is run, or for a folder with that name, and then in the folders of `PYTHONPATH`, just like Python. It also follows `sys.path.insert(0, folder)` and `sys.path.append(folder)` above the import, if the folder comes from texts, `__file__`, `os.path` and `pathlib.Path`. `typhon why` lists the modules of Python that Typhon has. Packages that `pip` or `uv` install aren't among them, because most of those aren't fully typed.",
        wrong: "import helpers\n\nprint(helpers.area(2))\n",
        right: "import math\n\nprint(math.sqrt(2.0))\n",
    },
    Code {
        code: "E0306",
        title: "nobody waits for a coroutine",
        why: "A call of an `async def` only makes a coroutine. Its code runs once something waits for it: `await`, `asyncio.create_task`, `asyncio.gather` or `asyncio.run`. Python would only print a warning, and go on without what the call was for.",
        wrong: "import asyncio\n\nasync def save(name: str) -> None:\n    print(\"saved\", name)\n\nasync def main() -> None:\n    save(\"notes\")\n\nasyncio.run(main())\n",
        right: "import asyncio\n\nasync def save(name: str) -> None:\n    print(\"saved\", name)\n\nasync def main() -> None:\n    await save(\"notes\")\n\nasyncio.run(main())\n",
    },
    Code {
        code: "E0401",
        title: "strict mode can't prove that this always works",
        why: "Without `--strict`, Typhon keeps a small check here and stops the program should it ever fail. Strict mode wants proof instead, so that nothing is tested in the middle of a loop. Every function is judged by itself, whoever calls it. A limit from an `assert` or an `if` is all it takes, and the message offers the widest one that works.",
        wrong: "def squares(n: int) -> int:\n    total = 0\n    for i in range(n):\n        total += i * i\n    return total\n\nprint(squares(10))\n",
        right: "def squares(n: int) -> int:\n    assert n <= 1_000_000\n    total = 0\n    for i in range(n):\n        total += i * i\n    return total\n\nprint(squares(10))\n",
    },
    Code {
        code: "E0402",
        title: "this fails every time it runs",
        why: "Typhon follows the values through the program, also into the functions that a call reaches. Where that shows that a line can only raise an exception, the program stops being a program with a bad day and becomes one with a mistake, so you hear about it before it runs. If the exception is what you want, write `raise`, or catch it in the same function.",
        wrong: "def average(numbers: list[int]) -> float:\n    return sum(numbers) / len(numbers)\n\nprint(average([]))\n",
        right: "def average(numbers: list[int]) -> float:\n    return sum(numbers) / len(numbers) if numbers else 0.0\n\nprint(average([]))\n",
    },
    Code {
        code: "E0403",
        title: "an exception could end the program in strict mode",
        why: "An exception may go up through as many calls as it likes, as always in Python. With `--strict`, someone on the way has to catch it, so that nothing that is typed in, read from a file or looked up can end the program by surprise. An `assert` and `sys.exit(message)` are decisions, so they may. Running out of memory and endless recursion are not covered.",
        wrong: "def number(text: str) -> int:\n    return int(text)\n\nfor text in [\"1\", \"two\"]:\n    print(number(text))\n",
        right: "def number(text: str) -> int | None:\n    try:\n        return int(text)\n    except ValueError:\n        return None\n\nfor text in [\"1\", \"two\"]:\n    print(number(text))\n",
    },
    Code {
        code: "E0404",
        title: "a default that all calls share, in strict mode",
        why: "Python makes a default when it reaches the `def`, and never again. What one call adds to such a list is still there in the next one, which hardly anybody wants. Without `--strict`, Typhon does exactly what Python does.",
        wrong: "def add(x: int, xs: list[int] = []) -> list[int]:\n    xs.append(x)\n    return xs\n\nprint(add(1), add(2))\n",
        right: "def add(x: int, xs: list[int] | None = None) -> list[int]:\n    if xs is None:\n        xs = []\n    xs.append(x)\n    return xs\n\nprint(add(1), add(2))\n",
    },
    Code {
        code: "E0901",
        title: "this version can't compile it yet",
        why: "This is valid Python, and nothing is wrong with your code. Typhon says so before the program starts, and never falls back to something slower.",
        wrong: "print(eval(\"6 * 7\"))\n",
        right: "print(6 * 7)\n",
    },
];

pub fn find(code: &str) -> Option<&'static Code> {
    CODES.iter().find(|c| c.code.eq_ignore_ascii_case(code))
}

#[cfg(test)]
mod tests {
    use super::*;
    use typhon_base::Source;

    #[test]
    fn examples_are_true() {
        for code in CODES {
            let problems = |text: &str| {
                let source = Source::new(code.code, text.to_string());
                let strict = ["E0401", "E0403", "E0404"].contains(&code.code);
                let problems = crate::front(&source, strict, false, |_| ()).err().unwrap_or_default();
                let mut codes: Vec<_> = problems.iter().map(|p| p.code).collect();
                codes.dedup();
                codes
            };
            assert_eq!(problems(code.wrong), [code.code], "{}", code.wrong);
            assert_eq!(problems(code.right), [""; 0], "{}", code.right);
        }
    }
}
