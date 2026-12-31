# Later: DictReader.restkey DictReader(restkey)
# Tables as text: a line for each row, and commas between the fields.
import re
from collections import Counter
from io import TextIOBase
from typing import Iterable
def RefuseLater(allowed: bool, text: str) -> None: ...

QUOTE_MINIMAL = 0
QUOTE_ALL = 1
QUOTE_NONNUMERIC = 2
QUOTE_NONE = 3
QUOTE_STRINGS = 4
QUOTE_NOTNULL = 5

# Stand for what nobody has said.
_USUAL = "as in the dialect"
_USUAL_NUMBER = 1 << 40

class Error(Exception):
    __module__ = "_csv"

# What readers and writers have as their `dialect`. Nobody can change it.
class _Dialect:
    __module__ = "_csv"

    def __init__(self) -> None:
        self._delimiter = ","
        self._quotechar: str | None = '"'
        self._escapechar: str | None = None
        self._doublequote = True
        self._skipinitialspace = False
        self._lineterminator = "\r\n"
        self._quoting = QUOTE_MINIMAL
        self._strict = False

    @property
    def delimiter(self) -> str:
        return self._delimiter

    @property
    def quotechar(self) -> str | None:
        return self._quotechar

    @property
    def escapechar(self) -> str | None:
        return self._escapechar

    @property
    def doublequote(self) -> bool:
        return self._doublequote

    @property
    def skipinitialspace(self) -> bool:
        return self._skipinitialspace

    @property
    def lineterminator(self) -> str:
        return self._lineterminator

    @property
    def quoting(self) -> int:
        return self._quoting

    @property
    def strict(self) -> bool:
        return self._strict

    def _take[D: (_Dialect, Dialect)](self, other: D) -> None:
        delimiter, lineterminator, quoting = other.delimiter, other.lineterminator, other.quoting
        # `_check` refuses these, because a dialect needs them.
        self._delimiter = _USUAL if delimiter is None else delimiter
        self._lineterminator = _USUAL if lineterminator is None else lineterminator
        self._quoting = _USUAL_NUMBER if quoting is None else quoting
        self._quotechar = other.quotechar
        self._escapechar = other.escapechar
        self._doublequote = bool(other.doublequote)
        self._skipinitialspace = bool(other.skipinitialspace)
        self._strict = other.strict

    def _check(self) -> None:
        options = [("delimiter", self._delimiter)]
        for option, value in (("escapechar", self._escapechar), ("quotechar", self._quotechar)):
            if value is not None:
                options.append((option, value))
        for option, value in options:
            if len(value) != 1:
                what = "" if option == "delimiter" else " or None"
                if value == _USUAL:
                    raise TypeError(f'"{option}" must be a unicode character{what}, not NoneType')
                raise TypeError(f'"{option}" must be a unicode character{what}, not a string of length {len(value)}')
        if self._lineterminator == _USUAL:
            raise TypeError('"lineterminator" must be a string, not NoneType')
        if self._quoting == _USUAL_NUMBER:
            raise TypeError('"quoting" must be an integer, not NoneType')
        if not 0 <= self._quoting <= 5:
            raise TypeError('bad "quoting" value')
        if self._quotechar is None and self._quoting != QUOTE_NONE:
            raise TypeError("quotechar must be set if quoting enabled")
        for option, value in options:
            if value in "\r\n" or value == " " and self._skipinitialspace and option != "delimiter":
                raise ValueError(f"bad {option} value")
            if value in self._lineterminator:
                raise ValueError(f"bad {option} or lineterminator value")
        for at, (option, value) in enumerate(options):
            for other, same in options[at + 1:]:
                if value == same:
                    raise ValueError(f"bad {option} or {other} value")

