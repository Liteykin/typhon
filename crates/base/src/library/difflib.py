# Later: diff_bytes IS_LINE_JUNK(pat) unified_diff(color)
# What two sequences have in common, and what is different.
from builtins.bytes import _bytes_decode, _str_encode
from collections.abc import Callable, Iterable, Iterator, Sequence
from typing import NamedTuple

class Match(NamedTuple):
    a: int
    b: int
    size: int

class SequenceMatcher[T]:
    def __init__(self, isjunk: Callable[[T], bool] | None = None, a: Sequence[T] = (), b: Sequence[T] = (),
                 autojunk: bool = True) -> None:
        self.isjunk = isjunk
        self.autojunk = autojunk
        self.a: list[T] = []
        self.b: list[T] = []
        self.b2j: dict[T, list[int]] = {}
        self.bjunk: set[T] = set()
        self.bpopular: set[T] = set()
        self._blocks: list[Match] | None = None
        self._codes: list[tuple[str, int, int, int, int]] | None = None
        self._counts: dict[T, int] | None = None
        self.set_seqs(a, b)

    def set_seqs(self, a: Sequence[T], b: Sequence[T]) -> None:
        self.set_seq1(a)
        self.set_seq2(b)

    def set_seq1(self, a: Sequence[T]) -> None:
        self.a = [item for item in a]
        self._blocks = None
        self._codes = None

    def set_seq2(self, b: Sequence[T]) -> None:
        self.b = [item for item in b]
        self._blocks = None
        self._codes = None
        self._counts = None
        places: dict[T, list[int]] = {}
        for at, item in enumerate(self.b):
            places.setdefault(item, []).append(at)
        self.bjunk = set()
        self.bpopular = set()
        isjunk = self.isjunk
        if isjunk is not None:
            self.bjunk = {item for item in places if isjunk(item)}
            for item in self.bjunk:
                del places[item]
        if self.autojunk and len(self.b) >= 200:
            # What is almost everywhere says little.
            most = len(self.b) // 100 + 1
            self.bpopular = {item for item, found in places.items() if len(found) > most}
            for item in self.bpopular:
                del places[item]
        self.b2j = places

    def find_longest_match(self, alo: int = 0, ahi: int | None = None, blo: int = 0, bhi: int | None = None) -> Match:
        a, b, places, junk = self.a, self.b, self.b2j, self.bjunk
        a_end = len(a) if ahi is None else ahi
        b_end = len(b) if bhi is None else bhi
        best_a, best_b, size = alo, blo, 0
        ends: dict[int, int] = {}
        for at in range(alo, a_end):
            now: dict[int, int] = {}
            found = places.get(a[at])
            if found is not None:
                for place in found:
                    if place < blo:
                        continue
                    if place >= b_end:
                        break
                    length = now[place] = ends.get(place - 1, 0) + 1
                    if length > size:
                        best_a, best_b, size = at - length + 1, place - length + 1, length
            ends = now
        for is_junk in (False, True):
            while (best_a > alo and best_b > blo and (b[best_b - 1] in junk) == is_junk
                   and a[best_a - 1] == b[best_b - 1]):
                best_a, best_b, size = best_a - 1, best_b - 1, size + 1
            while (best_a + size < a_end and best_b + size < b_end and (b[best_b + size] in junk) == is_junk
                   and a[best_a + size] == b[best_b + size]):
                size += 1
        return Match(best_a, best_b, size)

    def get_matching_blocks(self) -> list[Match]:
        blocks = self._blocks
        if blocks is not None:
            return blocks
        left = [(0, len(self.a), 0, len(self.b))]
        found: list[Match] = []
        while left:
            alo, ahi, blo, bhi = left.pop()
            match = self.find_longest_match(alo, ahi, blo, bhi)
            i, j, size = match
            if size:
                found.append(match)
                if alo < i and blo < j:
                    left.append((alo, i, blo, j))
                if i + size < ahi and j + size < bhi:
                    left.append((i + size, ahi, j + size, bhi))
        found.sort()
        joined: list[Match] = []
        a, b, length = 0, 0, 0
        for i, j, size in found:
            if a + length == i and b + length == j:
                length += size
            else:
                if length:
                    joined.append(Match(a, b, length))
                a, b, length = i, j, size
        if length:
            joined.append(Match(a, b, length))
        joined.append(Match(len(self.a), len(self.b), 0))
        self._blocks = joined
        return joined

    def get_opcodes(self) -> list[tuple[str, int, int, int, int]]:
        codes = self._codes
        if codes is not None:
            return codes
        i, j = 0, 0
        answer: list[tuple[str, int, int, int, int]] = []
        for a, b, size in self.get_matching_blocks():
            if i < a and j < b:
                answer.append(("replace", i, a, j, b))
            elif i < a:
                answer.append(("delete", i, a, j, b))
            elif j < b:
                answer.append(("insert", i, a, j, b))
            i, j = a + size, b + size
            if size:
                answer.append(("equal", a, i, b, j))
        self._codes = answer
        return answer

    def get_grouped_opcodes(self, n: int = 3) -> Iterator[list[tuple[str, int, int, int, int]]]:
        return iter(_grouped(self.get_opcodes(), n))

    def ratio(self) -> float:
        return _ratio(sum([block.size for block in self.get_matching_blocks()]), len(self.a) + len(self.b))

    def quick_ratio(self) -> float:
        counts = self._counts
        if counts is None:
            counts = {}
            for item in self.b:
                counts[item] = counts.get(item, 0) + 1
            self._counts = counts
        left: dict[T, int] = {}
        matches = 0
        for item in self.a:
            count = left[item] if item in left else counts.get(item, 0)
            left[item] = count - 1
            matches += count > 0
        return _ratio(matches, len(self.a) + len(self.b))

    def real_quick_ratio(self) -> float:
        return _ratio(min(len(self.a), len(self.b)), len(self.a) + len(self.b))

