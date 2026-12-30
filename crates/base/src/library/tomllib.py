# Reads TOML 1.1.
import math
from datetime import date, datetime, time, timedelta, timezone
from io import BufferedIOBase
from typing import Any, Callable

class TOMLDecodeError(ValueError):
    def __init__(self, msg: str, doc: str, pos: int) -> None:
        self.msg = msg
        self.doc = doc
        self.pos = pos
        self.lineno = doc.count("\n", 0, pos) + 1
        self.colno = pos - doc.rfind("\n", 0, pos)
        place = "end of document" if pos >= len(doc) else f"line {self.lineno}, column {self.colno}"
        super().__init__(f"{msg} (at {place})")

def load(fp: BufferedIOBase, /, *, parse_float: Callable[[str], Any] = float) -> dict[str, Any]:
    return loads(fp.read().decode(), parse_float=parse_float)

def loads(s: str, /, *, parse_float: Callable[[str], Any] = float) -> dict[str, Any]:
    reader = _Reader(s.replace("\r\n", "\n"), parse_float)
    reader.read_all()
    return reader.root.values

# A table, or the last one of an array of tables. What is written in one line can't change later.
class _Table:
    def __init__(self) -> None:
        self.values: dict[str, Any] = {}
        self.tables: dict[str, _Table] = {}
        self.rows: list[Any] = []
        self.is_fixed = False
        self.is_declared = False

    # The last table on a path, if all of them are there.
    def find(self, path: list[str]) -> _Table | None:
        table: _Table | None = self
        for name in path:
            if table is None:
                return None
            table = table.tables.get(name)
        return table

    def has_fixed(self, path: list[str]) -> bool:
        table: _Table | None = self
        for name in path:
            table = table.tables.get(name)
            if table is None:
                return False
            if table.is_fixed:
                return True
        return False

    # The table at the end of a path, which is made if it is missing, or none if a value is there.
    def reach(self, path: list[str]) -> _Table | None:
        table = self
        for name in path:
            following = table.tables.get(name)
            if following is None:
                if name in table.values:
                    return None
                following = _Table()
                table.tables[name] = following
                table.values[name] = following.values
            table = following
        return table

    def put(self, name: str, value: Any) -> None:
        self.values[name] = value
        if isinstance(value, (dict, list)):
            fixed = _Table()
            fixed.is_fixed = True
            self.tables[name] = fixed

_BARE = frozenset("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_")
_ESCAPES = {
    "b": "\b", "t": "\t", "n": "\n", "f": "\f", "r": "\r", "e": "\x1b", '"': '"', "\\": "\\",
}
_HEX_SIZES = {"x": 2, "u": 4, "U": 8}

def _is_control(letter: str) -> bool:
    return letter < " " and letter != "\t" or letter == "\x7f"