# A dialect with other options than it has itself.
def _made(dialect: str | Dialect | type[Dialect] | _Dialect, delimiter: str = _USUAL, quotechar: str | None = _USUAL,
          escapechar: str | None = _USUAL, doublequote: int = _USUAL_NUMBER, skipinitialspace: int = _USUAL_NUMBER,
          lineterminator: str = _USUAL, quoting: int = _USUAL_NUMBER, strict: int = _USUAL_NUMBER) -> _Dialect:
    made = _Dialect()
    has_quoting = quoting != _USUAL_NUMBER or dialect != _USUAL
    if isinstance(dialect, _Dialect):
        made._take(dialect)
    elif isinstance(dialect, Dialect):
        made._take(dialect)
    elif not isinstance(dialect, str):
        # The attributes of a class that is only known while running can't be read, but a bare object has them.
        made._take(object.__new__(dialect))
    elif dialect != _USUAL:
        made._take(get_dialect(dialect))
    if delimiter != _USUAL:
        made._delimiter = delimiter
    if quotechar != _USUAL:
        made._quotechar = quotechar
    if escapechar != _USUAL:
        made._escapechar = escapechar
    if doublequote != _USUAL_NUMBER:
        made._doublequote = bool(doublequote)
    if skipinitialspace != _USUAL_NUMBER:
        made._skipinitialspace = bool(skipinitialspace)
    if lineterminator != _USUAL:
        made._lineterminator = lineterminator
    if quoting != _USUAL_NUMBER:
        made._quoting = quoting
    if strict != _USUAL_NUMBER:
        made._strict = bool(strict)
    if not has_quoting and made._quotechar is None:
        made._quoting = QUOTE_NONE
    made._check()
    return made

class Dialect:
    delimiter: str | None = None
    quotechar: str | None = None
    escapechar: str | None = None
    doublequote: bool | None = None
    skipinitialspace: bool | None = None
    lineterminator: str | None = None
    quoting: int | None = None
    strict: bool = False

    def __init__(self) -> None:
        try:
            _made(self)
        except TypeError as error:
            raise Error(str(error)) from None

class excel(Dialect):
    delimiter = ","
    quotechar = '"'
    doublequote = True
    skipinitialspace = False
    lineterminator = "\r\n"
    # `QUOTE_MINIMAL`. An object can set its own.
    quoting = 0

class excel_tab(excel):
    delimiter = "\t"

class unix_dialect(Dialect):
    delimiter = ","
    quotechar = '"'
    doublequote = True
    skipinitialspace = False
    lineterminator = "\n"
    # `QUOTE_ALL`.
    quoting = 1

_dialects: dict[str, _Dialect] | None = None

# All dialects with a name. They are made when somebody first asks for one.
def _named() -> dict[str, _Dialect]:
    global _dialects
    if _dialects is None:
        tabs, unix = _Dialect(), _Dialect()
        tabs._delimiter = "\t"
        unix._lineterminator, unix._quoting = "\n", QUOTE_ALL
        _dialects = {"excel": _Dialect(), "excel-tab": tabs, "unix": unix}
    return _dialects

def register_dialect(name: str, /, dialect: str | Dialect | type[Dialect] | _Dialect = _USUAL, *,
                     delimiter: str = _USUAL, quotechar: str | None = _USUAL, escapechar: str | None = _USUAL,
                     doublequote: int = _USUAL_NUMBER, skipinitialspace: int = _USUAL_NUMBER,
                     lineterminator: str = _USUAL, quoting: int = _USUAL_NUMBER, strict: int = _USUAL_NUMBER) -> None:
    _named()[name] = _made(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace,
                           lineterminator, quoting, strict)

def unregister_dialect(name: str) -> None:
    if name not in _named():
        raise Error("unknown dialect")
    del _named()[name]

def get_dialect(name: str) -> _Dialect:
    if name not in _named():
        raise Error("unknown dialect")
    return _named()[name]

def list_dialects() -> list[str]:
    return list(_named())

_field_limit = 131072

def field_size_limit(new_limit: int = _USUAL_NUMBER) -> int:
    global _field_limit
    before = _field_limit
    if new_limit != _USUAL_NUMBER:
        _field_limit = new_limit
    return before

# Without a dialect, a program doesn't need what looks for one.
def reader(csvfile: TextIOBase) -> _Reader:
    return _Reader(_LinesOfFile(csvfile), _Dialect())

def reader(csvfile: Iterable[str]) -> _Reader:
    return _Reader(_Lines(_listed(csvfile)), _Dialect())

