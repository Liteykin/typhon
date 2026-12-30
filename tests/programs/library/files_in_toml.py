import io
import os
import sys
import tempfile
import tomllib
from datetime import date, datetime, time
from decimal import Decimal
from pathlib import Path
from typing import Any

TEXT = """
# How the server runs.
title = "Example"
version = 3
ratio = 0.75
debug = false
started = 1979-05-27T07:32:00-08:00
day = 1979-05-27
at = 07:32:00.25
tags = ["a", "b", ["nested", 1]]

[server]
host = "localhost"
ports = [8000, 8001, 0x1F90]
limits = {cpu = 2, memory.soft = 10, memory.hard = 20}

[server.tls]
path = 'C:\\certs'
note = \"\"\"
First line \\
    and the same line.
Second line.\"\"\"

[[users]]
name = "Ann"
site."a.b".rights = ["read"]

[[users]]
name = "Bob"

[[users.keys]]
kind = "rsa"
"""


def show(value: Any, depth: int = 0) -> None:
    space = "  " * depth
    if isinstance(value, dict):
        for name, inner in value.items():
            print(f"{space}{name}:")
            show(inner, depth + 1)
    elif isinstance(value, list):
        for inner in value:
            show(inner, depth + 1)
    else:
        print(f"{space}{value!r} {type(value).__name__}")


data = tomllib.loads(TEXT)
show(data)
print(data)
print(data["title"], data["version"] + 1, data["server"]["ports"][0], data["users"][0]["site"]["a.b"]["rights"], data["server"].get("name", "-"))
print(isinstance(data["started"], datetime), isinstance(data["day"], date), isinstance(data["at"], time), data["started"].isoformat())

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "pyproject.toml")
    Path(path).write_text('[project]\nname = "demo"\ndependencies = [\n    "a>=1",\n    "b",\n]\n[tool.x]\nline-length = 120\n')
    with open(path, "rb") as file:
        project = tomllib.load(file)
    for name in project["project"]["dependencies"]:
        print(name)
    print(project["tool"]["x"]["line-length"], project)
print(tomllib.load(io.BytesIO("a = 'é'".encode())), tomllib.loads("a = 1.10\nb = inf", parse_float=Decimal), tomllib.loads("a = 1.10", parse_float=str))
print(tomllib.loads(""), tomllib.loads("# nothing"), tomllib.loads("a = 1\r\nb = 2\r\n"))

for text in ["a = 1\na = 2", "a", "[a]\n[a]", "a = {b = 1}\na.c = 2", 'a = "x', "a = [1", "a = 1979-02-30", "x = tru", *sys.argv[1:]]:
    try:
        print(tomllib.loads(text))
    except tomllib.TOMLDecodeError as error:
        print(f"{error} | {error.msg} | {error.doc!r} {error.pos} {error.lineno} {error.colno} {isinstance(error, ValueError)}")
