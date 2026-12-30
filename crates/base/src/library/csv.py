# Later: Dialect Sniffer excel excel_tab field_size_limit get_dialect list_dialects register_dialect unix_dialect unregister_dialect DictReader.restkey DictWriter.fieldnames DictReader(restkey)
# Tables as text: a line for each row, and commas between the fields.
from io import TextIOBase
from typing import Iterable
def RefuseLater(allowed: bool, text: str) -> None: ...

QUOTE_MINIMAL = 0
QUOTE_ALL = 1
QUOTE_NONNUMERIC = 2
QUOTE_NONE = 3
QUOTE_STRINGS = 4
QUOTE_NOTNULL = 5

# Stand for what the dialect says.
_USUAL = "as in the dialect"
_USUAL_QUOTING = 1 << 40

class Error(Exception):
    __module__ = "_csv"

class _Dialect:
    __module__ = "_csv"

    def __init__(self, name: str, delimiter: str, quotechar: str | None, escapechar: str | None, doublequote: bool,
                 skipinitialspace: bool, lineterminator: str, quoting: int, strict: bool) -> None:
        if name not in (_USUAL, "excel", "excel-tab", "unix"):
            raise Error("unknown dialect")
        if delimiter == _USUAL:
            delimiter = "\t" if name == "excel-tab" else ","
        if lineterminator == _USUAL:
            lineterminator = "\n" if name == "unix" else "\r\n"
        if quoting == _USUAL_QUOTING:
            quoting = QUOTE_NONE if name == _USUAL and quotechar is None else int(name == "unix")
        options = [("delimiter", delimiter)]
        for option, value in (("escapechar", escapechar), ("quotechar", quotechar)):
            if value is not None:
                options.append((option, value))
        for option, value in options:
            if len(value) != 1:
                what = "" if option == "delimiter" else " or None"
                raise TypeError(f'"{option}" must be a unicode character{what}, not a string of length {len(value)}')
        if not 0 <= quoting <= 5:
            raise TypeError('bad "quoting" value')
        if quotechar is None and quoting != QUOTE_NONE:
            raise TypeError("quotechar must be set if quoting enabled")
        for option, value in options:
            if value in "\r\n" or value == " " and skipinitialspace and option != "delimiter":
                raise ValueError(f"bad {option} value")
        for at, (option, value) in enumerate(options):
            for other, same in options[at + 1:]:
                if value == same:
                    raise ValueError(f"bad {option} or {other} value")
        for option, value in options:
            if value in lineterminator:
                raise ValueError(f"bad {option} or lineterminator value")
        self.delimiter = delimiter
        self.quotechar = quotechar
        self.escapechar = escapechar
        self.doublequote = doublequote
        self.skipinitialspace = skipinitialspace
        self.lineterminator = lineterminator
        self.quoting = quoting
        self.strict = strict

def reader(csvfile: TextIOBase, dialect: str = _USUAL, *, delimiter: str = _USUAL, quotechar: str | None = '"',
           escapechar: str | None = None, doublequote: bool = True, skipinitialspace: bool = False,
           lineterminator: str = _USUAL, quoting: int = _USUAL_QUOTING, strict: bool = False) -> _Reader:
    return _Reader(_LinesOfFile(csvfile), _Dialect(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace,
                                     lineterminator, quoting, strict))

def reader(csvfile: Iterable[str], dialect: str = _USUAL, *, delimiter: str = _USUAL, quotechar: str | None = '"',
           escapechar: str | None = None, doublequote: bool = True, skipinitialspace: bool = False,
           lineterminator: str = _USUAL, quoting: int = _USUAL_QUOTING, strict: bool = False) -> _Reader:
    return _Reader(_Lines(list(csvfile)), _Dialect(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace,
                                     lineterminator, quoting, strict))

def writer(csvfile: TextIOBase, dialect: str = _USUAL, *, delimiter: str = _USUAL, quotechar: str | None = '"',
           escapechar: str | None = None, doublequote: bool = True, skipinitialspace: bool = False,
           lineterminator: str = _USUAL, quoting: int = _USUAL_QUOTING, strict: bool = False) -> _Writer:
    return _Writer(csvfile, _Dialect(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace,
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
                or len(text) > 131072 or self.dialect.skipinitialspace):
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
    if len(field) > 131072:
        raise Error("field larger than field limit (131072)")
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
    def __init__(self, _reader: _Reader, names: list[str] | None, restval: str | None, dialect: str) -> None:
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

def DictReader(f: TextIOBase, fieldnames: list[str] | None = None, *, restval: str | None = None,
               dialect: str = "excel", delimiter: str = _USUAL, quotechar: str | None = '"',
               escapechar: str | None = None, doublequote: bool = True, skipinitialspace: bool = False,
               lineterminator: str = _USUAL, quoting: int = _USUAL_QUOTING, strict: bool = False) -> DictReader:
    of = _Dialect(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace, lineterminator, quoting, strict)
    return DictReader(_Reader(_LinesOfFile(f), of), fieldnames, restval, dialect)

def DictReader(f: Iterable[str], fieldnames: list[str] | None = None, *, restval: str | None = None,
               dialect: str = "excel", delimiter: str = _USUAL, quotechar: str | None = '"',
               escapechar: str | None = None, doublequote: bool = True, skipinitialspace: bool = False,
               lineterminator: str = _USUAL, quoting: int = _USUAL_QUOTING, strict: bool = False) -> DictReader:
    of = _Dialect(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace, lineterminator, quoting, strict)
    return DictReader(_Reader(_Lines(list(f)), of), fieldnames, restval, dialect)

class DictWriter:
    def __init__(self, f: TextIOBase, fieldnames: Iterable[str], restval: str | None = "", extrasaction: str = "raise",
                 dialect: str = "excel", *, delimiter: str = _USUAL, quotechar: str | None = '"',
                 escapechar: str | None = None, doublequote: bool = True, skipinitialspace: bool = False,
                 lineterminator: str = _USUAL, quoting: int = _USUAL_QUOTING, strict: bool = False) -> None:
        self._names = list(fieldnames)
        self.restval = restval
        self.extrasaction = extrasaction.lower()
        if self.extrasaction not in ("raise", "ignore"):
            raise ValueError(f"extrasaction ({self.extrasaction}) must be 'raise' or 'ignore'")
        self.writer = writer(f, dialect, delimiter=delimiter, quotechar=quotechar, escapechar=escapechar,
                             doublequote=doublequote, skipinitialspace=skipinitialspace, lineterminator=lineterminator,
                             quoting=quoting, strict=strict)

    def writeheader(self) -> int:
        return self.writer.writerow(self._names)

    def writerow[V](self, rowdict: dict[str, V]) -> int:
        if self.extrasaction == "raise":
            wrong = [name for name in rowdict if name not in self._names]
            if wrong:
                raise ValueError("dict contains fields not in fieldnames: " + ", ".join([repr(name) for name in wrong]))
        return self.writer._write(rowdict, self._names, self.restval)

    def writerows[V](self, rowdicts: Iterable[dict[str, V]]) -> None:
        for row in rowdicts:
            self.writerow(row)