def reader(csvfile: TextIOBase, dialect: str | Dialect | type[Dialect] | _Dialect = _USUAL, *, delimiter: str = _USUAL,
           quotechar: str | None = _USUAL, escapechar: str | None = _USUAL, doublequote: int = _USUAL_NUMBER,
           skipinitialspace: int = _USUAL_NUMBER, lineterminator: str = _USUAL, quoting: int = _USUAL_NUMBER,
           strict: int = _USUAL_NUMBER) -> _Reader:
    return _Reader(_LinesOfFile(csvfile), _made(dialect, delimiter, quotechar, escapechar, doublequote,
                                                skipinitialspace, lineterminator, quoting, strict))

def reader(csvfile: Iterable[str], dialect: str | Dialect | type[Dialect] | _Dialect = _USUAL, *,
           delimiter: str = _USUAL, quotechar: str | None = _USUAL, escapechar: str | None = _USUAL,
           doublequote: int = _USUAL_NUMBER, skipinitialspace: int = _USUAL_NUMBER, lineterminator: str = _USUAL,
           quoting: int = _USUAL_NUMBER, strict: int = _USUAL_NUMBER) -> _Reader:
    return _Reader(_Lines(_listed(csvfile)), _made(dialect, delimiter, quotechar, escapechar, doublequote,
                                                skipinitialspace, lineterminator, quoting, strict))

def writer(csvfile: TextIOBase) -> _Writer:
    return _Writer(csvfile, _Dialect())

def writer(csvfile: TextIOBase, dialect: str | Dialect | type[Dialect] | _Dialect = _USUAL, *, delimiter: str = _USUAL,
           quotechar: str | None = _USUAL, escapechar: str | None = _USUAL, doublequote: int = _USUAL_NUMBER,
           skipinitialspace: int = _USUAL_NUMBER, lineterminator: str = _USUAL, quoting: int = _USUAL_NUMBER,
           strict: int = _USUAL_NUMBER) -> _Writer:
    return _Writer(csvfile, _made(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace,
                                  lineterminator, quoting, strict))

# Where a reader is in a row.
_START = 0
_FIRST = 1
_FIELD = 2
_QUOTED = 3
_AFTER_QUOTE = 4
_ESCAPED = 5
_ESCAPED_QUOTED = 6
_ESCAPED_BREAK = 7
_BREAK = 8

# A list can still change, and that counts.
def _listed(items: list[str]) -> list[str]:
    return items

def _listed(items: Iterable[str]) -> list[str]:
    return list(items)

# What a reader gets its lines from.
class _Lines:
    def __init__(self, lines: list[str]) -> None:
        self._lines = lines
        self._at = 0

    def __next__(self) -> str:
        if self._at >= len(self._lines):
            self._lines = []
            raise StopIteration
        self._at += 1
        return self._lines[self._at - 1]

class _LinesOfFile(_Lines):
    def __init__(self, file: TextIOBase) -> None:
        super().__init__([])
        self._file = file

    def __next__(self) -> str:
        line = self._file.readline()
        if not line:
            raise StopIteration
        return line

