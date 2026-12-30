"""Says what the pipeline has to do for a pull request, as lines for `$GITHUB_OUTPUT`:

    python3 tests/support/affected.py HEAD^ HEAD

- `skip`  jobs without anything to do
- `crates`  arguments for `cargo test`: the crates that changed, and all that depend on them
- `only`  the folders with the test programs that changed, if no crate did

Nothing that the change could break may be left out. So whatever this script doesn't know runs everything.
"""

import json
import subprocess
import sys

EVERYTHING = {"skip": "[]", "crates": "--workspace", "only": ""}

# The folders in `tests/` that only the large suite reads. A program can import its neighbours, so a topic such as
# `programs/lists` stays together. The other kinds are small, and some of their tests look at all files at once.
TOPICS = {"programs", "failures"}
KINDS = TOPICS | {"answers", "errors", "files", "fixing", "folders", "strict", "typing", "unittest"}


def affected(changes: list[tuple[str, str]], packages: list[dict]) -> dict[str, str]:
    """What a change needs, from the status and path of each file in it, and what `cargo metadata` says."""
    names = {each["manifest_path"].split("/")[-2]: each["name"] for each in packages}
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
                folders.add("/".join(parts[: 3 if kind in TOPICS else 2]))
            case ["docs", _, *_]:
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
        crates |= {each["name"] for each in packages if any(used["name"] in crates for used in each["dependencies"])}
    # The suite is a test of `typhon`, which depends on every crate. So it runs, with all programs.
    return EVERYTHING | {"crates": " ".join(f"-p {name}" for name in sorted(crates))}


def output(*command: str) -> str:
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout


if __name__ == "__main__":
    fields = output("git", "diff", "--name-status", "--no-renames", "-z", *sys.argv[1:]).split("\0")[:-1]
    packages = json.loads(output("cargo", "metadata", "--no-deps", "--format-version", "1"))["packages"]
    for name, value in affected(list(zip(fields[::2], fields[1::2])), packages).items():
        print(f"{name}={value}")
