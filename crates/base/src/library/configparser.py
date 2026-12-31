# Later: ConverterMapping UNNAMED_SECTION RawConfigParser.converters ConfigParser(allow_unnamed_section) ConfigParser(converters) ConfigParser(dict_type) RawConfigParser(allow_unnamed_section) RawConfigParser(converters) RawConfigParser(dict_type) pop(default)
# Files with `[sections]` and `key = value`.
from io import TextIOBase, TextIOWrapper, open
from typing import Callable, Iterable, Iterator, Literal, Mapping, Protocol, Sequence

def RefuseLater(allowed: bool, text: str) -> None: ...

DEFAULTSECT = "DEFAULT"
MAX_INTERPOLATION_DEPTH = 10

class Error(Exception):
    def __init__(self, msg: str = "") -> None:
        self.message = msg
        super().__init__(msg)

    def __str__(self) -> str:
        return self.message

    def __repr__(self) -> str:
        return self.message

class NoSectionError(Error):
    def __init__(self, section: str) -> None:
        super().__init__(f"No section: {section!r}")
        self.section = section
        self.args = (section,)

class DuplicateSectionError(Error):
    def __init__(self, section: str, source: str | None = None, lineno: int | None = None) -> None:
        text = f"{section!r} already exists"
        if source is None:
            text = "Section " + text
        else:
            line = "" if lineno is None else f" [line {lineno:2d}]"
            text = f"While reading from {source!r}{line}: section {text}"
        super().__init__(text)
        self.section, self.source, self.lineno = section, source, lineno
        self.args = (section, source, lineno)

class DuplicateOptionError(Error):
    def __init__(self, section: str, option: str, source: str | None = None, lineno: int | None = None) -> None:
        text = f"{option!r} in section {section!r} already exists"
        if source is None:
            text = "Option " + text
        else:
            line = "" if lineno is None else f" [line {lineno:2d}]"
            text = f"While reading from {source!r}{line}: option {text}"
        super().__init__(text)
        self.section, self.option, self.source, self.lineno = section, option, source, lineno
        self.args = (section, option, source, lineno)

class NoOptionError(Error):
    def __init__(self, option: str, section: str) -> None:
        super().__init__(f"No option {option!r} in section: {section!r}")
        self.option, self.section = option, section
        self.args = (option, section)

class InterpolationError(Error):
    def __init__(self, option: str, section: str, msg: str) -> None:
        super().__init__(msg)
        self.option, self.section = option, section
        self.args: tuple[str, ...] = (option, section, msg)

class InterpolationMissingOptionError(InterpolationError):
    def __init__(self, option: str, section: str, rawval: str, reference: str) -> None:
        super().__init__(option, section, (
            f"Bad value substitution: option {option!r} in section {section!r} contains an interpolation key "
            f"{reference!r} which is not a valid option name. Raw value: {rawval!r}"
        ))
        self.reference = reference
        self.args = (option, section, rawval, reference)

class InterpolationSyntaxError(InterpolationError): pass

class InterpolationDepthError(InterpolationError):
    def __init__(self, option: str, section: str, rawval: str) -> None:
        super().__init__(option, section, (
            f"Recursion limit exceeded in value substitution: option {option!r} in section {section!r} contains an "
            f"interpolation key which cannot be substituted in {MAX_INTERPOLATION_DEPTH} steps. Raw value: {rawval!r}"
        ))
        self.args = (option, section, rawval)

class ParsingError(Error):
    def __init__(self, source: str) -> None:
        super().__init__(f"Source contains parsing errors: {source!r}")
        self.source = source
        self.errors: list[tuple[int, str]] = []
        self.args: tuple[str | int, ...] = (source,)

    def append(self, lineno: int, line: str) -> None:
        self.errors.append((lineno, line))
        self.message += f"\n\t[line {lineno:2d}]: {line}"

