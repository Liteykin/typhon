import json
import os
import re
import sys
from argparse import ArgumentParser
from io import TextIOWrapper
from typing import Any

_PARTS = (
    r'(?P<key>"(\\.|[^"\\])*")(?=:)|(?P<string>"(\\.|[^"\\])*")|(?P<number>NaN|-?Infinity|[0-9\-+.Ee]+)'
    r"|(?P<word>true|false|null)"
)
_COLORS = {"key": "\x1b[1m", "string": "\x1b[32m", "number": "\x1b[33m", "word": "\x1b[1;34m"}

def _has_colors(file: TextIOWrapper) -> bool:
    wanted = os.environ.get("PYTHON_COLORS")
    if wanted == "0" or wanted == "1":
        return wanted == "1"
    if os.environ.get("NO_COLOR"):
        return False
    if os.environ.get("FORCE_COLOR"):
        return True
    return os.environ.get("TERM") != "dumb" and file.isatty()

def _colored(part: re.Match[str]) -> str:
    text: str = part.group()
    return f"{_COLORS[part.lastgroup or '']}{text}\x1b[0m"

def main() -> None:
    parser = ArgumentParser(
        description="A simple command line interface for json module to validate and pretty-print JSON objects.")
    parser.add_argument("infile", nargs="?", default="-",
                        help="a JSON file to be validated or pretty-printed; defaults to `stdin`")
    parser.add_argument("outfile", nargs="?", default=None, help="write the output of `infile` to `outfile`")
    parser.add_argument("--sort-keys", action="store_true", default=False,
                        help="sort the output of dictionaries alphabetically by key")
    parser.add_argument("--no-ensure-ascii", dest="ensure_ascii", action="store_false",
                        help="disable escaping of non-ASCII characters")
    parser.add_argument("--json-lines", action="store_true", default=False,
                        help="parse input using the JSON Lines format. "
                             "Use with `--no-indent` or `--compact` to produce valid JSON Lines output.")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--indent", default=4, type=int,
                       help="separate items with newlines and use this number of spaces for indentation")
    group.add_argument("--tab", action="store_const", dest="indent", const="\t",
                       help="separate items with newlines and use tabs for indentation")
    group.add_argument("--no-indent", action="store_const", dest="indent", const=None,
                       help="separate items with spaces rather than newlines")
    group.add_argument("--compact", action="store_true", help="suppress all whitespace separation (most compact)")
    options = parser.parse_args()
    try:
        name = options.infile
        infile = sys.stdin if name is None or name == "-" else open(name, encoding="utf-8")
        texts = infile.readlines() if options.json_lines else [infile.read()]
        if infile is not sys.stdin:
            infile.close()
        # Without lines, everything is read before the other file is opened.
        first: list[Any] = [] if options.json_lines else [json.loads(texts.pop())]
        outfile = sys.stdout if options.outfile is None else open(options.outfile, "w", encoding="utf-8")
        with outfile:
            has_colors = _has_colors(outfile)
            while first or texts:
                value: Any = first.pop() if first else json.loads(texts.pop(0))
                text = json.dumps(
                    value, sort_keys=options.sort_keys, indent=None if options.compact else options.indent,
                    ensure_ascii=options.ensure_ascii, separators=(",", ":") if options.compact else None)
                outfile.write(re.sub(_PARTS, _colored, text) if has_colors else text)
                outfile.write("\n")
    except ValueError as error:
        raise SystemExit(str(error))