def _ratio(matches: int, length: int) -> float:
    return 2.0 * matches / length if length else 1.0

# The first or the last lines of a part.
def _start_of(code: tuple[str, int, int, int, int], n: int) -> tuple[str, int, int, int, int]:
    return (code[0], code[1], min(code[2], code[1] + n), code[3], min(code[4], code[3] + n))

def _end_of(code: tuple[str, int, int, int, int], n: int) -> tuple[str, int, int, int, int]:
    return (code[0], max(code[1], code[2] - n), code[2], max(code[3], code[4] - n), code[4])

# The changes, each with up to `n` equal lines around it. Those that are close share a group.
def _grouped(codes: list[tuple[str, int, int, int, int]], n: int) -> list[list[tuple[str, int, int, int, int]]]:
    # Python shortens these in the list that `get_opcodes` keeps, too.
    if codes and codes[0][0] == "equal":
        codes[0] = _end_of(codes[0], n)
    if codes and codes[-1][0] == "equal":
        codes[-1] = _start_of(codes[-1], n)
    groups: list[list[tuple[str, int, int, int, int]]] = []
    group: list[tuple[str, int, int, int, int]] = []
    for code in codes:
        if code[0] == "equal" and code[2] - code[1] > 2 * n:
            groups.append([*group, _start_of(code, n)])
            group = [_end_of(code, n)]
        else:
            group.append(code)
    if any(code[0] != "equal" for code in group):
        groups.append(group)
    return groups

def get_close_matches(word: str, possibilities: Iterable[str], n: int = 3, cutoff: float = 0.6) -> list[str]:
    if n <= 0:
        raise ValueError(f"n must be > 0: {n!r}")
    if not 0.0 <= cutoff <= 1.0:
        raise ValueError(f"cutoff must be in [0.0, 1.0]: {cutoff!r}")
    matcher = SequenceMatcher[str](None, "", word)
    found: list[tuple[float, str]] = []
    for text in possibilities:
        matcher.set_seq1(text)
        if matcher.real_quick_ratio() >= cutoff and matcher.quick_ratio() >= cutoff:
            ratio = matcher.ratio()
            if ratio >= cutoff:
                found.append((ratio, text))
    found.sort(reverse=True)
    return [text for _, text in found[:n]]

