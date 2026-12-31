"""`json.tool`, which reads its options and files like a command."""
import os
import sys
import tempfile
from json.tool import main

folder = tempfile.mkdtemp()
source, target = os.path.join(folder, "in.json"), os.path.join(folder, "out.json")


def show(text: str, *options: str) -> None:
    with open(source, "w", encoding="utf-8") as file:
        file.write(text)
    sys.argv[1:] = [source, target, *options]
    print(options)
    try:
        main()
    except SystemExit as error:
        print("exit", error.code)
        return
    with open(target, encoding="utf-8") as file:
        print(file.read())


DATA = '{"b": [1, 2.50, "x\\u00e9\\"y", null, true], "a": {"c": {}, "d": [], "e": -1e400}}'
show(DATA)
show(DATA, "--compact")
show(DATA, "--tab", "--sort-keys")
show(DATA, "--no-indent", "--no-ensure-ascii")
show(DATA, "--indent", "1")
show('{"b": 1}\n[1, 2]\n"last"\n', "--json-lines", "--compact")
show('{"b": 1}\n[1, 2]\n')
show('{"b": 1,\n]')
show("")

# These colours are only for a terminal, unless the environment asks for them.
os.environ["FORCE_COLOR"] = "1"
show(DATA)
os.environ["NO_COLOR"] = "1"
show(DATA, "--compact")
os.environ["PYTHON_COLORS"] = "1"
show(DATA, "--compact")
os.environ["PYTHON_COLORS"] = "0"
show(DATA, "--compact")
for name in ("in.json", "out.json"):
    os.remove(os.path.join(folder, name))
os.rmdir(folder)