class MissingSectionHeaderError(ParsingError):
    def __init__(self, filename: str, lineno: int, line: str) -> None:
        super().__init__(filename)
        self.message = f"File contains no section headers.\nfile: {filename!r}, line: {lineno}\n{line!r}"
        self.lineno, self.line = lineno, line
        self.args = (filename, lineno, line)

class MultilineContinuationError(ParsingError):
    def __init__(self, filename: str, lineno: int, line: str) -> None:
        super().__init__(filename)
        self.message = ("Key without value continued with an indented line.\n"
                        f"file: {filename!r}, line: {lineno}\n{line!r}")
        self.lineno, self.line = lineno, line
        self.args = (filename, lineno, line)

class UnnamedSectionDisabledError(Error):
    def __init__(self) -> None:
        super().__init__("Support for UNNAMED_SECTION is disabled.")

class InvalidWriteError(Error): pass

class Interpolation:
    def before_get(self, parser: RawConfigParser, section: str, option: str, value: str,
                   defaults: Mapping[str, str | None]) -> str:
        return value

    def before_set(self, parser: RawConfigParser, section: str, option: str, value: str) -> str:
        return value

    def before_read(self, parser: RawConfigParser, section: str, option: str, value: str) -> str:
        return value

    def before_write(self, parser: RawConfigParser, section: str, option: str, value: str) -> str:
        return value

# The name between `(` or `{` and the end of such a place, and where it ends, or -1.
def _name_at(text: str, start: int, end: str) -> tuple[str, int]:
    stop = text.find(end[0], start)
    if stop <= start or not text.startswith(end, stop):
        return "", -1
    return text[start:stop], stop + len(end)

# Where a value has a sign that doesn't start something, or -1.
def _wrong_sign(value: str, sign: str, start: str, end: str) -> int:
    rest = value.replace(sign + sign, "")
    kept = ""
    at = 0
    while at < len(rest):
        if rest.startswith(sign + start, at):
            _, stop = _name_at(rest, at + 2, end)
            if stop > 0:
                at = stop
                continue
        kept += rest[at]
        at += 1
    return kept.find(sign)

class BasicInterpolation(Interpolation):
    def before_get(self, parser: RawConfigParser, section: str, option: str, value: str,
                   defaults: Mapping[str, str | None]) -> str:
        return self._filled(parser, option, value, section, dict(defaults), 1)

    def before_set(self, parser: RawConfigParser, section: str, option: str, value: str) -> str:
        wrong = _wrong_sign(value, "%", "(", ")s")
        if wrong >= 0:
            raise ValueError(f"invalid interpolation syntax in {value!r} at position {wrong}")
        return value

    def _filled(self, parser: RawConfigParser, option: str, rest: str, section: str, known: dict[str, str | None],
                depth: int) -> str:
        if depth > MAX_INTERPOLATION_DEPTH:
            raise InterpolationDepthError(option, section, parser._raw(section, option, rest))
        parts: list[str] = []
        while rest:
            at = rest.find("%")
            if at < 0:
                parts.append(rest)
                break
            parts.append(rest[:at])
            rest = rest[at:]
            if rest.startswith("%%"):
                parts.append("%")
                rest = rest[2:]
            elif rest.startswith("%("):
                name, stop = _name_at(rest, 2, ")s")
                if stop < 0:
                    raise InterpolationSyntaxError(option, section, f"bad interpolation variable reference {rest!r}")
                name = parser.optionxform(name)
                rest = rest[stop:]
                if name not in known:
                    raise InterpolationMissingOptionError(option, section, parser._raw(section, option, rest), name)
                value = known[name]
                RefuseLater(value is not None, "a `%(name)s` for an option without a value is not supported yet")
                value = value or ""
                parts.append(self._filled(parser, option, value, section, known, depth + 1) if "%" in value else value)
            else:
                raise InterpolationSyntaxError(option, section, f"'%' must be followed by '%' or '(', found: {rest!r}")
        return "".join(parts)