def _with_spaces(line: str, tags: str) -> str:
    return "".join([letter if tag == " " and letter.isspace() else tag for letter, tag in zip(line, tags)]).rstrip()

class Differ:
    def __init__(self, linejunk: Callable[[str], bool] | None = None,
                 charjunk: Callable[[str], bool] | None = None) -> None:
        self.linejunk = linejunk
        self.charjunk = charjunk

    def compare(self, a: Sequence[str], b: Sequence[str]) -> Iterator[str]:
        out: list[str] = []
        for tag, alo, ahi, blo, bhi in SequenceMatcher(self.linejunk, a, b).get_opcodes():
            if tag == "replace":
                self._replace(out, a, alo, ahi, b, blo, bhi)
            elif tag == "delete":
                out.extend(["- " + a[i] for i in range(alo, ahi)])
            elif tag == "insert":
                out.extend(["+ " + b[j] for j in range(blo, bhi)])
            else:
                out.extend(["  " + a[i] for i in range(alo, ahi)])
        return iter(out)

    # Lines that are alike stand next to each other, with marks below what is different.
    def _replace(self, out: list[str], a: Sequence[str], alo: int, ahi: int, b: Sequence[str], blo: int,
                 bhi: int) -> None:
        matcher = SequenceMatcher[str](self.charjunk)
        done_a, done_b = alo, blo
        for j in range(blo, bhi):
            matcher.set_seq2(b[j])
            near = alo + (j - blo)
            start, stop = max(near - 10, done_a), min(near + 11, ahi)
            if start >= stop:
                break
            best, best_ratio = -1, 0.74999
            for i in range(start, stop):
                matcher.set_seq1(a[i])
                if matcher.real_quick_ratio() > best_ratio and matcher.quick_ratio() > best_ratio:
                    ratio = matcher.ratio()
                    if ratio > best_ratio:
                        best, best_ratio = i, ratio
            if best < 0:
                continue
            self._apart(out, a, done_a, best, b, done_b, j)
            old, new = a[best], b[j]
            if old == new:
                out.append("  " + old)
            else:
                old_tags, new_tags = "", ""
                matcher.set_seq1(old)
                for tag, a1, a2, b1, b2 in matcher.get_opcodes():
                    if tag == "equal":
                        old_tags, new_tags = old_tags + " " * (a2 - a1), new_tags + " " * (b2 - b1)
                    else:
                        old_tags += ("^" if tag == "replace" else "-") * (a2 - a1)
                        new_tags += ("^" if tag == "replace" else "+") * (b2 - b1)
                old_tags, new_tags = _with_spaces(old, old_tags), _with_spaces(new, new_tags)
                out.append("- " + old)
                if old_tags:
                    out.append(f"? {old_tags}\n")
                out.append("+ " + new)
                if new_tags:
                    out.append(f"? {new_tags}\n")
            done_a, done_b = best + 1, j + 1
        self._apart(out, a, done_a, ahi, b, done_b, bhi)

    def _apart(self, out: list[str], a: Sequence[str], alo: int, ahi: int, b: Sequence[str], blo: int,
               bhi: int) -> None:
        old = ["- " + a[i] for i in range(alo, ahi)]
        new = ["+ " + b[j] for j in range(blo, bhi)]
        out.extend(new + old if old and len(new) < len(old) else old + new)

def IS_LINE_JUNK(line: str) -> bool:
    return line.strip() in "#"

def IS_CHARACTER_JUNK(ch: str, ws: str = " \t") -> bool:
    return ch in ws

def _is_space(letter: str) -> bool:
    return letter in " \t"

def ndiff(a: Sequence[str], b: Sequence[str], linejunk: Callable[[str], bool] | None = None,
          charjunk: Callable[[str], bool] | None = _is_space) -> Iterator[str]:
    return Differ(linejunk, charjunk).compare(a, b)