class _Reader:
    __module__ = "_csv"

    def __init__(self, lines: _Lines, dialect: _Dialect) -> None:
        RefuseLater(dialect.quoting in (QUOTE_MINIMAL, QUOTE_ALL, QUOTE_NONE),
                    "a reader with this `quoting`: in Python, some fields are a float or None")
        self.dialect = dialect
        self.line_num = 0
        self._lines = lines
        self._quote = "" if dialect.quoting == QUOTE_NONE else dialect.quotechar or ""
        self._escape = dialect.escapechar or ""

    def __iter__(self) -> _Reader:
        return self

    def __next__(self) -> list[str]:
        line = next(self._lines)
        self.line_num += 1
        text = line.rstrip("\r\n")
        if (self._quote and self._quote in text or self._escape and self._escape in text or "\r" in text or "\n" in text
                or len(text) > _field_limit or self.dialect.skipinitialspace):
            return self._read(line)
        return text.split(self.dialect.delimiter) if text else []

    def _read(self, line: str) -> list[str]:
        delimiter = self.dialect.delimiter
        skips = self.dialect.skipinitialspace
        quote = self._quote
        escape = self._escape
        fields: list[str] = []
        field = ""
        state = _START
        while True:
            for letter in line:
                if state == _QUOTED:
                    if letter == escape:
                        state = _ESCAPED_QUOTED
                    elif letter == quote:
                        state = _AFTER_QUOTE if self.dialect.doublequote else _FIELD
                    else:
                        field += letter
                elif state == _ESCAPED_QUOTED:
                    field += letter
                    state = _QUOTED
                elif state == _ESCAPED:
                    field += letter
                    state = _ESCAPED_BREAK if letter in "\r\n" else _FIELD
                elif letter in "\r\n":
                    if state not in (_START, _BREAK):
                        fields.append(_checked(field))
                    state = _BREAK
                elif state == _BREAK:
                    raise Error("new-line character seen in unquoted field - "
                                "do you need to open the file with newline=''?")
                elif letter == quote and state in (_START, _FIRST, _AFTER_QUOTE):
                    if state == _AFTER_QUOTE:
                        field += letter
                    state = _QUOTED
                elif letter == escape and state != _AFTER_QUOTE:
                    state = _ESCAPED
                elif letter == " " and skips and state in (_START, _FIRST):
                    state = _FIRST
                elif letter == delimiter:
                    fields.append(_checked(field))
                    field = ""
                    state = _FIRST
                elif state == _AFTER_QUOTE and self.dialect.strict:
                    raise Error(f"'{delimiter}' expected after '{quote}'")
                else:
                    field += letter
                    if state != _ESCAPED_BREAK:
                        state = _FIELD
            if state in (_START, _BREAK):
                return fields
            if state in (_FIRST, _FIELD, _AFTER_QUOTE):
                fields.append(_checked(field))
                return fields
            if state in (_ESCAPED, _ESCAPED_QUOTED):
                field += "\n"
                state = _FIELD if state == _ESCAPED else _QUOTED
            # The row goes on in the next line.
            more = next(self._lines, None)
            if more is None:
                if self.dialect.strict:
                    raise Error("unexpected end of data")
                fields.append(_checked(field))
                return fields
            self.line_num += 1
            line = more

def _checked(field: str) -> str:
    if len(field) > _field_limit:
        raise Error(f"field larger than field limit ({_field_limit})")
    return field

