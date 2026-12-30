"""Texts that a loop makes longer. Their size is only in memory when someone else can look, so this
looks in every way there is: other names, lists, calls, exceptions, and large numbers.
"""


class Page:
    def __init__(self) -> None:
        self.text = ""
        self.old: list[str] = []


def plain(count: int, start: str) -> str:
    out = start
    for i in range(count):
        out += "x"
        out += chr(97 + i % 26)
        if i % 7 == 0:
            out += "é, "
    return out


def looked_at(count: int) -> list[str]:
    out, seen, sizes = "", ["none"], 0
    for i in range(count):
        out += str(i)
        if i % 5 == 0:
            seen.append(out)
        out += "-"
        sizes += len(out)
        if out.endswith("9-"):
            seen.append(out[-4:])
        if i % 6 == 1:
            print(i, out, len(out), sizes)
    return seen


def shared(count: int) -> str:
    a = b = ""
    for i in range(count):
        a += "a"
        if i % 3 == 0:
            b = a
        b += "b"
        if i % 4 == 0:
            a, b = b, a
        if i % 11 == 10:
            a += a
    return f"{a} {b}"


def with_none(count: int, first: str | None) -> str:
    out = first
    for i in range(count):
        if out is None:
            out = "new:"
            continue
        out += chr(48 + i % 10)
        if i % 9 == 8:
            out = None
    return "nothing" if out is None else out


def number(text: str) -> int:
    out, total = "", 1
    for c in text:
        out += c
        try:
            total = total * 1_000_003 + int(out)
        except ValueError as error:
            out = ""
            total += len(str(error))
    out += "!"
    return total * len(out)


def nested(rows: int) -> str:
    page = ""
    for i in range(rows):
        line = ""
        for j in range(i):
            line += "*"
            if j % 2:
                line += "日"
        page += line
        page += "\n"
        if len(page) > 60:
            page = page[-20:]
    return page


def into(page: Page, count: int) -> None:
    text = page.text
    for i in range(count):
        text += "."
        if i % 10 == 9:
            page.text = text
            page.old.append(text)
            text += "|"
    page.old.append(text)


def early(limit: int) -> str:
    out = ""
    while True:
        out += "ab"
        if len(out) > limit:
            return out
        for c in "xyz":
            if c == "y" and len(out) % 3 == 0:
                break
            out += c


def doubled(times: int) -> int:
    out = "ab"
    for _ in range(times):
        out += out
        out += "c"
    return len(out) + out.count("c")


prefix = "start "
print(plain(30, ""), plain(3, prefix), prefix, plain(0, prefix))
print(looked_at(13))
print(shared(24))
print([with_none(n, None) for n in range(12)], [with_none(n, "s") for n in range(12)])
print(number("12a345678901234567890b1"), number(""), number("99"))
print(nested(14))
page = Page()
into(page, 25)
into(page, 4)
print(page.text, page.old)
print([early(n) for n in (0, 5, 12)], doubled(12))
print(len(plain(100_000, "")), plain(100_000, "")[-20:])
word = ""
for letter in "module":
    word += letter
    word += letter.upper()
print(word, len(word), word == "mModDduUlLeE"[:0] + "mMoOdDuUlLeE")
