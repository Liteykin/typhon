"""Writes the notes of a release:

    python3 scripts/notes.py v0.2.0

First comes the text of the pull request `chore: release 0.2.0`, then every pull request since the release before, with
the first sentence of its text. Needs `gh`, and the whole history of git.
"""

import json
import re
import subprocess
import sys

GROUPS = {"feat": "New", "fix": "Fixed", "perf": "Faster and smaller"}
BREAKING, REST = "Needs a change in your programs", "Behind the scenes"
RELEASE = "chore: release "
TITLE = re.compile(r"(?P<type>[a-z]+)(\([a-z0-9-]+\))?(?P<breaking>!?): (?P<what>.+)")


def run(*command: str) -> str:
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout


def first_sentence(text: str) -> str:
    """What a pull request says about itself in one line, or nothing.

    >>> first_sentence("Reads `.env` files. They can be empty.\\n\\nMore.")
    'Reads `.env` files.'
    >>> first_sentence("A program\\nis smaller now.")
    'A program is smaller now.'
    >>> first_sentence("What changes:\\n\\n- a\\n- b")
    ''
    """
    paragraph = " ".join(text.replace("\r", "").strip().split("\n\n")[0].split())
    sentence = re.match(r"[^#|<*\-].*?\.(?= |$)", paragraph)
    return sentence[0] if sentence else ""


def without_names(text: str) -> str:
    """The text of a pull request without the lines about who wrote it.

    >>> without_names("Two\\nlines.\\n\\nCo-authored-by: A <a@b.c>\\n\\n🤖 Generated with it\\n")
    'Two\\nlines.'
    """
    lines = text.replace("\r", "").split("\n")
    return "\n".join(line for line in lines if not re.match("co-authored-by:|🤖", line, re.IGNORECASE)).strip()


def listed(pulls: list[dict], owner: str) -> str:
    """All pull requests in their groups.

    >>> pull = {"number": 7, "url": "https://x/7", "author": {"login": "me"}}
    >>> print(listed([pull | {"title": "fix(check): find it", "body": "It was lost."}], "me"))
    ### Fixed
    <BLANKLINE>
    - **Find it.** It was lost. [#7](https://x/7)
    >>> print(listed([pull | {"title": "docs!: move", "body": ""}], "you"))
    ### Needs a change in your programs
    <BLANKLINE>
    - **Move.** [#7](https://x/7) by @me
    """
    groups: dict[str, list[str]] = {name: [] for name in [BREAKING, *GROUPS.values(), REST]}
    for pull in pulls:
        title = TITLE.fullmatch(pull["title"])
        assert title, f"no conventional commit: {pull['title']}"
        what = title["what"][0].upper() + title["what"][1:]
        author = pull["author"]["login"]
        parts = [f"- **{what}.**", first_sentence(pull["body"]), f"[#{pull['number']}]({pull['url']})"]
        parts += [f"by @{author}"] * (author != owner)
        group = BREAKING if title["breaking"] else GROUPS.get(title["type"], REST)
        groups[group].append(" ".join(filter(None, parts)))
    return "\n\n".join(f"### {name}\n\n" + "\n".join(lines) for name, lines in groups.items() if lines)


def main(tag: str) -> None:
    project = json.loads(run("gh", "repo", "view", "--json", "owner,url"))
    released = {release["tagName"] for release in json.loads(run("gh", "release", "list", "--json", "tagName"))}
    earlier = run("git", "tag", "--merged", f"{tag}^", "--sort=-version:refname", "v*").split()
    before = next((name for name in earlier if name in released), None)
    titles = run("git", "log", "--format=%s", f"{before}..{tag}" if before else tag).splitlines()
    numbers = [int(found[1]) for title in titles if (found := re.search(r"\(#(\d+)\)$", title))]
    fields = "number,title,body,url,author"
    pulls = [json.loads(run("gh", "pr", "view", str(number), "--json", fields)) for number in numbers]

    beginning = [without_names(pull["body"]) for pull in pulls if pull["title"] == f"{RELEASE}{tag.removeprefix('v')}"]
    others = [pull for pull in pulls if not pull["title"].startswith(RELEASE)]
    parts = [*beginning[:1], "## Pull requests", listed(others, project["owner"]["login"])]
    if before:
        parts.append(f"[Every change since {before}]({project['url']}/compare/{before}...{tag})")
    print("\n\n".join(parts))


if __name__ == "__main__":
    main(sys.argv[1])