class _Reader:
    def __init__(self, text: str, parse_float: Callable[[str], Any]) -> None:
        self.text = text
        self.at = 0
        self.parse_float = parse_float
        self.root = _Table()

    def wrong(self, message: str, at: int = -1) -> TOMLDecodeError:
        return TOMLDecodeError(message, self.text, self.at if at < 0 else at)

    def next(self) -> str:
        return self.text[self.at:self.at + 1]

    def skip_blanks(self) -> None:
        text = self.text
        while self.at < len(text) and text[self.at] in " \t":
            self.at += 1

    def skip_comment(self) -> None:
        if self.next() != "#":
            return
        text = self.text
        while self.at < len(text) and text[self.at] != "\n":
            if _is_control(text[self.at]):
                raise self.wrong(f"Found invalid character {text[self.at]!r}")
            self.at += 1

    def skip_lines(self) -> None:
        while True:
            start = self.at
            while self.next() and self.next() in " \t\n":
                self.at += 1
            self.skip_comment()
            if self.at == start:
                return

    def read_all(self) -> None:
        header: list[str] = []
        # Tables that a name with dots has made can't get a header later.
        made: list[_Table] = []
        while True:
            self.skip_blanks()
            letter = self.next()
            if letter == "\n":
                self.at += 1
                continue
            if letter == "":
                return
            if letter == "[":
                for table in made:
                    table.is_declared = True
                made = []
                header = self.read_header()
                self.skip_blanks()
            elif letter in _BARE or letter in ("'", '"'):
                self.read_statement(header, made)
                self.skip_blanks()
            elif letter != "#":
                raise self.wrong("Invalid statement")
            self.skip_comment()
            if self.next() not in ("", "\n"):
                raise self.wrong("Expected newline or end of document after a statement")
            self.at += 1

    def read_header(self) -> list[str]:
        is_array = self.text.startswith("[[", self.at)
        self.at += 2 if is_array else 1
        self.skip_blanks()
        path = self.read_key()
        table = self.root.find(path)
        is_fixed = self.root.has_fixed(path)
        if is_array:
            if is_fixed:
                raise self.wrong(f"Cannot mutate immutable namespace {tuple(path)}")
            self.add_row(path)
            if not self.text.startswith("]]", self.at):
                raise self.wrong("Expected ']]' at the end of an array declaration")
            self.at += 2
            return path
        if is_fixed or table is not None and table.is_declared:
            raise self.wrong(f"Cannot declare {tuple(path)} twice")
        table = self.root.reach(path)
        if table is None:
            raise self.wrong("Cannot overwrite a value")
        table.is_declared = True
        if self.next() != "]":
            raise self.wrong("Expected ']' at the end of a table declaration")
        self.at += 1
        return path

    def add_row(self, path: list[str]) -> None:
        above = self.root.reach(path[:-1])
        name = path[-1]
        row = _Table()
        row.is_declared = True
        if above is not None:
            last = above.tables.get(name)
            if last is not None and last.rows:
                row.rows = last.rows
            elif name in above.values:
                above = None
        if above is None:
            raise self.wrong("Cannot overwrite a value")
        if not row.rows:
            above.values[name] = row.rows
        row.rows.append(row.values)
        above.tables[name] = row

    def read_statement(self, header: list[str], made: list[_Table]) -> None:
        path, value = self.read_pair()
        for size in range(1, len(path)):
            table = self.root.find(header + path[:size])
            if table is not None and table.is_declared:
                raise self.wrong(f"Cannot redefine namespace {tuple(header + path[:size])}")
        above = header + path[:-1]
        if self.root.has_fixed(above):
            raise self.wrong(f"Cannot mutate immutable namespace {tuple(above)}")
        table = self.root.reach(above)
        if table is None or path[-1] in table.values:
            raise self.wrong("Cannot overwrite a value")
        table.put(path[-1], value)
        for size in range(1, len(path)):
            table = self.root.find(header + path[:size])
            if table is not None:
                made.append(table)

    def read_pair(self) -> tuple[list[str], Any]:
        path = self.read_key()
        if self.next() != "=":
            raise self.wrong("Expected '=' after a key in a key/value pair")
        self.at += 1
        self.skip_blanks()
        return path, self.read_value()

    def read_key(self) -> list[str]:
        path = [self.read_name()]
        self.skip_blanks()
        while self.next() == ".":
            self.at += 1
            self.skip_blanks()
            path.append(self.read_name())
            self.skip_blanks()
        return path

    def read_name(self) -> str:
        letter = self.next()
        if letter == "'":
            return self.read_literal()
        if letter == '"':
            return self.read_string()
        start = self.at
        while self.next() in _BARE:
            self.at += 1
        if self.at == start:
            raise self.wrong("Invalid initial character for a key part")
        return self.text[start:self.at]

    def read_value(self) -> Any:
        letter = self.next()
        text = self.text
        if letter == '"':
            return self.read_long_string() if text.startswith('"""', self.at) else self.read_string()
        if letter == "'":
            return self.read_long_literal() if text.startswith("'''", self.at) else self.read_literal()
        if letter == "[":
            return self.read_array()
        if letter == "{":
            return self.read_table()
        if text.startswith("true", self.at):
            self.at += 4
            return True
        if text.startswith("false", self.at):
            self.at += 5
            return False
        if letter and letter in "0123456789+-in":
            return self.read_number()
        raise self.wrong("Invalid value")

    def read_array(self) -> list[Any]:
        values: list[Any] = []
        self.at += 1
        self.skip_lines()
        while self.next() != "]":
            values.append(self.read_value())
            self.skip_lines()
            if self.next() == "]":
                break
            if self.next() != ",":
                raise self.wrong("Unclosed array")
            self.at += 1
            self.skip_lines()
        self.at += 1
        return values

    def read_table(self) -> dict[str, Any]:
        whole = _Table()
        self.at += 1
        self.skip_lines()
        while self.next() != "}":
            path, value = self.read_pair()
            if whole.has_fixed(path):
                raise self.wrong(f"Cannot mutate immutable namespace {tuple(path)}")
            table = whole.reach(path[:-1])
            if table is None:
                raise self.wrong("Cannot overwrite a value")
            if path[-1] in table.values:
                raise self.wrong(f"Duplicate inline table key {path[-1]!r}")
            table.put(path[-1], value)
            self.skip_lines()
            if self.next() == "}":
                break
            if self.next() != ",":
                raise self.wrong("Unclosed inline table")
            self.at += 1
            self.skip_lines()
        self.at += 1
        return whole.values

    # ---- Text ----

    # The text up to some quotes, in which nothing has a special meaning.
    def until(self, quotes: str, start: int) -> str:
        end = self.text.find(quotes, start)
        if end < 0:
            raise self.wrong(f"Expected {quotes!r}", len(self.text))
        for place in range(start, end):
            letter = self.text[place]
            if _is_control(letter) and (letter != "\n" or len(quotes) == 1):
                raise self.wrong(f"Found invalid character {letter!r}", place)
        self.at = end + len(quotes)
        return self.text[start:end]

    def read_literal(self) -> str:
        return self.until("'", self.at + 1)

    def read_long_literal(self) -> str:
        return self.until("'''", self.after_quotes()) + self.more_quotes("'")

    # A line that ends right after three quotes doesn't belong to the text.
    def after_quotes(self) -> int:
        return self.at + (4 if self.text.startswith("\n", self.at + 3) else 3)

    # One or two quotes right before the end belong to the text.
    def more_quotes(self, quote: str) -> str:
        found = ""
        while len(found) < 2 and self.next() == quote:
            self.at += 1
            found += quote
        return found

    def read_string(self) -> str:
        self.at += 1
        return self.read_letters(False)

    def read_long_string(self) -> str:
        self.at = self.after_quotes()
        return self.read_letters(True) + self.more_quotes('"')

    def read_letters(self, is_long: bool) -> str:
        parts: list[str] = []
        text = self.text
        start = self.at
        while True:
            letter = self.next()
            if letter == "":
                raise self.wrong("Unterminated string")
            if letter == '"' and (not is_long or text.startswith('"""', self.at)):
                parts.append(text[start:self.at])
                self.at += 3 if is_long else 1
                return "".join(parts)
            if letter == "\\":
                parts.append(text[start:self.at])
                parts.append(self.read_escape(is_long))
                start = self.at
                continue
            if _is_control(letter) and not (is_long and letter == "\n"):
                raise self.wrong(f"Illegal character {letter!r}")
            self.at += 1

    def read_escape(self, is_long: bool) -> str:
        letter = self.text[self.at + 1:self.at + 2]
        self.at += 2
        if is_long and letter and letter in " \t\n":
            if letter != "\n":
                self.skip_blanks()
                if self.next() == "":
                    return ""
                if self.next() != "\n":
                    raise self.wrong("Unescaped '\\' in a string")
            while self.next() and self.next() in " \t\n":
                self.at += 1
            return ""
        size = _HEX_SIZES.get(letter, 0)
        if size > 0:
            digits = self.text[self.at:self.at + size]
            if len(digits) != size or not all([digit in "0123456789abcdefABCDEF" for digit in digits]):
                raise self.wrong("Invalid hex value")
            self.at += size
            number = int(digits, 16)
            if 0xD800 <= number <= 0xDFFF or number > 0x10FFFF:
                raise self.wrong("Escaped character is not a Unicode scalar value")
            return chr(number)
        found = _ESCAPES.get(letter)
        if found is None:
            raise self.wrong("Unescaped '\\' in a string")
        return found

    # ---- Numbers, and points in time ----

    # Where a run of digits ends, which can have a `_` between two of them.
    def digits(self, at: int, allowed: str) -> int:
        text = self.text
        while at < len(text) and text[at] in allowed:
            at += 1
            if text.startswith("_", at) and at + 1 < len(text) and text[at + 1] in allowed:
                at += 1
        return at

    def read_number(self) -> Any:
        text = self.text
        start = self.at
        found = self.read_date()
        if found is None:
            found = self.read_time()
        if found is not None:
            return found
        for sign, allowed, base in (("0x", "0123456789abcdefABCDEF", 16), ("0b", "01", 2), ("0o", "01234567", 8)):
            if text.startswith(sign, start):
                end = self.digits(start + 2, allowed)
                if end > start + 2:
                    self.at = end
                    return int(text[start:end], base)
        at = start + 1 if text[start] in "+-" else start
        end = at + 1 if text.startswith("0", at) else self.digits(at, "0123456789")
        if end == at:
            word = text[at:at + 3]
            if word == "inf" or word == "nan":
                self.at = at + 3
                return self.parse_float(text[start:at + 3])
            raise self.wrong("Invalid value", start)
        is_float = False
        if text.startswith(".", end):
            stop = self.digits(end + 1, "0123456789")
            if stop > end + 1:
                end = stop
                is_float = True
        if text.startswith("e", end) or text.startswith("E", end):
            first = end + 2 if text[end + 1:end + 2] in ("+", "-") else end + 1
            stop = self.digits(first, "0123456789")
            if stop > first:
                end = stop
                is_float = True
        self.at = end
        if is_float:
            return self.parse_float(text[start:end])
        return int(text[start:end])

    # A number with two digits that is at most so large, or -1.
    def two(self, at: int, most: int) -> int:
        digits = self.text[at:at + 2]
        if len(digits) == 2 and digits.isascii() and digits.isdigit() and int(digits) <= most:
            return int(digits)
        return -1

    # Hours, minutes, seconds, parts of a second, and where they end, or -1.
    def clock(self, at: int) -> tuple[int, int, int, int, int]:
        text = self.text
        hour, minute = self.two(at, 23), self.two(at + 3, 59)
        if hour < 0 or minute < 0 or text[at + 2] != ":":
            return 0, 0, 0, 0, -1
        at += 5
        second = self.two(at + 1, 59) if text.startswith(":", at) else -1
        if second < 0:
            return hour, minute, 0, 0, at
        at += 3
        end = at + 1
        while text.startswith(".", at) and text[end:end + 1] in ("0", "1", "2", "3", "4", "5", "6", "7", "8", "9"):
            end += 1
        if end == at + 1:
            return hour, minute, second, 0, at
        return hour, minute, second, int(text[at + 1:end][:6].ljust(6, "0")), end

    def read_time(self) -> Any:
        hour, minute, second, micro, end = self.clock(self.at)
        if end < 0:
            return None
        self.at = end
        return time(hour, minute, second, micro)

    def read_date(self) -> Any:
        text = self.text
        at = self.at
        year = text[at:at + 4]
        month, day = self.two(at + 5, 12), self.two(at + 8, 31)
        if not (len(year) == 4 and year.isascii() and year.isdigit() and month > 0 and day > 0):
            return None
        if text[at + 4] != "-" or text[at + 7] != "-":
            return None
        start = at
        at += 10
        end = -1
        hour, minute, second, micro = 0, 0, 0, 0
        if text[at:at + 1] in ("T", "t", " "):
            hour, minute, second, micro, end = self.clock(at + 1)
        zone: timezone | None = None
        if end < 0:
            end = at
            is_date = True
        else:
            is_date = False
            sign = text[end:end + 1]
            if sign in ("Z", "z"):
                zone = timezone.utc
                end += 1
            elif sign in ("+", "-"):
                hours, minutes = self.two(end + 1, 23), self.two(end + 4, 59)
                if hours >= 0 and minutes >= 0 and text[end + 3] == ":":
                    away = timedelta(hours=hours, minutes=minutes)
                    zone = timezone(away if sign == "+" else -away)
                    end += 6
        try:
            found: Any = date(int(year), month, day)
            if not is_date:
                found = datetime(int(year), month, day, hour, minute, second, micro, zone)
        except ValueError:
            raise self.wrong("Invalid date or datetime", start)
        self.at = end
        return found