class _Writer:
    __module__ = "_csv"

    def __init__(self, file: TextIOBase, dialect: _Dialect) -> None:
        self.dialect = dialect
        self._file = file
        self._quote = dialect.quotechar or ""
        self._escape = dialect.escapechar or ""
        self._marks = dialect.delimiter + self._quote + self._escape + "\r\n" + dialect.lineterminator

    def writerow[T](self, row: Iterable[T]) -> int:
        return self._write_all([row])

    def _write[V](self, row: dict[str, V], names: list[str], other: str | None) -> int:
        return self._file.write(self._entry(row, names, other))

    def writerows(self, rows: Iterable[tuple[()]]) -> None:
        for _ in rows:
            self._file.write(self._joined([], False))

    def writerows[R](self, rows: Iterable[R]) -> None:
        self._write_all(rows)

    # Rows can have different types, like a line of names above numbers. Gives the length of the last one.
    def _write_all[R](self, rows: Iterable[R]) -> int:
        length = 0
        for row in rows:
            fields: list[str] = []
            is_bare = False
            for item in row:
                is_bare = self._is_bare(item)
                fields.append(self._text_of(item))
            length = self._file.write(self._joined(fields, is_bare))
        return length

    def _entry[V](self, row: dict[str, V], names: list[str], other: str | None) -> str:
        fields: list[str] = []
        is_bare = False
        for name in names:
            if name in row:
                is_bare = self._is_bare(row[name])
                fields.append(self._text_of(row[name]))
            else:
                is_bare = self._is_bare(other)
                fields.append(self._text_of(other))
        return self._joined(fields, is_bare)

    def _joined(self, fields: list[str], is_bare: bool) -> str:
        line = self.dialect.delimiter.join(fields)
        if fields and not line:
            if is_bare:
                raise Error("single empty field record must be quoted")
            line = self._quote * 2
        return line + self.dialect.lineterminator

    # Whether nothing can be written instead of an item without a text.
    def _is_bare[T](self, item: T) -> bool:
        quoting = self.dialect.quoting
        return quoting == QUOTE_NONE or item is None and quoting in (QUOTE_STRINGS, QUOTE_NOTNULL)

    def _text_of[T](self, item: T) -> str:
        quoting = self.dialect.quoting
        if item is None:
            return self._field("", quoting in (QUOTE_ALL, QUOTE_NONNUMERIC), self._is_bare(item))
        if isinstance(item, str):
            return self._field(item, quoting not in (QUOTE_MINIMAL, QUOTE_NONE), quoting == QUOTE_NONE)
        is_number = isinstance(item, (int, float))
        is_quoted = quoting in (QUOTE_ALL, QUOTE_NOTNULL) or quoting == QUOTE_NONNUMERIC and not is_number
        return self._field(str(item), is_quoted, quoting == QUOTE_NONE)

    # A field as it is written. A bare one can't have quotes.
    def _field(self, text: str, is_quoted: bool, is_bare: bool) -> str:
        if not text and self.dialect.delimiter == " " and self.dialect.skipinitialspace:
            if is_bare:
                raise Error("empty field must be quoted if delimiter is a space and skipinitialspace is true")
            is_quoted = True
        for mark in self._marks:
            if mark in text:
                return self._escaped(text, is_quoted, is_bare)
        return self._quote + text + self._quote if is_quoted else text

    def _escaped(self, text: str, is_quoted: bool, is_bare: bool) -> str:
        out: list[str] = []
        for letter in text:
            if letter in self._marks:
                if letter == self._quote and self.dialect.doublequote and not is_bare:
                    out.append(letter)
                    is_quoted = True
                elif is_bare or letter == self._quote or letter == self._escape:
                    if not self._escape:
                        raise Error("need to escape, but no escapechar set")
                    out.append(self._escape)
                else:
                    is_quoted = True
            out.append(letter)
        text = "".join(out)
        return self._quote + text + self._quote if is_quoted else text

class DictReader:
    def __init__(self, _reader: _Reader, names: list[str] | None, restval: str | None,
                 dialect: str | Dialect | type[Dialect] | _Dialect) -> None:
        self._names = names
        self.restval = restval
        self.reader = _reader
        self.dialect = dialect
        self.line_num = 0

    def __iter__(self) -> DictReader:
        return self

    @property
    def fieldnames(self) -> list[str] | None:
        if self._names is None:
            self._names = next(self.reader, None)
        self.line_num = self.reader.line_num
        return self._names

    @fieldnames.setter
    def fieldnames(self, value: list[str] | None) -> None:
        self._names = value

    def __next__(self) -> dict[str, str]:
        names = self.fieldnames
        row = next(self.reader)
        while not row:
            row = next(self.reader)
        self.line_num = self.reader.line_num
        names = names or []
        RefuseLater(len(row) <= len(names), "a row with more fields than names: in Python, the rest is a list")
        found = dict(zip(names, row))
        for name in names[len(row):]:
            RefuseLater(self.restval is not None, "a row with fewer fields than names: in Python, the others are None")
            found[name] = self.restval or ""
        return found

def DictReader(f: TextIOBase, fieldnames: Iterable[str] | None = None, *, restval: str | None = None,
               dialect: str | Dialect | type[Dialect] | _Dialect = "excel", delimiter: str = _USUAL,
           quotechar: str | None = _USUAL, escapechar: str | None = _USUAL, doublequote: int = _USUAL_NUMBER,
           skipinitialspace: int = _USUAL_NUMBER, lineterminator: str = _USUAL, quoting: int = _USUAL_NUMBER,
           strict: int = _USUAL_NUMBER) -> DictReader:
    names = None if fieldnames is None else _listed(fieldnames)
    return DictReader(_Reader(_LinesOfFile(f), _made(dialect, delimiter, quotechar, escapechar, doublequote,
                                                     skipinitialspace, lineterminator, quoting, strict)),
                      names, restval, dialect)