def restore(delta: Iterable[str], which: int) -> Iterator[str]:
    if which != 1 and which != 2:
        raise ValueError(f"unknown delta choice (must be 1 or 2): {which!r}")
    own = "- " if which == 1 else "+ "
    return iter([line[2:] for line in delta if line[:2] == "  " or line[:2] == own])

def _range(start: int, stop: int) -> str:
    length = stop - start
    if length == 1:
        return f"{start + 1}"
    return f"{start + 1 if length else start},{length}"

def unified_diff(a: Sequence[str], b: Sequence[str], fromfile: str = "", tofile: str = "", fromfiledate: str = "",
                 tofiledate: str = "", n: int = 3, lineterm: str = "\n") -> Iterator[str]:
    out: list[str] = []
    for group in SequenceMatcher[str](None, a, b).get_grouped_opcodes(n):
        if not out:
            out.append(f"--- {fromfile}{'\t' + fromfiledate if fromfiledate else ''}{lineterm}")
            out.append(f"+++ {tofile}{'\t' + tofiledate if tofiledate else ''}{lineterm}")
        first, last = group[0], group[-1]
        out.append(f"@@ -{_range(first[1], last[2])} +{_range(first[3], last[4])} @@{lineterm}")
        for tag, i1, i2, j1, j2 in group:
            if tag == "equal":
                out.extend([" " + a[i] for i in range(i1, i2)])
                continue
            if tag != "insert":
                out.extend(["-" + a[i] for i in range(i1, i2)])
            if tag != "delete":
                out.extend(["+" + b[j] for j in range(j1, j2)])
    return iter(out)

def _range_in_context(start: int, stop: int) -> str:
    length = stop - start
    if length <= 1:
        return f"{start + length}"
    return f"{start + 1},{stop}"

def context_diff(a: Sequence[str], b: Sequence[str], fromfile: str = "", tofile: str = "", fromfiledate: str = "",
                 tofiledate: str = "", n: int = 3, lineterm: str = "\n") -> Iterator[str]:
    marks = {"insert": "+ ", "delete": "- ", "replace": "! ", "equal": "  "}
    out: list[str] = []
    for group in SequenceMatcher[str](None, a, b).get_grouped_opcodes(n):
        if not out:
            out.append(f"*** {fromfile}{'\t' + fromfiledate if fromfiledate else ''}{lineterm}")
            out.append(f"--- {tofile}{'\t' + tofiledate if tofiledate else ''}{lineterm}")
        first, last = group[0], group[-1]
        out.append(f"***************{lineterm}")
        out.append(f"*** {_range_in_context(first[1], last[2])} ****{lineterm}")
        if any([tag == "replace" or tag == "delete" for tag, _, _, _, _ in group]):
            for tag, i1, i2, _, _ in group:
                if tag != "insert":
                    out.extend([marks[tag] + a[i] for i in range(i1, i2)])
        out.append(f"--- {_range_in_context(first[3], last[4])} ----{lineterm}")
        if any([tag == "replace" or tag == "insert" for tag, _, _, _, _ in group]):
            for tag, _, _, j1, j2 in group:
                if tag != "delete":
                    out.extend([marks[tag] + b[j] for j in range(j1, j2)])
    return iter(out)

# One side of a row: its number, which can be empty or `>` for the rest of a long line, and its text,
# where a zero and one of `+-^` stand before what is different, and a one after it.
class _Side(NamedTuple):
    number: str
    text: str
    is_changed: bool

def _marked(line: str, tags: str) -> str:
    out, done, at = "", 2, 2
    while at < len(tags):
        start, tag = at, tags[at]
        while at < len(tags) and tags[at] == tag:
            at += 1
        if tag in "+-^":
            out += f"{line[done:start]}\0{tag}{line[start:at]}\1"
            done = at
    return out + line[done:]