class ExtendedInterpolation(Interpolation):
    def before_get(self, parser: RawConfigParser, section: str, option: str, value: str,
                   defaults: Mapping[str, str | None]) -> str:
        return self._filled(parser, option, value, section, dict(defaults), 1)

    def before_set(self, parser: RawConfigParser, section: str, option: str, value: str) -> str:
        wrong = _wrong_sign(value, "$", "{", "}")
        if wrong >= 0:
            raise ValueError(f"invalid interpolation syntax in {value!r} at position {wrong}")
        return value

    def _filled(self, parser: RawConfigParser, option: str, rest: str, section: str, known: dict[str, str | None],
                depth: int) -> str:
        whole = parser._raw(section, option, rest)
        if depth > MAX_INTERPOLATION_DEPTH:
            raise InterpolationDepthError(option, section, whole)
        parts: list[str] = []
        while rest:
            at = rest.find("$")
            if at < 0:
                parts.append(rest)
                break
            parts.append(rest[:at])
            rest = rest[at:]
            if rest.startswith("$$"):
                parts.append("$")
                rest = rest[2:]
            elif rest.startswith("${"):
                name, stop = _name_at(rest, 2, "}")
                if stop < 0:
                    raise InterpolationSyntaxError(option, section, f"bad interpolation variable reference {rest!r}")
                path = name.split(":")
                rest = rest[stop:]
                place, wanted, there = section, option, known
                if len(path) == 1:
                    wanted = parser.optionxform(path[0])
                elif len(path) == 2:
                    place, wanted = path[0], parser.optionxform(path[1])
                    if place not in parser:
                        raise InterpolationMissingOptionError(option, section, whole, name)
                    there = parser._known_in(place)
                else:
                    raise InterpolationSyntaxError(option, section, f"More than one ':' found: {rest!r}")
                if wanted not in there:
                    raise InterpolationMissingOptionError(option, section, whole, name)
                value = there[wanted]
                if value is None:
                    continue
                if "$" in value:
                    value = self._filled(parser, wanted, value, place, parser._known_in(place), depth + 1)
                parts.append(value)
            else:
                raise InterpolationSyntaxError(option, section, f"'$' must be followed by '$' or '{{', found: {rest!r}")
        return "".join(parts)

class _Path(Protocol):
    def __fspath__(self) -> str: ...

# What `keys()` and the like return.
class _View[T]:
    def __init__(self, _items: list[T]) -> None:
        self._items = _items

    def __iter__(self) -> Iterator[T]:
        return iter(self._items)

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, item: T) -> bool:
        return item in self._items

def _lower(optionstr: str) -> str:
    return optionstr.lower()

def _known(value: str | None) -> str:
    RefuseLater(value is not None, "asking for an option without a value is not supported yet")
    return value or ""

# Values that the parser still reads.
class _Lines:
    def __init__(self, options: dict[str, str | None], section: str, name: str, first: str) -> None:
        self.options, self.section, self.name = options, section, name
        self.lines = [first]