def DictReader(f: Iterable[str], fieldnames: Iterable[str] | None = None, *, restval: str | None = None,
               dialect: str | Dialect | type[Dialect] | _Dialect = "excel", delimiter: str = _USUAL,
           quotechar: str | None = _USUAL, escapechar: str | None = _USUAL, doublequote: int = _USUAL_NUMBER,
           skipinitialspace: int = _USUAL_NUMBER, lineterminator: str = _USUAL, quoting: int = _USUAL_NUMBER,
           strict: int = _USUAL_NUMBER) -> DictReader:
    names = None if fieldnames is None else _listed(fieldnames)
    return DictReader(_Reader(_Lines(_listed(f)), _made(dialect, delimiter, quotechar, escapechar, doublequote,
                                                     skipinitialspace, lineterminator, quoting, strict)),
                      names, restval, dialect)

class DictWriter:
    def __init__(self, f: TextIOBase, fieldnames: Iterable[str], restval: str | None = "", extrasaction: str = "raise",
                 dialect: str | Dialect | type[Dialect] | _Dialect = "excel", *, delimiter: str = _USUAL,
           quotechar: str | None = _USUAL, escapechar: str | None = _USUAL, doublequote: int = _USUAL_NUMBER,
           skipinitialspace: int = _USUAL_NUMBER, lineterminator: str = _USUAL, quoting: int = _USUAL_NUMBER,
           strict: int = _USUAL_NUMBER) -> None:
        self.fieldnames = _listed(fieldnames)
        self.restval = restval
        self.extrasaction = extrasaction.lower()
        if self.extrasaction not in ("raise", "ignore"):
            raise ValueError(f"extrasaction ({self.extrasaction}) must be 'raise' or 'ignore'")
        self.writer = _Writer(f, _made(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace,
                                       lineterminator, quoting, strict))

    def writeheader(self) -> int:
        return self.writer.writerow(self.fieldnames)

    def writerow[V](self, rowdict: dict[str, V]) -> int:
        if self.extrasaction == "raise":
            wrong = [name for name in rowdict if name not in self.fieldnames]
            if wrong:
                raise ValueError("dict contains fields not in fieldnames: " + ", ".join([repr(name) for name in wrong]))
        return self.writer._write(rowdict, self.fieldnames, self.restval)

    def writerows[V](self, rowdicts: Iterable[dict[str, V]]) -> None:
        for row in rowdicts:
            self.writerow(row)

class Sniffer:
    def __init__(self) -> None:
        self.preferred = [",", "\t", ";", " ", ":"]

    # In Python, this gives a class. It has the same attributes.
    def sniff(self, sample: str, delimiters: str | None = None) -> _Dialect:
        sample = sample.replace("\r\n", "\n").replace("\r", "\n")
        found = _sniffed_quotes(sample, delimiters)
        if not found._delimiter:
            found._delimiter, found._skipinitialspace = self._by_counts(sample.split("\n"), delimiters)
        if not found._delimiter:
            raise Error("Could not determine delimiter")
        return found

    # A delimiter is about as often in each line.
    def _by_counts(self, lines: list[str], delimiters: str | None) -> tuple[str, bool]:
        lines = [line for line in lines if line]
        # For each letter: in how many lines it is so many times.
        lines_with: dict[str, dict[int, int]] = {}
        expected: dict[str, tuple[int, int]] = {}
        fitting: dict[str, tuple[int, int]] = {}
        for start in range(0, len(lines), 10):
            for line in lines[start:start + 10]:
                for letter, count in Counter(line).items():
                    if letter.isascii():
                        counts = lines_with.setdefault(letter, {})
                        counts[count] = counts.get(count, 0) + 1
            total = min(start + 10, len(lines))
            for letter, counts in lines_with.items():
                all_counts = list(counts.items())
                without = total - sum(counts.values())
                if without:
                    all_counts.append((0, without))
                count, often = all_counts[0]
                for other, times in all_counts:
                    if times > often:
                        count, often = other, times
                expected[letter] = (count, 2 * often - total)
            consistency = 1.0
            while not fitting and consistency >= 0.9:
                for letter, (count, often) in expected.items():
                    if count > 0 and often > 0 and often / total >= consistency:
                        if delimiters is None or letter in delimiters:
                            fitting[letter] = (count, often)
                consistency -= 0.01
            if len(fitting) == 1:
                break
        if not fitting:
            return "", False
        best = max([(count, letter) for letter, count in fitting.items()])[1]
        if len(fitting) > 1:
            for letter in self.preferred:
                if letter in fitting:
                    best = letter
                    break
        return best, lines[0].count(best) == lines[0].count(best + " ")

    def has_header(self, sample: str) -> bool:
        *lines, last = sample.split("\n")
        rows = reader([line + "\n" for line in lines] + ([last] if last else []), self.sniff(sample))
        header = next(rows)
        # What all fields of a column have in common: their length, or -1 for numbers.
        kinds: dict[int, int | None] = {column: None for column in range(len(header))}
        for checked, row in enumerate(rows):
            if checked > 20:
                break
            if len(row) != len(header):
                continue
            for column in list(kinds):
                kind = -1 if _is_number(row[column]) else len(row[column])
                known = kinds[column]
                if known is None:
                    kinds[column] = kind
                elif known != kind:
                    del kinds[column]
        votes = 0
        for column, kind in kinds.items():
            if kind is None or kind == -1:
                # `None` can't be called in Python, which counts like a text that is no number.
                votes += -1 if kind == -1 and _is_number(header[column]) else 1
            else:
                votes += 1 if len(header[column]) != kind else -1
        return votes > 0

