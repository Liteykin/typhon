"""Wrong types and names for `pathlib`, `glob`, `os` and `shutil`."""

import glob
import os
import shutil
from pathlib import Path

path = Path("a")
print(path.nothing)
print(path + "b")
print(path / 5)
print(path.read_bytes() + "a")
print("a" + path)
path.name = "b"
x: str = path
open(5.5)


def f(name: str) -> None: ...


f(path)
if path == "a":
    pass


class Mine(Path):
    pass


Path(5)
Path("a", None)
maybe: Path | None = None if len(os.sep) else Path("a")
maybe.exists()
os.listdir(maybe)
os.path.join(maybe, "a")
glob.glob(Path("a"))
shutil.copy("a")
for name in Path("a"):
    pass
print(f"{Path('a'):>10}")
with Path("a") as folder:
    pass
paths: list[str] = Path("a").glob("*")