class RawConfigParser:
    BOOLEAN_STATES: dict[str, bool] = {
        "1": True, "yes": True, "true": True, "on": True, "0": False, "no": False, "false": False, "off": False
    }

    def __init__(
        self, defaults: Mapping[str, str | None] | None = None, *, allow_no_value: bool = False,
        delimiters: Sequence[str] = ("=", ":"), comment_prefixes: Sequence[str] = ("#", ";"),
        inline_comment_prefixes: Sequence[str] | None = None, strict: bool = True, empty_lines_in_values: bool = True,
        default_section: str = DEFAULTSECT, interpolation: Interpolation | None = Interpolation(),
    ) -> None:
        self.optionxform: Callable[[str], str] = _lower
        self.default_section = default_section
        self._sections: dict[str, dict[str, str | None]] = {}
        self._defaults: dict[str, str | None] = {}
        self._interpolation = Interpolation() if interpolation is None else interpolation
        self._delimiters = list(delimiters)
        self._comments = list(comment_prefixes)
        self._inline = list(inline_comment_prefixes or ())
        self._has_empty = allow_no_value
        self._is_strict = strict
        self._has_blanks = empty_lines_in_values
        if defaults:
            for name, value in defaults.items():
                key = self.optionxform(name)
                if value is not None:
                    value = self._interpolation.before_set(self, default_section, key, value)
                self._defaults[key] = value

    def defaults(self) -> dict[str, str | None]:
        return self._defaults

    def sections(self) -> list[str]:
        return list(self._sections)

    def add_section(self, section: str) -> None:
        if section == self.default_section:
            raise ValueError(f"Invalid section name: {section!r}")
        if section in self._sections:
            raise DuplicateSectionError(section)
        self._sections[section] = {}

    def has_section(self, section: str) -> bool:
        return section in self._sections

    def options(self, section: str) -> list[str]:
        if section not in self._sections:
            raise NoSectionError(section)
        return list(self._sections[section] | self._defaults)

    def _own_names(self, section: str) -> list[str]:
        if section not in self._sections:
            raise NoSectionError(section)
        return list(self._sections[section])

    # The options of a section on top of the usual ones.
    def _known_in(self, section: str) -> dict[str, str | None]:
        own = self._sections.get(section)
        if own is None:
            if section != self.default_section:
                raise NoSectionError(section)
            return self._defaults.copy()
        return self._defaults | own

    def _with(self, section: str, vars: Mapping[str, str] | None) -> dict[str, str | None]:
        known = self._known_in(section)
        if vars is not None:
            for name, value in vars.items():
                known[self.optionxform(name)] = value
        return known

    def _raw(self, section: str, option: str, rest: str) -> str:
        found = self._known_in(section).get(self.optionxform(option)) if section in self else rest
        return rest if found is None else found

    # ---- Reading ----

    def read(self, filenames: str | _Path | list[str] | list[_Path] | tuple[str, ...],
             encoding: str | None = None) -> list[str]:
        names: list[str] = []
        if isinstance(filenames, (list, tuple)):
            for name in filenames:
                names.append(name if isinstance(name, str) else name.__fspath__())
        else:
            names.append(filenames if isinstance(filenames, str) else filenames.__fspath__())
        found: list[str] = []
        for name in names:
            try:
                with open(name, encoding=encoding) as file:
                    self._read(file, name)
            except OSError:
                continue
            found.append(name)
        return found

    def read_file(self, f: Iterable[str], source: str | None = None) -> None:
        self._read(f, "<???>" if source is None else source)

    def read_file(self, f: TextIOBase, source: str | None = None) -> None:
        self._read(f, source or (f.name if isinstance(f, TextIOWrapper) else "<???>"))

    def read_string(self, string: str, source: str = "<string>") -> None:
        self._read(string.splitlines(True) if "\r" not in string else _lines_of(string), source)

    def read_dict[T](self, dictionary: Mapping[str, Mapping[str, T]], source: str = "<dict>") -> None:
        seen: set[tuple[str, str]] = set()
        sections: set[str] = set()
        for section, options in dictionary.items():
            if section not in self._sections and section != self.default_section:
                self.add_section(section)
            elif self._is_strict and section in sections:
                raise DuplicateSectionError(section)
            sections.add(section)
            for name, value in options.items():
                key = self.optionxform(name)
                if self._is_strict and (section, key) in seen:
                    raise DuplicateOptionError(section, key, source)
                seen.add((section, key))
                self.set(section, key, None if value is None else str(value))

    # The line up to a comment, and whether there is one.
    def _without_comment(self, line: str) -> tuple[str, bool]:
        text = line.strip()
        for prefix in self._comments:
            if text.startswith(prefix):
                return "", True
        first = len(line)
        for prefix in self._inline:
            at = line.find(prefix)
            while at > 0 and not line[at - 1].isspace():
                at = line.find(prefix, at + 1)
            if at >= 0:
                first = min(first, at)
        if first == len(line):
            return text, False
        return line[:first].strip(), True

    # The name of an option, and its value if it has one.
    def _split(self, text: str) -> tuple[str, str | None]:
        first, size = -1, 0
        for sign in self._delimiters:
            at = text.find(sign)
            if at >= 0 and (first < 0 or at < first):
                first, size = at, len(sign)
        if first < 0:
            return text, None
        return text[:first].rstrip(), text[first + size:].strip()

    # What was read before a problem stays.
    def _read(self, lines: Iterable[str], source: str) -> None:
        values: list[_Lines] = []
        try:
            self._read_into(values, lines, source)
        finally:
            for part in values:
                text = "\n".join(part.lines).rstrip()
                part.options[part.name] = self._interpolation.before_read(self, part.section, part.name, text)

    def _read_into(self, values: list[_Lines], lines: Iterable[str], source: str) -> None:
        sections: set[str] = set()
        seen: set[tuple[str, str]] = set()
        options: dict[str, str | None] = {}
        section, option = "", ""
        has_section = False
        open_value: _Lines | None = None
        depth = 0
        wrong: ParsingError | None = None
        number = 0
        for line in lines:
            number += 1
            text, has_comment = self._without_comment(line)
            if not text:
                if not self._has_blanks:
                    depth = 1 << 60
                elif not has_comment and option and open_value is not None:
                    open_value.lines.append("")
                continue
            own = len(line) - len(line.lstrip())
            if has_section and option and own > depth:
                if open_value is None:
                    raise MultilineContinuationError(source, number, line)
                open_value.lines.append(text)
                continue
            depth = own
            if text[0] == "[" and text.rfind("]") > 1:
                section = text[1:text.rfind("]")]
                if section in self._sections:
                    if self._is_strict and section in sections:
                        raise DuplicateSectionError(section, source, number)
                    options = self._sections[section]
                elif section == self.default_section:
                    options = self._defaults
                else:
                    options = {}
                    self._sections[section] = options
                sections.add(section)
                has_section = True
                option = ""
                open_value = None
                continue
            if not has_section:
                raise MissingSectionHeaderError(source, number, line)
            name, value = self._split(text)
            if not name or value is None and not self._has_empty:
                if wrong is None:
                    wrong = ParsingError(source)
                wrong.append(number, repr(line))
                if value is None and not self._has_empty:
                    continue
            option = self.optionxform(name)
            if self._is_strict and (section, option) in seen:
                raise DuplicateOptionError(section, option, source, number)
            seen.add((section, option))
            if option in options:
                values[:] = [part for part in values if part.options is not options or part.name != option]
            options[option] = value
            open_value = None
            if value is not None:
                open_value = _Lines(options, section, option, value)
                values.append(open_value)
        if wrong is not None:
            raise wrong

    # ---- Values ----

    def _find(self, section: str, option: str, raw: bool, vars: Mapping[str, str] | None) -> str | None:
        known = self._with(section, vars)
        key = self.optionxform(option)
        if key not in known:
            raise NoOptionError(key, section)
        value = known[key]
        return value if raw or value is None else self._interpolation.before_get(self, section, key, value, known)

    def _has(self, section: str, option: str, vars: Mapping[str, str] | None) -> bool:
        if section not in self:
            return False
        return self.optionxform(option) in self._with(section, vars)

    def get(self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None) -> str:
        return _known(self._find(section, option, raw, vars))

    def get(
        self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None,
        fallback: Literal[None],
    ) -> str | None:
        return self.get(section, option, raw=raw, vars=vars) if self._has(section, option, vars) else None

    def get[T](
        self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None, fallback: T
    ) -> str | T:
        return self.get(section, option, raw=raw, vars=vars) if self._has(section, option, vars) else fallback

    def getint(self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None) -> int:
        return int(self.get(section, option, raw=raw, vars=vars))

    def getint(
        self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None,
        fallback: Literal[None],
    ) -> int | None:
        return self.getint(section, option, raw=raw, vars=vars) if self._has(section, option, vars) else None

    def getint[T](
        self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None, fallback: T
    ) -> int | T:
        return self.getint(section, option, raw=raw, vars=vars) if self._has(section, option, vars) else fallback

    def getfloat(self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None) -> float:
        return float(self.get(section, option, raw=raw, vars=vars))

    def getfloat(
        self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None,
        fallback: Literal[None],
    ) -> float | None:
        return self.getfloat(section, option, raw=raw, vars=vars) if self._has(section, option, vars) else None

    def getfloat[T](
        self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None, fallback: T
    ) -> float | T:
        return self.getfloat(section, option, raw=raw, vars=vars) if self._has(section, option, vars) else fallback

    def getboolean(self, section: str, option: str, *, raw: bool = False,
                   vars: Mapping[str, str] | None = None) -> bool:
        text = self.get(section, option, raw=raw, vars=vars)
        found = self.BOOLEAN_STATES.get(text.lower())
        if found is None:
            raise ValueError(f"Not a boolean: {text}")
        return found

    def getboolean(
        self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None,
        fallback: Literal[None],
    ) -> bool | None:
        return self.getboolean(section, option, raw=raw, vars=vars) if self._has(section, option, vars) else None

    def getboolean[T](
        self, section: str, option: str, *, raw: bool = False, vars: Mapping[str, str] | None = None, fallback: T
    ) -> bool | T:
        return self.getboolean(section, option, raw=raw, vars=vars) if self._has(section, option, vars) else fallback

    def items(self) -> _View[tuple[str, SectionProxy]]:
        return _View([(name, SectionProxy(self, name)) for name in self])

    def items(self, section: str, raw: bool = False, vars: Mapping[str, str] | None = None) -> list[tuple[str, str]]:
        return [(name, _known(self._find(section, name, raw, vars))) for name in self._known_in(section)]

    def has_option(self, section: str, option: str) -> bool:
        key = self.optionxform(option)
        if not section or section == self.default_section:
            return key in self._defaults
        return section in self._sections and (key in self._sections[section] or key in self._defaults)

    def set(self, section: str, option: str, value: str | None = None) -> None:
        if value is not None:
            value = self._interpolation.before_set(self, section, option, value)
        if not section or section == self.default_section:
            self._defaults[self.optionxform(option)] = value
        elif section in self._sections:
            self._sections[section][self.optionxform(option)] = value
        else:
            raise NoSectionError(section)

    def remove_option(self, section: str, option: str) -> bool:
        options = self._defaults if not section or section == self.default_section else self._sections.get(section)
        if options is None:
            raise NoSectionError(section)
        key = self.optionxform(option)
        if key not in options:
            return False
        del options[key]
        return True

    def remove_section(self, section: str) -> bool:
        if section not in self._sections:
            return False
        del self._sections[section]
        return True

    # ---- Writing ----

    def write(self, fp: TextIOBase, space_around_delimiters: bool = True) -> None:
        sign = f" {self._delimiters[0]} " if space_around_delimiters else self._delimiters[0]
        if self._defaults:
            self._write(fp, self.default_section, self._defaults, sign)
        for section, options in self._sections.items():
            self._write(fp, section, options, sign)

    def _write(self, fp: TextIOBase, section: str, options: dict[str, str | None], sign: str) -> None:
        fp.write(f"[{section}]\n")
        for name, value in options.items():
            if name[:1] == "[" and name.rfind("]") > 1:
                raise InvalidWriteError(f"Cannot write key {name}; begins with section pattern")
            for delimiter in self._delimiters:
                if delimiter in name:
                    raise InvalidWriteError(f"Cannot write key {name}; contains delimiter {delimiter}")
            if value is not None:
                value = sign + self._interpolation.before_write(self, section, name, value).replace("\n", "\n\t")
            elif not self._has_empty:
                value = sign + "None"
            fp.write(f"{name}{value or ''}\n")
        fp.write("\n")

    # ---- As a dictionary of sections ----

    def __getitem__(self, key: str) -> SectionProxy:
        if key not in self:
            raise KeyError(key)
        return SectionProxy(self, key)

    def __setitem__(self, key: str, value: Mapping[str, str]) -> None:
        if key == self.default_section:
            self._defaults.clear()
        elif key in self._sections:
            self._sections[key].clear()
        self.read_dict({key: value})

    def __setitem__(self, key: str, value: SectionProxy) -> None:
        if value.parser is not self or value.name != key:
            self[key] = value._dict()

    def __delitem__(self, key: str) -> None:
        if key == self.default_section:
            raise ValueError("Cannot remove the default section.")
        if key not in self._sections:
            raise KeyError(key)
        del self._sections[key]

    def __contains__(self, key: str) -> bool:
        return key == self.default_section or key in self._sections

    def __len__(self) -> int:
        return len(self._sections) + 1

    def __iter__(self) -> Iterator[str]:
        yield self.default_section
        yield from self._sections

    def _dict(self) -> dict[str, SectionProxy]:
        return {name: SectionProxy(self, name) for name in self}

    def keys(self) -> _View[str]:
        return _View(list(self))

    def values(self) -> _View[SectionProxy]:
        return _View([SectionProxy(self, name) for name in self])

    def pop(self, key: str) -> SectionProxy:
        found = self[key]
        del self[key]
        return found

    def popitem(self) -> tuple[str, SectionProxy]:
        for name in self._sections:
            found = SectionProxy(self, name)
            del self._sections[name]
            return name, found
        raise KeyError

    def clear(self) -> None:
        self._sections.clear()

    def update(self, other: Mapping[str, Mapping[str, str]]) -> None:
        for name, options in other.items():
            self[name] = options

    def setdefault(self, key: str, default: Mapping[str, str]) -> SectionProxy:
        RefuseLater(key in self, "`setdefault` with a new section is not supported yet")
        return self[key]