# Puts the lines of `ndiff` side by side.
class _Rows:
    def __init__(self, lines: list[str]) -> None:
        self.lines = lines
        self.sides: tuple[list[_Side], list[_Side]] = [], []
        self.counts = [0, 0]
        # How many lines the new side has more than the old one.
        self.ahead = 0

    def _add(self, side: int, text: str, is_changed: bool = True) -> None:
        self.counts[side] += 1
        self.sides[side].append(_Side(str(self.counts[side]), text, is_changed))

    def _add_whole(self, side: int, line: str) -> None:
        self._add(side, f"\0{line[0]}{line[2:] or ' '}\1")

    # Empty lines on the side that has fewer.
    def _level(self, ahead: int) -> None:
        for _ in range(abs(ahead)):
            self.sides[0 if ahead > 0 else 1].append(_Side("", "\n", True))
        self.ahead = 0

    def all(self) -> list[tuple[_Side, _Side]]:
        at, lines = 0, self.lines
        while at < len(lines):
            line = lines[at]
            kinds = "".join([following[0] for following in lines[at:at + 4]])
            if kinds[0] == " ":
                self._add(0, line[2:], False)
                self._add(1, line[2:], False)
                at += 1
            elif kinds[:3] == "-?+":
                self._add(0, _marked(line, lines[at + 1]))
                if kinds == "-?+?":
                    self._add(1, _marked(lines[at + 2], lines[at + 3]))
                else:
                    self._add(1, lines[at + 2][2:])
                at += 3 + (kinds == "-?+?")
            elif kinds[:3] == "-+?":
                self._add(0, line[2:])
                self._add(1, _marked(lines[at + 1], lines[at + 2]))
                at += 3
            elif kinds[0] == "-":
                if kinds != "--++" and (kinds == "--?+" or kinds[:3] == "--+" or kinds[:2] == "- "):
                    self._level(self.ahead - 1)
                else:
                    self.ahead -= 1
                self._add_whole(0, line)
                at += 1
            else:
                if kinds[:2] == "+ " or kinds[:2] == "+-" and kinds[:3] != "+--":
                    self._level(self.ahead + 1)
                else:
                    self.ahead += 1
                self._add_whole(1, line)
                at += 1
        self._level(self.ahead)
        return list(zip(self.sides[0], self.sides[1]))

# The rows that are different with some around them. `None` stands where rows are left out.
def _with_context(rows: list[tuple[_Side, _Side]], numlines: int) -> list[tuple[_Side, _Side] | None]:
    out: list[tuple[_Side, _Side] | None] = []
    at, more = 0, 0
    start = 0
    while at < len(rows):
        is_changed = rows[at][0].is_changed or rows[at][1].is_changed
        at += 1
        if more == 0:
            if not is_changed:
                continue
            if at - start > numlines + 1:
                out.append(None)
                start = at - numlines - 1
            out += [row for row in rows[start:at]]
            more, start = numlines, at
        else:
            more = numlines if is_changed else more - 1
            out.append(rows[at - 1])
            start = at
    return out

def _link(target: str, text: str) -> str:
    return f'<a href="#difflib_chg_{target}">{text}</a>'

