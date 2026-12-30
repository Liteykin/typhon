"""Turns a subset of Markdown into HTML: headings, lists, quotes, code, tables, emphasis and links."""

from collections.abc import Callable

ESCAPES = {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;"}
MARKS = {"**": "strong", "~~": "del", "*": "em", "_": "em"}


def escape(text: str) -> str:
    return "".join([ESCAPES.get(char, char) for char in text])


def inline(text: str) -> str:
    """The HTML for the marks inside of a line. A mark without a partner stays as it is."""
    parts: list[str] = []
    at = 0
    while at < len(text):
        char = text[at]
        if char == "\\" and at + 1 < len(text):
            parts.append(escape(text[at + 1]))
            at += 2
            continue
        if char == "`" and (end := text.find("`", at + 1)) > 0:
            parts.append(f"<code>{escape(text[at + 1 : end])}</code>")
            at = end + 1
            continue
        if char == "[" and (middle := text.find("](", at)) > 0 and (end := text.find(")", middle)) > 0:
            parts.append(f'<a href="{escape(text[middle + 2 : end])}">{inline(text[at + 1 : middle])}</a>')
            at = end + 1
            continue
        if char in "*_~":
            mark = text[at : at + 2] if text[at : at + 2] in MARKS else char
            start = at + len(mark)
            if mark in MARKS and (end := text.find(mark, start)) > start:
                name = MARKS[mark]
                parts.append(f"<{name}>{inline(text[start:end])}</{name}>")
                at = end + len(mark)
                continue
        parts.append(ESCAPES.get(char, char))
        at += 1
    return "".join(parts)


def end_of(lines: list[str], at: int, belongs: Callable[[str], bool]) -> int:
    """The place after the lines from here on that belong together."""
    while at < len(lines) and belongs(lines[at]):
        at += 1
    return at


def marker(line: str) -> str:
    """What a list item starts with, or an empty text for other lines."""
    if line.startswith("- "):
        return "- "
    number, dot, _ = line.partition(". ")
    return number + dot if dot and number.isdigit() else ""


def is_text(line: str) -> bool:
    return line != "" and line[0] not in "#>|`" and marker(line) == ""


class Page:
    def __init__(self) -> None:
        self.html: list[str] = []

    def add(self, name: str, content: str) -> None:
        self.html.append(f"<{name}>{content}</{name}>")

    def render(self, lines: list[str]) -> None:
        at = 0
        while at < len(lines):
            line = lines[at]
            if line == "":
                at += 1
            elif line == "---":
                self.html.append("<hr>")
                at += 1
            elif line.startswith("#"):
                title = line.lstrip("#")
                self.add(f"h{len(line) - len(title)}", inline(title.strip()))
                at += 1
            elif line.startswith("```"):
                end = end_of(lines, at + 1, lambda line: line != "```")
                self.add("pre", escape("\n".join(lines[at + 1 : end])))
                at = end + 1
            elif line.startswith(">"):
                end = end_of(lines, at, lambda line: line.startswith(">"))
                self.html.append("<blockquote>")
                self.render([line[1:].strip() for line in lines[at:end]])
                self.html.append("</blockquote>")
                at = end
            elif line.startswith("|"):
                end = end_of(lines, at, lambda line: line.startswith("|"))
                self.table(lines[at:end])
                at = end
            elif marker(line):
                at = self.items(lines, at)
            else:
                end = end_of(lines, at + 1, is_text)
                self.add("p", inline(" ".join(lines[at:end])))
                at = end

    def items(self, lines: list[str], at: int) -> int:
        name = "ul" if marker(lines[at]) == "- " else "ol"
        self.html.append(f"<{name}>")
        while at < len(lines) and (start := marker(lines[at])) and (start == "- ") == (name == "ul"):
            end = end_of(lines, at + 1, lambda line: line.startswith("  "))
            self.html.append(f"<li>{inline(lines[at][len(start) :])}")
            self.render([line[2:] for line in lines[at + 1 : end]])
            self.html.append("</li>")
            at = end
        self.html.append(f"</{name}>")
        return at

    def table(self, lines: list[str]) -> None:
        self.html.append("<table>")
        for i, line in enumerate(lines):
            if i == 1:
                continue
            cells = [inline(cell.strip()) for cell in line.strip("|").split("|")]
            name = "th" if i == 0 else "td"
            self.add("tr", "".join([f"<{name}>{cell}</{name}>" for cell in cells]))
        self.html.append("</table>")


class Random:
    def __init__(self, seed: int) -> None:
        self.state = seed

    def below(self, limit: int) -> int:
        self.state = (self.state * 1_103_515_245 + 12_345) % 2**31
        return (self.state >> 8) % limit


WORDS = "river stone light paper garden window copper silver morning engine letter harbour".split()


def words(random: Random, count: int) -> str:
    result: list[str] = []
    for _ in range(count):
        word = WORDS[random.below(len(WORDS))]
        match random.below(20):
            case 0:
                word = f"**{word} and *{word}* **"
            case 1:
                word = f"*{word}*"
            case 2:
                word = f"`{word} < 3`"
            case 3:
                word = f"[the _{word}_](https://example.com/{word}?a=1&b=2)"
            case 4:
                word = f"~~{word}~~ \\* {word}"
            case 5:
                word = f'"{word}" & more'
        result.append(word)
    return " ".join(result)


def section(random: Random, number: int) -> list[str]:
    lines = [f"{'#' * (random.below(3) + 1)} {number}. {words(random, 4)}", ""]
    lines += [words(random, 12) for _ in range(random.below(5) + 1)]
    lines += ["", "- " + words(random, 5), "  1. " + words(random, 3), "  2. " + words(random, 3), "- last", ""]
    lines += ["> " + words(random, 8), "> - " + words(random, 3), "", "```", "if a < b && c > d {", "}", "```"]
    lines += ["| name | value |", "|---|---|"]
    lines += [f"| {words(random, 1)} | {random.below(1000)} |" for _ in range(random.below(4) + 1)]
    return lines + ["---"]


def checksum(text: str) -> int:
    total = 0
    for char in text:
        total = (total * 31 + ord(char)) % 1_000_000_007
    return total


def main() -> None:
    random = Random(99)
    for size in (1, 1000, 3000, 9000):
        lines: list[str] = []
        for number in range(size):
            lines += section(random, number + 1)
        page = Page()
        page.render(lines)
        html = "\n".join(page.html)
        if size == 1:
            print(html)
        print(f"{size} sections, {len(lines)} lines, {html.count('<li>')} items, {len(html)} -> {checksum(html)}")


main()
