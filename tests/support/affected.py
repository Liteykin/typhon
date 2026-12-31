"""Says what the pipeline has to do for a pull request, as lines for `$GITHUB_OUTPUT`:

    python3 tests/support/affected.py HEAD^ HEAD

- `skip`  jobs without anything to do
- `crates`  arguments for `cargo test`: the crates that changed, and all that depend on them
- `only`  the folders with the test programs that changed, if no crate did

Nothing that the change could break may be left out. So whatever this script doesn't know runs everything.
"""

import subprocess
import sys
import tomllib
from pathlib import Path

EVERYTHING = {"skip": "[]", "crates": "--workspace", "only": ""}

# The folders in `tests/` that only the large suite reads. A program can import its neighbours, so a topic such as
# `programs/lists` stays together. The other kinds are small, and some of their tests look at all files at once.
TOPICS = {"programs", "failures"}
KINDS = TOPICS | {"answers", "errors", "files", "fixing", "folders", "strict", "typing", "unittest"}


def affected(changes: list[tuple[str, str]], manifests: dict[str, dict]) -> dict[str, str]:
    """What a change needs, from the status and path of each file in it, and the `Cargo.toml` of each folder."""
    names = {folder: each["package"]["name"] for folder, each in manifests.items()}
    crates: set[str] = set()
    folders: set[str] = set()
    for status, path in changes:
        parts = path.split("/")
        match parts:
            # Something else may need a file that is gone, and a space would divide the list of folders.
            case _ if status not in ("A", "M") or path.split() != [path]:
                return EVERYTHING
            case ["crates", folder, _, *_] if folder in names:
                crates.add(names[folder])
            case ["tests", kind, _, *_] if kind in KINDS:
                folders.add("/".join(parts[: 3 if kind in TOPICS and len(parts) > 3 else 2]))
            case ["docs" | "website", _, *_]:
                pass
            case [name] if name.endswith(".md"):
                pass
            case _:
                return EVERYTHING
    if not crates and not folders:
        return EVERYTHING | {"skip": '["lint", "test"]'}
    if not crates:
        return EVERYTHING | {"skip": '["lint"]', "only": " ".join(sorted(folders))}
    known = 0
    while known < len(crates):
        known = len(crates)
        # A name counts wherever it stands, so that no kind of dependency is forgotten.
        crates |= {names[each] for each, text in manifests.items() if any(f"'{name}'" in str(text) for name in crates)}
    # The suite is a test of `typhon`, which depends on every crate. So it runs, with all programs.
    return EVERYTHING | {"crates": " ".join(f"-p {name}" for name in sorted(crates))}


MANIFESTS = {file.parent.name: tomllib.loads(file.read_text()) for file in Path("crates").glob("*/Cargo.toml")}

if __name__ == "__main__":
    command = ["git", "diff", "--name-status", "--no-renames", "-z", *sys.argv[1:]]
    fields = subprocess.check_output(command, text=True).split("\0")[:-1]
    for name, value in affected(list(zip(fields[::2], fields[1::2])), MANIFESTS).items():
        print(f"{name}={value}")