class HtmlDiff:
    _tables = 0

    def __init__(self, tabsize: int = 8, wrapcolumn: int | None = None, linejunk: Callable[[str], bool] | None = None,
                 charjunk: Callable[[str], bool] | None = _is_space) -> None:
        self._tabsize = tabsize
        self._wrapcolumn = wrapcolumn
        self._linejunk = linejunk
        self._charjunk = charjunk

    def make_file(self, fromlines: Iterable[str], tolines: Iterable[str], fromdesc: str = "", todesc: str = "",
                  context: bool = False, numlines: int = 5, *, charset: str = "utf-8") -> str:
        table = self.make_table(fromlines, tolines, fromdesc, todesc, context, numlines)
        page = f"{_START}{charset}{_HEAD}{_STYLES}{_BODY}{table}{_LEGEND}{_END}"
        return _bytes_decode(_str_encode(page, charset, "xmlcharrefreplace"), charset)

    def make_table(self, fromlines: Iterable[str], tolines: Iterable[str], fromdesc: str = "", todesc: str = "",
                   context: bool = False, numlines: int = 5) -> str:
        number = HtmlDiff._tables
        HtmlDiff._tables += 1
        old, new = [self._expanded(line) for line in fromlines], [self._expanded(line) for line in tolines]
        whole = _Rows(list(ndiff(old, new, self._linejunk, self._charjunk))).all()
        rows: list[tuple[_Side, _Side] | None] = _with_context(whole, numlines) if context else [*whole]
        if self._wrapcolumn:
            rows = self._wrapped(rows, self._wrapcolumn)
        table = "".join(self._lines(rows, number, context, numlines))
        header = ""
        if fromdesc or todesc:
            space = '<th class="diff_next"><br /></th>'
            header = "".join([f'{space}<th colspan="2" class="diff_header">{text}</th>' for text in (fromdesc, todesc)])
            header = f"<thead><tr>{header}</tr></thead>"
        table = f"{_TABLE}to{number}_{_COLUMNS}{header}{_ROWS}{table}{_TABLE_END}"
        for sign, name in (("+", "add"), ("-", "sub"), ("^", "chg")):
            table = table.replace("\0" + sign, f'<span class="diff_{name}">')
        return table.replace("\1", "</span>").replace("\t", "&nbsp;")

    # Spaces that a tab became are tabs, so that they can be told from the others.
    def _expanded(self, line: str) -> str:
        spread = line.replace(" ", "\0").expandtabs(self._tabsize)
        return spread.replace(" ", "\t").replace("\0", " ").rstrip("\n")

    def _wrapped(self, rows: list[tuple[_Side, _Side] | None], width: int) -> list[tuple[_Side, _Side] | None]:
        out: list[tuple[_Side, _Side] | None] = []
        for row in rows:
            if row is None:
                out.append(None)
                continue
            is_changed = row[0].is_changed or row[1].is_changed
            old, new = _pieces(row[0], width), _pieces(row[1], width)
            empty = _Side("", " ", is_changed)
            for at in range(max(len(old), len(new))):
                out.append((old[at] if at < len(old) else empty, new[at] if at < len(new) else empty))
        return out

    # The rows of the table, with links from each difference to the next one.
    def _lines(self, rows: list[tuple[_Side, _Side] | None], number: int, context: bool, numlines: int) -> list[str]:
        top = f"to{number}_"
        if not rows:
            text = "No Differences Found" if context else "Empty File"
            side = f"<td></td><td>&nbsp;{text}&nbsp;</td>"
            return [_line("", _link(f"{top}_top", "t"), side, side)]
        ids, links = [""] * len(rows), [""] * len(rows)
        count, last, was_changed = 0, 0, False
        for at, row in enumerate(rows):
            is_changed = row is not None and (row[0].is_changed or row[1].is_changed)
            if is_changed and not was_changed:
                ids[max(0, at - numlines)] = f' id="difflib_chg_{top}_{count}"'
                count += 1
                links[at] = _link(f"{top}_{count}", "n")
                last = at
            was_changed = is_changed
        first = rows[0]
        if first is None or not (first[0].is_changed or first[1].is_changed):
            links[0] = _link(f"{top}_0", "f")
        links[last] = _link(f"{top}_top", "t")
        out: list[str] = []
        for at, row in enumerate(rows):
            if row is not None:
                is_changed = row[0].is_changed or row[1].is_changed
                old, new = _cell(row[0], f"from{number}_", is_changed), _cell(row[1], top, is_changed)
                out.append(_line(ids[at], links[at], old, new))
            elif at > 0:
                out.append("        </tbody>        \n        <tbody>\n")
        return out

def _line(id: str, link: str, old: str, new: str) -> str:
    return f'            <tr><td class="diff_next"{id}>{link}</td>{old}<td class="diff_next">{link}</td>{new}</tr>\n'

