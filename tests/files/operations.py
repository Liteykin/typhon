"""Does with files what the input says, one operation per line. `tests/fuzz/fuzz_files.py` makes these up."""

import sys
from io import TextIOWrapper


def text_of(word: str) -> str:
    return word.replace("\\r", "\r").replace("\\n", "\n").replace("\\e", "").replace("\\s", " ")


def newline_of(word: str) -> str | None:
    return None if word == "-" else text_of(word)


def short(text: str) -> str:
    return repr(text) if len(text) < 60 else f"{text[:20]!r}...{text[-20:]!r} {len(text)}"


def do(f: TextIOWrapper, name: str, args: list[str]) -> str:
    if name == "read":
        return short(f.read(int(args[0])))
    if name == "line":
        return short(f.readline(int(args[0])))
    if name == "next":
        return short(next(f, "over"))
    if name == "lines":
        lines = [line for line in f]
        return f"{len(lines)} {sum(len(line) for line in lines)} {short(lines[-1]) if lines else ''}"
    if name == "write":
        return str(f.write(text_of(args[0]) * int(args[1])))
    if name == "seek":
        return str(f.seek(int(args[0]), int(args[1])))
    if name == "tell":
        return str(f.tell())
    if name == "flush":
        f.flush()
        return "flushed"
    f.close()
    return "closed"


def main() -> None:
    opened: dict[str, TextIOWrapper] = {}
    for number, command in enumerate(sys.stdin):
        words = command.split()
        name, args = words[0], words[1:]
        try:
            if name == "open":
                if args[0] in opened:
                    del opened[args[0]]
                opened[args[0]] = open(args[0], args[1], newline=newline_of(args[2]))
                print(number, opened[args[0]])
            elif name == "clear":
                opened.clear()
            elif args[-1] in opened:
                print(number, command.strip()[:40], do(opened[args[-1]], name, args[:-1]))
        except ValueError as e:
            print(number, command.strip()[:40], type(e).__name__, e)
        except OSError as e:
            print(number, command.strip()[:40], type(e).__name__, e)


main()