# Only these end a line in a file, while `splitlines` knows more.
def _lines_of(text: str) -> list[str]:
    from_file = text.replace("\r\n", "\n").replace("\r", "\n")
    return from_file.splitlines(True)

class ConfigParser(RawConfigParser):
    def __init__(
        self, defaults: Mapping[str, str | None] | None = None, *, allow_no_value: bool = False,
        delimiters: Sequence[str] = ("=", ":"), comment_prefixes: Sequence[str] = ("#", ";"),
        inline_comment_prefixes: Sequence[str] | None = None, strict: bool = True, empty_lines_in_values: bool = True,
        default_section: str = DEFAULTSECT, interpolation: Interpolation | None = BasicInterpolation(),
    ) -> None:
        super().__init__(
            defaults, allow_no_value=allow_no_value, delimiters=delimiters, comment_prefixes=comment_prefixes,
            inline_comment_prefixes=inline_comment_prefixes, strict=strict, empty_lines_in_values=empty_lines_in_values,
            default_section=default_section, interpolation=interpolation,
        )

    def set(self, section: str, option: str, value: str | None = None) -> None:
        if value is None and not self._has_empty:
            raise TypeError("option values must be strings")
        super().set(section, option, value)

class SectionProxy:
    def __init__(self, _parser: RawConfigParser, _name: str) -> None:
        self.parser = _parser
        self.name = _name

    def __repr__(self) -> str:
        return f"<Section: {self.name}>"

    def _names(self) -> list[str]:
        if self.name == self.parser.default_section:
            return list(self.parser._defaults)
        return self.parser.options(self.name)

    def __getitem__(self, key: str) -> str:
        if not self.parser.has_option(self.name, key):
            raise KeyError(key)
        return self.parser.get(self.name, key)

    def __setitem__(self, key: str, value: str) -> None:
        self.parser.set(self.name, key, value)

    def __delitem__(self, key: str) -> None:
        if not (self.parser.has_option(self.name, key) and self.parser.remove_option(self.name, key)):
            raise KeyError(key)

    def __contains__(self, key: str) -> bool:
        return self.parser.has_option(self.name, key)

    def __len__(self) -> int:
        return len(self._names())

    def __iter__(self) -> Iterator[str]:
        return iter(self._names())

    def _dict(self) -> dict[str, str]:
        return {name: self[name] for name in self._names()}

    def keys(self) -> _View[str]:
        return _View(self._names())

    def values(self) -> _View[str]:
        return _View([self[name] for name in self._names()])

    def items(self) -> _View[tuple[str, str]]:
        return _View([(name, self[name]) for name in self._names()])

    def __eq__(self, other: SectionProxy) -> bool:
        return self._dict() == other._dict()

    def __eq__(self, other: Mapping[str, str]) -> bool:
        return len(self) == len(other) and all([key in self and self[key] == other[key] for key in other])

    def pop(self, key: str) -> str:
        value = self[key]
        del self[key]
        return value

    def pop(self, key: str, default: str) -> str:
        return self.pop(key) if key in self else default

    def pop(self, key: str, default: Literal[None]) -> str | None:
        return self.pop(key) if key in self else None

    def popitem(self) -> tuple[str, str]:
        is_default = self.name == self.parser.default_section
        for key in list(self.parser._defaults) if is_default else self.parser._own_names(self.name):
            return key, self.pop(key)
        raise KeyError()

    def clear(self) -> None:
        for key in self._names():
            self.parser.remove_option(self.name, key)

    def update(self, other: SectionProxy, /) -> None:
        self.update(other._dict())

    def update(self, other: Mapping[str, str], /) -> None:
        for key in other:
            self[key] = other[key]

    def update(self, other: Iterable[tuple[str, str]], /) -> None:
        for key, value in other:
            self[key] = value

    def update(self, /, **others: str) -> None:
        self.update(others)

    def setdefault(self, key: str, default: str) -> str:
        if key not in self:
            self[key] = default
            return default
        return self[key]

    def get(self, option: str, fallback: str, *, raw: bool = False, vars: Mapping[str, str] | None = None) -> str:
        return self.parser.get(self.name, option, raw=raw, vars=vars, fallback=fallback)

    def get(self, option: str, fallback: Literal[None] = None, *, raw: bool = False,
            vars: Mapping[str, str] | None = None) -> str | None:
        return self.parser.get(self.name, option, raw=raw, vars=vars, fallback=None)

    def getint(self, option: str, fallback: int, *, raw: bool = False, vars: Mapping[str, str] | None = None) -> int:
        return self.parser.getint(self.name, option, raw=raw, vars=vars, fallback=fallback)

    def getint(self, option: str, fallback: Literal[None] = None, *, raw: bool = False,
               vars: Mapping[str, str] | None = None) -> int | None:
        return self.parser.getint(self.name, option, raw=raw, vars=vars, fallback=None)

    def getfloat(self, option: str, fallback: float, *, raw: bool = False,
                 vars: Mapping[str, str] | None = None) -> float:
        return self.parser.getfloat(self.name, option, raw=raw, vars=vars, fallback=fallback)

    def getfloat(self, option: str, fallback: Literal[None] = None, *, raw: bool = False,
                 vars: Mapping[str, str] | None = None) -> float | None:
        return self.parser.getfloat(self.name, option, raw=raw, vars=vars, fallback=None)

    def getboolean(self, option: str, fallback: bool, *, raw: bool = False,
                   vars: Mapping[str, str] | None = None) -> bool:
        return self.parser.getboolean(self.name, option, raw=raw, vars=vars, fallback=fallback)

    def getboolean(self, option: str, fallback: Literal[None] = None, *, raw: bool = False,
                   vars: Mapping[str, str] | None = None) -> bool | None:
        return self.parser.getboolean(self.name, option, raw=raw, vars=vars, fallback=None)