# Whether `complex` could read a text.
def _is_number(text: str) -> bool:
    text = text.strip()
    if text.startswith("(") and text.endswith(")"):
        text = text[1:-1].strip()
    whole = r"\d+(?:_\d+)*"
    number = rf"(?:(?:{whole}\.?(?:{whole})?|\.{whole})(?:e[+-]?{whole})?|inf(?:inity)?|nan)"
    return re.fullmatch(rf"[+-]?{number}(?:[+-]{number}?j)?|[+-]?{number}?j", text, re.IGNORECASE) is not None

# What the fields in quotes say about the dialect.
def _sniffed_quotes(sample: str, delimiters: str | None) -> _Dialect:
    result = _Dialect()
    result._delimiter, result._doublequote = "", False
    before, after = r"(?P<delimiter>[^\w\n\"'])(?P<space> ?)", r"(?P=delimiter)"
    # The end of a field is the first quote that isn't doubled.
    field = r"(?P<quote>[\"'])(?:(?P=quote){2}|(?!(?P=quote)).)*+(?P=quote)"
    quotes: dict[str, int] = {}
    found: dict[str, int] = {}
    spaces = 0
    for pattern in (before + field + after, r"(?:^|\n)" + field + before, before + field + r"(?:$|\n)",
                    r"(?:^|\n)" + field + r"(?:$|\n)"):
        for match in re.finditer(pattern, sample, re.DOTALL | re.MULTILINE):
            quote: str = match["quote"]
            quotes[quote] = quotes.get(quote, 0) + 1
            if "delimiter" in match.re.groupindex:
                delimiter: str = match["delimiter"]
                if delimiters is None or delimiter in delimiters:
                    found[delimiter] = found.get(delimiter, 0) + 1
                space: str = match["space"]
                spaces += len(space)
        if quotes:
            break
    if not quotes:
        return result
    quote = _most(quotes)
    result._quotechar = quote
    if found:
        delimiter = _most(found)
        result._delimiter = delimiter
        result._skipinitialspace = found[delimiter] == spaces
        blanks = " *+" if delimiter != " " else ""
        delimiter = re.escape(delimiter)
        whole = rf"(?:(?<={delimiter})|^){blanks}{quote}((?:{quote}{quote}|[^{quote}]++)*+){quote}(?:{delimiter}|$)"
        for match in re.finditer(whole, sample, re.MULTILINE):
            body: str = match[1]
            if quote * 2 in body:
                result._doublequote = True
                break
    return result

# The first of the keys that has the highest value.
def _most(counts: dict[str, int]) -> str:
    best = next(iter(counts))
    for key, count in counts.items():
        if count > counts[best]:
            best = key
    return best