def _cell(side: _Side, prefix: str, is_changed: bool) -> str:
    id = f' id="{prefix}{side.number}"' if side.number.isdigit() else ""
    text = side.text.replace("&", "&amp;").replace(">", "&gt;").replace("<", "&lt;").replace(" ", "&nbsp;").rstrip()
    look = ' class="diff_changed" ' if is_changed else " "
    return f'<td class="diff_header"{id}>{side.number}</td><td{look}nowrap="nowrap">{text}</td>'

# The parts of a long line. Marks don't count, and one that goes on is set again in the next part.
def _pieces(side: _Side, width: int) -> list[_Side]:
    out: list[_Side] = []
    number, text = side.number, side.text
    while number and len(text) > width and len(text) - text.count("\0") * 3 > width:
        at, count, mark = 0, 0, ""
        while count < width and at < len(text):
            if text[at] == "\0":
                mark = text[at + 1]
                at += 2
            elif text[at] == "\1":
                mark = ""
                at += 1
            else:
                count += 1
                at += 1
        out.append(_Side(number, text[:at] + ("\1" if mark else ""), side.is_changed))
        number, text = ">", (f"\0{mark}" if mark else "") + text[at:]
    out.append(_Side(number, text, side.is_changed))
    return out

_START = '''
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="'''
_HEAD = '''">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Diff comparison</title>
    <style>'''
_STYLES = """
        :root {color-scheme: light dark}
        table.diff {
            font-family: Menlo, Consolas, Monaco, Liberation Mono, Lucida Console, monospace;
            border: medium;
        }
        .diff_header {
            background-color: #e0e0e0;
            font-weight: bold;
        }
        td.diff_header {
            text-align: right;
            padding: 0 8px;
        }
        .diff_next {
            background-color: #c0c0c0;
            padding: 4px 0;
        }
        .diff_add {background-color:palegreen}
        .diff_chg {background-color:#ffff77}
        .diff_sub {background-color:#ffaaaa}
        table.diff[summary="Legends"] {
            margin-top: 20px;
            border: 1px solid #ccc;
        }
        table.diff[summary="Legends"] th {
            background-color: #e0e0e0;
            padding: 4px 8px;
        }
        table.diff[summary="Legends"] td {
            padding: 4px 8px;
        }

        @media (prefers-color-scheme: dark) {
            .diff_header {background-color:#666}
            .diff_next {background-color:#393939}
            .diff_add {background-color:darkgreen}
            .diff_chg {background-color:#847415}
            .diff_sub {background-color:darkred}
            table.diff[summary="Legends"] {border-color:#555}
            table.diff[summary="Legends"] th{background-color:#666}
        }"""
_BODY = """
    </style>
</head>

<body>
    """
_LEGEND = """
    <table class="diff" summary="Legends">
        <tr> <th colspan="2"> Legends </th> </tr>
        <tr> <td> <table border="" summary="Colors">
                      <tr><th> Colors </th> </tr>
                      <tr><td class="diff_add">&nbsp;Added&nbsp;</td></tr>
                      <tr><td class="diff_chg">Changed</td> </tr>
                      <tr><td class="diff_sub">Deleted</td> </tr>
                  </table></td>
             <td> <table border="" summary="Links">
                      <tr><th colspan="2"> Links </th> </tr>
                      <tr><td>(f)irst change</td> </tr>
                      <tr><td>(n)ext change</td> </tr>
                      <tr><td>(t)op</td> </tr>
                  </table></td> </tr>
    </table>"""
_END = """
</body>

</html>"""
_TABLE = """
    <table class="diff" id="difflib_chg_"""
_COLUMNS = """_top"
           cellspacing="0" cellpadding="0" rules="groups" >
        <colgroup></colgroup> <colgroup></colgroup> <colgroup></colgroup>
        <colgroup></colgroup> <colgroup></colgroup> <colgroup></colgroup>
        """
_ROWS = """
        <tbody>
"""
_TABLE_END = """        </tbody>
    </table>"""
