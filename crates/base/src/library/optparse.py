# Later: Option.ACTIONS Option.ALWAYS_TYPED_ACTIONS Option.ATTRS Option.CHECK_METHODS Option.CONST_ACTIONS Option.STORE_ACTIONS Option.TYPED_ACTIONS Option.TYPES Option.TYPE_CHECKER Option.callback Option.callback_args Option.callback_kwargs Option.check_value Option.const Option.convert_value Option.process Option.take_action OptionParser.defaults OptionGroup.defaults Values.ensure_value Values.read_file Values.read_module add_option(callback_args) add_option(callback_kwargs)
# The older way to read what a program is told when it starts. The compiler knows from the calls of
# `add_option` which attributes the result has, as for `argparse`: `V` is what a single text becomes,
# and `B` what the attribute can be apart from `None`.
import os
import sys
from argparse import Namespace, _Held, _Slot
from builtins.values import complex  # if named
from collections.abc import Callable, Sequence
from io import TextIOBase
from textwrap import fill, wrap
from typing import Any, Literal, NoReturn, final

SUPPRESS_HELP = "SUPPRESSHELP"
SUPPRESS_USAGE = "SUPPRESSUSAGE"

class OptParseError(Exception):
    def __init__(self, msg: str) -> None:
        self.msg = msg
        super().__init__(msg)

    def __str__(self) -> str:
        return self.msg

class OptionError(OptParseError):
    def __init__(self, msg: str, option: Option) -> None:
        super().__init__(msg)
        self.option_id = str(option)

    def __str__(self) -> str:
        return f"option {self.option_id}: {self.msg}" if self.option_id else self.msg

class OptionConflictError(OptionError): pass

class OptionValueError(OptParseError): pass

class BadOptionError(OptParseError):
    def __init__(self, opt_str: str) -> None:
        super().__init__(opt_str)
        self.opt_str = opt_str

    def __str__(self) -> str:
        return f"no such option: {self.opt_str}"

class AmbiguousOptionError(BadOptionError):
    def __init__(self, opt_str: str, possibilities: Sequence[str]) -> None:
        super().__init__(opt_str)
        self.possibilities = possibilities

    def __str__(self) -> str:
        return f"ambiguous option: {self.opt_str} ({', '.join(self.possibilities)}?)"

class Values(Namespace):
    def __str__(self) -> str:
        return "{" + ", ".join([f"{name!r}: {slot.text()}" for name, slot in self._all.items()]) + "}"

    def __repr__(self) -> str:
        return f"<Values at 0x{id(self):x}: {self}>"

    def __contains__(self, key: str) -> bool:
        raise TypeError("argument of type 'Values' is not a container or iterable")

def check_choice(option: Option, opt: str, value: str) -> str:
    choices = option.choices or []
    if value in choices:
        return value
    shown = ", ".join([repr(choice) for choice in choices])
    raise OptionValueError(f"option {opt}: invalid choice: {value!r} (choose from {shown})")

# What a text means for an option. The type of the empty list picks the function.
def _read(like: list[str], option: Option, opt: str, text: str) -> str:
    return text if option.choices is None else check_choice(option, opt, text)

def _read(like: list[int], option: Option, opt: str, text: str) -> int:
    start = text[:2].lower()
    try:
        if start == "0b":
            return int(text[2:] or "0", 2)
        return int(text, 16 if start == "0x" else 8 if text.startswith("0") else 10)
    except ValueError:
        raise OptionValueError(f"option {opt}: invalid integer value: {text!r}")

def _read(like: list[float], option: Option, opt: str, text: str) -> float:
    try:
        return float(text)
    except ValueError:
        raise OptionValueError(f"option {opt}: invalid floating-point value: {text!r}")

def _read(like: list[complex], option: Option, opt: str, text: str) -> complex:
    try:
        return complex(text)
    except ValueError:
        raise OptionValueError(f"option {opt}: invalid complex value: {text!r}")

# What an option does with its texts.
@final
class _Texts[V]:
    def one(self, option: Option, opt: str, text: str) -> V:
        like: list[V] = []
        return _read(like, option, opt, text)

    def all(self, option: Option, opt: str, texts: list[str]) -> tuple[V, ...]:
        return tuple([self.one(option, opt, text) for text in texts])

    def kind(self, type: Callable[[str], V] | str | None, choices: Sequence[str] | None) -> str:
        if type is None:
            return "string" if choices is None else "choice"
        name = type if isinstance(type, str) else type.__name__
        return "string" if name == "str" else name

# The attribute of an option.
@final
class _Place[B]:
    # The default. A text for an option with another type stays one until somebody asks for the values.
    def first(self, default: B | str | None, type: str | None = None, is_one: bool = False) -> _Slot:
        if isinstance(default, str):
            if default == "\0":
                return _Held[B](None)
            if type is not None and type != "string":
                if not is_one:
                    raise NotImplementedError("this version reads no text as the default of several values")
                return _Held[str](default)
            kept: B = _Held[str](default).whatever()
            return _Held[B](kept)
        return _Held[B](default)

    def before(self, option: Option, values: Values) -> B | None:
        slot = values._all.get(option.dest or "")
        return slot.value if isinstance(slot, _Held) else None

    def put(self, option: Option, values: Values, value: B | None) -> None:
        values._all[option.dest or ""] = _Held[B](value)

@final
class Option:
    def __init__(self, opts: Sequence[str], action: str, type: str | None, dest: str | None, nargs: int | None,
                 choices: Sequence[str] | None, help: str | None, metavar: str | None, default: _Slot, is_given: bool,
                 convert: Callable[[Option, str], _Slot] | None,
                 act: Callable[[Option, str, list[str], Values, OptionParser], None]) -> None:
        self._short_opts: list[str] = []
        self._long_opts: list[str] = []
        self.action = action
        self.type = type
        self.dest = dest
        self.nargs = nargs
        self.choices = choices
        self.help = help
        self.metavar = metavar
        self.container: OptionContainer | None = None
        self._default = default
        self._is_given = is_given
        self._convert = convert
        self._act = act
        names = [opt for opt in opts if opt]
        if not names:
            raise TypeError("at least one option string must be supplied")
        for name in names:
            if len(name) < 2:
                raise OptionError(f"invalid option string {name!r}: must be at least two characters long", self)
            if len(name) == 2:
                if name[0] != "-" or name[1] == "-":
                    raise OptionError(f"invalid short option string {name!r}: "
                                      "must be of the form -x, (x any non-dash char)", self)
                self._short_opts.append(name)
            else:
                if not name.startswith("--") or name[2] == "-":
                    raise OptionError(f"invalid long option string {name!r}: "
                                      "must start with --, followed by non-dash", self)
                self._long_opts.append(name)
        if type is not None:
            if type not in ("string", "int", "long", "float", "complex", "choice"):
                raise OptionError(f"invalid option type: {type!r}", self)
            if type == "choice" and choices is None:
                raise OptionError("must supply a list of choices for type 'choice'", self)
            if type != "choice" and choices is not None:
                raise OptionError(f"must not supply choices for type {type!r}", self)
        if dest is None and (type is not None or action not in ("callback", "help", "version")):
            self.dest = self._long_opts[0][2:].replace("-", "_") if self._long_opts else self._short_opts[0][1]

    def __str__(self) -> str:
        return "/".join(self._short_opts + self._long_opts)

    def __repr__(self) -> str:
        return f"<Option at 0x{id(self):x}: {self}>"

    @property
    def default(self) -> Any:
        return self._default.whatever() if self._is_given else ("NO", "DEFAULT")

    def takes_value(self) -> bool:
        return self.type is not None

    def get_opt_string(self) -> str:
        return (self._long_opts or self._short_opts)[0]

make_option = Option

class OptionContainer:
    def __init__(self, option_class: type[Option], conflict_handler: str, description: str | None) -> None:
        self.option_class = option_class
        self.option_list: list[Option] = []
        self.description = description
        self.conflict_handler = conflict_handler
        self._short_opt: dict[str, Option] = {}
        self._long_opt: dict[str, Option] = {}
        self._defaults: dict[str, _Slot] = {}
        self.set_conflict_handler(conflict_handler)

    def set_conflict_handler(self, handler: str) -> None:
        if handler not in ("error", "resolve"):
            raise ValueError(f"invalid conflict_resolution value {handler!r}")
        self.conflict_handler = handler

    def set_description(self, description: str | None) -> None:
        self.description = description

    def get_description(self) -> str | None:
        return self.description

    def destroy(self) -> None:
        del self._short_opt
        del self._long_opt
        del self._defaults

    # One value for an option.
    def add_option[V, B](
            self, *opts: str, action: Literal["store"] | None = None, type: Callable[[str], V] | str | None = None,
            dest: str | None = None, default: B | str | None = "\0", nargs: Literal[1] | None = None,
            choices: Sequence[str] | None = None, help: str | None = None, metavar: str | None = None) -> Option:
        read, place = _Texts[V](), _Place[B]()
        kind = read.kind(type, choices)
        def store(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            place.put(option, values, read.one(option, opt, texts[0]))
        return self._accept(Option(opts, "store", kind, dest, 1, choices, help, metavar,
                                   place.first(default, kind, True), default != "\0",
                                   lambda option, text: _Held[B](read.one(option, option.get_opt_string(), text)),
                                   store))

    # Several values at once.
    def add_option[V, B](
            self, *opts: str, action: Literal["store"] | None = None, type: Callable[[str], V] | str | None = None,
            dest: str | None = None, default: B | str | None = "\0", nargs: int,
            choices: Sequence[str] | None = None, help: str | None = None, metavar: str | None = None) -> Option:
        read, place = _Texts[V](), _Place[B]()
        kind = read.kind(type, choices)
        def store_all(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            place.put(option, values, read.all(option, opt, texts))
        return self._accept(Option(opts, "store", kind, dest, _several(nargs), choices, help, metavar,
                                   place.first(default, kind), default != "\0", None, store_all))

    def add_option[V, B](
            self, *opts: str, action: Literal["append"], type: Callable[[str], V] | str | None = None,
            dest: str | None = None, default: B | str | None = "\0", nargs: Literal[1] | None = None,
            choices: Sequence[str] | None = None, help: str | None = None, metavar: str | None = None) -> Option:
        read, place = _Texts[V](), _Place[B]()
        kind = read.kind(type, choices)
        def append(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            value = read.one(option, opt, texts[0])
            before = place.before(option, values)
            if isinstance(before, list):
                before.append(value)
            elif before is None:
                place.put(option, values, [value])
            else:
                raise AttributeError(f"'{type(before).__name__}' object has no attribute 'append'")
        return self._accept(Option(opts, action, kind, dest, 1, choices, help, metavar,
                                   place.first(default, kind), default != "\0", None, append))

    def add_option[V, B](
            self, *opts: str, action: Literal["append"], type: Callable[[str], V] | str | None = None,
            dest: str | None = None, default: B | str | None = "\0", nargs: int,
            choices: Sequence[str] | None = None, help: str | None = None, metavar: str | None = None) -> Option:
        read, place = _Texts[V](), _Place[B]()
        kind = read.kind(type, choices)
        def append_all(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            value = read.all(option, opt, texts)
            before = place.before(option, values)
            if isinstance(before, list):
                before.append(value)
            elif before is None:
                place.put(option, values, [value])
            else:
                raise AttributeError(f"'{type(before).__name__}' object has no attribute 'append'")
        return self._accept(Option(opts, action, kind, dest, _several(nargs), choices, help, metavar,
                                   place.first(default, kind), default != "\0", None, append_all))

    def add_option[B](
            self, *opts: str, action: Literal["store_true", "store_false"], dest: str | None = None,
            default: B | str | None = "\0", help: str | None = None, metavar: str | None = None) -> Option:
        place = _Place[B]()
        def store_truth(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            place.put(option, values, action == "store_true")
        return self._accept(Option(opts, action, None, dest, None, None, help, metavar,
                                   place.first(default), default != "\0", None, store_truth))

    def add_option[B](
            self, *opts: str, action: Literal["store_const"], const: B | None = None, dest: str | None = None,
            default: B | str | None = "\0", help: str | None = None, metavar: str | None = None) -> Option:
        place = _Place[B]()
        def store_const(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            place.put(option, values, const)
        return self._accept(Option(opts, action, None, dest, None, None, help, metavar,
                                   place.first(default), default != "\0", None, store_const))

    def add_option[C, B](
            self, *opts: str, action: Literal["append_const"], const: C, dest: str | None = None,
            default: B | str | None = "\0", help: str | None = None, metavar: str | None = None) -> Option:
        place = _Place[B]()
        def append_const(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            before = place.before(option, values)
            if isinstance(before, list):
                before.append(const)
            elif before is None:
                place.put(option, values, [const])
            else:
                raise AttributeError(f"'{type(before).__name__}' object has no attribute 'append'")
        return self._accept(Option(opts, action, None, dest, None, None, help, metavar,
                                   place.first(default), default != "\0", None, append_const))

    def add_option[B](
            self, *opts: str, action: Literal["count"], dest: str | None = None,
            default: B | str | None = "\0", help: str | None = None, metavar: str | None = None) -> Option:
        place = _Place[B]()
        def count(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            before = place.before(option, values)
            if before is None:
                place.put(option, values, 1)
            elif isinstance(before, int):
                place.put(option, values, before + 1)
            else:
                raise NotImplementedError("this version only counts from a whole number")
        return self._accept(Option(opts, action, None, dest, None, None, help, metavar,
                                   place.first(default), default != "\0", None, count))

    # A function that gets nothing but the option.
    def add_option[V, B](
            self, *opts: str, action: Literal["callback"],
            callback: Callable[[Option, str, V | None, OptionParser], object], dest: str | None = None,
            default: B | str | None = "\0", help: str | None = None, metavar: str | None = None) -> Option:
        place = _Place[B]()
        def call(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            callback(option, opt, None, parser)
        return self._accept(Option(opts, action, None, dest, 1, None, help, metavar,
                                   place.first(default), default != "\0", None, call))

    # A function that gets a value.
    def add_option[V, B](
            self, *opts: str, action: Literal["callback"], callback: Callable[[Option, str, V, OptionParser], object],
            type: Callable[[str], V] | str, dest: str | None = None, default: B | str | None = "\0",
            nargs: Literal[1] | None = None, choices: Sequence[str] | None = None, help: str | None = None,
            metavar: str | None = None) -> Option:
        read, place = _Texts[V](), _Place[B]()
        kind = read.kind(type, choices)
        def call_with(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            callback(option, opt, read.one(option, opt, texts[0]), parser)
        return self._accept(Option(opts, action, kind, dest, 1, choices, help, metavar,
                                   place.first(default, kind), default != "\0", None, call_with))

    # A function that gets several values.
    def add_option[V, B](
            self, *opts: str, action: Literal["callback"],
            callback: Callable[[Option, str, tuple[V, ...], OptionParser], object],
            type: Callable[[str], V] | str, dest: str | None = None, default: B | str | None = "\0", nargs: int,
            choices: Sequence[str] | None = None, help: str | None = None, metavar: str | None = None) -> Option:
        read, place = _Texts[V](), _Place[B]()
        kind = read.kind(type, choices)
        def call_with_all(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            callback(option, opt, read.all(option, opt, texts), parser)
        return self._accept(Option(opts, action, kind, dest, _several(nargs), choices, help, metavar,
                                   place.first(default, kind), default != "\0", None, call_with_all))

    def add_option(self, *opts: str, action: Literal["help", "version"], dest: str | None = None,
                   help: str | None = None, metavar: str | None = None) -> Option:
        def show(option: Option, opt: str, texts: list[str], values: Values, parser: OptionParser) -> None:
            if action == "help":
                parser.print_help()
            else:
                parser.print_version()
            parser.exit()
        return self._accept(Option(opts, action, None, dest, None, None, help, metavar, _Held[str](None), False, None,
                                   show))

    # One that `make_option` made.
    def add_option(self, option: Option) -> Option:
        return self._accept(option)

    def _accept(self, option: Option) -> Option:
        taken = [opt for opt in option._short_opts if opt in self._short_opt]
        taken += [opt for opt in option._long_opts if opt in self._long_opt]
        if taken and self.conflict_handler == "error":
            raise OptionConflictError(f"conflicting option string(s): {', '.join(taken)}", option)
        for opt in taken:
            other = self._options_like(opt).pop(opt)
            (other._long_opts if opt.startswith("--") else other._short_opts).remove(opt)
            if not other._short_opts and not other._long_opts and other.container is not None:
                other.container.option_list.remove(other)
        self.option_list.append(option)
        option.container = self
        for opt in option._short_opts:
            self._short_opt[opt] = option
        for opt in option._long_opts:
            self._long_opt[opt] = option
        if option.dest is not None and (option._is_given or option.dest not in self._defaults):
            self._defaults[option.dest] = option._default
        return option

    def _options_like(self, opt_str: str) -> dict[str, Option]:
        return self._long_opt if opt_str.startswith("--") else self._short_opt

    def add_options(self, option_list: Sequence[Option]) -> None:
        for option in option_list:
            self.add_option(option)

    def get_option(self, opt_str: str) -> Option | None:
        return self._short_opt.get(opt_str) or self._long_opt.get(opt_str)

    def has_option(self, opt_str: str) -> bool:
        return opt_str in self._short_opt or opt_str in self._long_opt

    def remove_option(self, opt_str: str) -> None:
        option = self.get_option(opt_str)
        if option is None:
            raise ValueError(f"no such option {opt_str!r}")
        for opt in option._short_opts:
            del self._short_opt[opt]
        for opt in option._long_opts:
            del self._long_opt[opt]
        if option.container is not None:
            option.container.option_list.remove(option)

    def format_option_help(self, formatter: HelpFormatter) -> str:
        shown = [option for option in self.option_list if option.help != SUPPRESS_HELP]
        return "".join([formatter.format_option(option) for option in shown])

    def format_description(self, formatter: HelpFormatter) -> str:
        return formatter.format_description(self.get_description())

    def format_help(self, formatter: HelpFormatter) -> str:
        parts: list[str] = []
        if self.description:
            parts.append(self.format_description(formatter))
        if self.option_list:
            parts.append(self.format_option_help(formatter))
        return "\n".join(parts)

def _several(nargs: int) -> int:
    if nargs == 1:
        raise NotImplementedError("this version needs `nargs=1` written out")
    return nargs

# Where the options of `make_option` are until a parser gets them.
class _Alone(OptionContainer):
    def _accept(self, option: Option) -> Option:
        return option

def _alone() -> _Alone:
    return _Alone(Option, "error", None)

class OptionGroup(OptionContainer):
    def __init__(self, parser: OptionParser, title: str, description: str | None = None) -> None:
        super().__init__(parser.option_class, parser.conflict_handler, description)
        self.parser = parser
        self.title = title
        self._short_opt = parser._short_opt
        self._long_opt = parser._long_opt
        self._defaults = parser._defaults

    def set_title(self, title: str) -> None:
        self.title = title

    def destroy(self) -> None:
        super().destroy()
        del self.option_list

    def format_help(self, formatter: HelpFormatter) -> str:
        heading = formatter.format_heading(self.title)
        formatter.indent()
        text = super().format_help(formatter)
        formatter.dedent()
        return heading + text

def _width() -> int:
    try:
        return int(os.environ["COLUMNS"]) - 2
    except (KeyError, ValueError):
        return 78

class HelpFormatter:
    NO_DEFAULT_VALUE = "none"

    def __init__(self, indent_increment: int, max_help_position: int, width: int | None, short_first: int) -> None:
        self.parser: OptionParser | None = None
        self.indent_increment = indent_increment
        self.width: int = _width() if width is None else width
        self.max_help_position = min(max_help_position, max(self.width - 20, indent_increment * 2))
        self.help_position = self.max_help_position
        self.current_indent = 0
        self.level = 0
        self.help_width: int | None = None
        self.short_first = short_first
        self.default_tag: str | None = "%default"
        self.option_strings: dict[Option, str] = {}
        self._after_short = " "
        self._after_long = "="

    def set_parser(self, parser: OptionParser) -> None:
        self.parser = parser

    def set_short_opt_delimiter(self, delim: str) -> None:
        if delim not in ("", " "):
            raise ValueError(f"invalid metavar delimiter for short options: {delim!r}")
        self._after_short = delim

    def set_long_opt_delimiter(self, delim: str) -> None:
        if delim not in ("=", " "):
            raise ValueError(f"invalid metavar delimiter for long options: {delim!r}")
        self._after_long = delim

    def indent(self) -> None:
        self.current_indent += self.indent_increment
        self.level += 1

    def dedent(self) -> None:
        self.current_indent -= self.indent_increment
        assert self.current_indent >= 0, "Indent decreased below 0."
        self.level -= 1

    def format_usage(self, usage: str) -> str:
        raise NotImplementedError("subclasses must implement")

    def format_heading(self, heading: str) -> str:
        raise NotImplementedError("subclasses must implement")

    def _format_text(self, text: str) -> str:
        start = " " * self.current_indent
        return fill(text, max(self.width - self.current_indent, 11), initial_indent=start, subsequent_indent=start)

    def format_description(self, description: str | None) -> str:
        return self._format_text(description) + "\n" if description else ""

    def format_epilog(self, epilog: str | None) -> str:
        return "\n" + self._format_text(epilog) + "\n" if epilog else ""

    def expand_default(self, option: Option) -> str:
        text = option.help or ""
        if self.parser is None or not self.default_tag:
            return text
        slot = self.parser._defaults.get(option.dest or "")
        shown = None if slot is None else slot.as_default()
        return text.replace(self.default_tag, self.NO_DEFAULT_VALUE if shown is None else shown)

    def format_option(self, option: Option) -> str:
        opts = self.option_strings[option]
        width = self.help_position - self.current_indent - 2
        first = 0
        if len(opts) > width:
            text = " " * self.current_indent + opts + "\n"
            first = self.help_position
        else:
            text = " " * self.current_indent + opts.ljust(width) + "  "
        if option.help:
            lines = wrap(self.expand_default(option), self.help_width or 11)
            text += " " * first + lines[0] + "\n"
            text += "".join([" " * self.help_position + line + "\n" for line in lines[1:]])
        elif not text.endswith("\n"):
            text += "\n"
        return text

    def store_option_strings(self, parser: OptionParser) -> None:
        self.indent()
        longest = self._store_strings(parser.option_list)
        self.indent()
        for group in parser.option_groups:
            longest = max(longest, self._store_strings(group.option_list))
        self.dedent()
        self.dedent()
        self.help_position = min(longest + 2, self.max_help_position)
        self.help_width = max(self.width - self.help_position, 11)

    def _store_strings(self, options: list[Option]) -> int:
        longest = 0
        for option in options:
            text = self.option_strings[option] = self.format_option_strings(option)
            longest = max(longest, len(text) + self.current_indent)
        return longest

    def format_option_strings(self, option: Option) -> str:
        short, long = option._short_opts, option._long_opts
        if option.takes_value():
            metavar = option.metavar or (option.dest or "").upper()
            short = [opt + self._after_short + metavar for opt in short]
            long = [opt + self._after_long + metavar for opt in long]
        return ", ".join(short + long if self.short_first else long + short)

class IndentedHelpFormatter(HelpFormatter):
    def __init__(self, indent_increment: int = 2, max_help_position: int = 24, width: int | None = None,
                 short_first: int = 1) -> None:
        super().__init__(indent_increment, max_help_position, width, short_first)

    def format_usage(self, usage: str) -> str:
        return f"Usage: {usage}\n"

    def format_heading(self, heading: str) -> str:
        return " " * self.current_indent + heading + ":\n"

class TitledHelpFormatter(HelpFormatter):
    def __init__(self, indent_increment: int = 0, max_help_position: int = 24, width: int | None = None,
                 short_first: int = 0) -> None:
        super().__init__(indent_increment, max_help_position, width, short_first)

    def format_usage(self, usage: str) -> str:
        return f"{self.format_heading('Usage')}  {usage}\n"

    def format_heading(self, heading: str) -> str:
        return heading + "\n" + "=-"[self.level] * len(heading) + "\n"

def _say(text: str, file: TextIOBase | None) -> None:
    if file is None:
        sys.stdout.write(text)
    else:
        file.write(text)

class OptionParser(OptionContainer):
    standard_option_list: list[Option] = []

    def __init__(self, usage: str | None = None, option_list: Sequence[Option] | None = None,
                 option_class: type[Option] = Option, version: str | None = None, conflict_handler: str = "error",
                 description: str | None = None, formatter: HelpFormatter | None = None, add_help_option: bool = True,
                 prog: str | None = None, epilog: str | None = None) -> None:
        super().__init__(option_class, conflict_handler, description)
        self.option_groups: list[OptionGroup] = []
        self.usage: str | None = None
        self.prog = prog
        self.version = version
        self.allow_interspersed_args = True
        self.process_default_values = True
        self.formatter = IndentedHelpFormatter() if formatter is None else formatter
        self.epilog = epilog
        self.rargs: list[str] | None = None
        self.largs: list[str] | None = None
        self.values: Values | None = None
        self.set_usage(usage)
        self.formatter.set_parser(self)
        self.add_options(self.standard_option_list)
        if option_list:
            self.add_options(option_list)
        if version:
            self.add_option("--version", action="version", help="show program's version number and exit")
        if add_help_option:
            self.add_option("-h", "--help", action="help", help="show this help message and exit")

    def destroy(self) -> None:
        super().destroy()
        for group in self.option_groups:
            group.destroy()
        del self.option_list
        del self.option_groups
        del self.formatter

    def set_usage(self, usage: str | None) -> None:
        if usage is None:
            self.usage = "%prog [options]"
        elif usage == SUPPRESS_USAGE:
            self.usage = None
        else:
            self.usage = usage[7:] if usage.lower().startswith("usage: ") else usage

    def enable_interspersed_args(self) -> None:
        self.allow_interspersed_args = True

    def disable_interspersed_args(self) -> None:
        self.allow_interspersed_args = False

    def set_process_default_values(self, process: bool) -> None:
        self.process_default_values = process

    def set_default[B](self, dest: str, value: B) -> None:
        self._defaults[dest] = _Held[B](value)

    def set_defaults[B](self, **kwargs: B) -> None:
        for name, value in kwargs.items():
            self._defaults[name] = _Held[B](value)

    def get_default_values(self) -> Values:
        values = Values()
        values._all = self._defaults.copy()
        if self.process_default_values:
            options = self.option_list.copy()
            for group in self.option_groups:
                options.extend(group.option_list)
            for option in options:
                slot = None if option.dest is None else values._all.get(option.dest)
                if slot is not None and option._convert is not None and option.dest is not None:
                    text = slot.as_text()
                    if text is not None:
                        values._all[option.dest] = option._convert(option, text)
        return values

    def add_option_group(self, title: str, description: str | None = None) -> OptionGroup:
        group = OptionGroup(self, title, description)
        self.option_groups.append(group)
        return group

    def add_option_group(self, group: OptionGroup) -> OptionGroup:
        if group.parser is not self:
            raise ValueError("invalid OptionGroup (wrong parser)")
        self.option_groups.append(group)
        return group

    def get_option_group(self, opt_str: str) -> OptionGroup | None:
        option = self.get_option(opt_str)
        container = None if option is None else option.container
        return container if isinstance(container, OptionGroup) else None

    def parse_args(self, args: list[str] | None = None, values: Values | None = None) -> tuple[Values, list[str]]:
        rest = sys.argv[1:] if args is None else args.copy()
        found = self.get_default_values() if values is None else values
        others: list[str] = []
        self.rargs = rest
        self.largs = others
        self.values = found
        try:
            self._process_args(others, rest, found)
        except (BadOptionError, OptionValueError) as error:
            self.error(str(error))
        return self.check_values(found, others + rest)

    def check_values(self, values: Values, args: list[str]) -> tuple[Values, list[str]]:
        return values, args

    def _process_args(self, largs: list[str], rargs: list[str], values: Values) -> None:
        while rargs:
            arg = rargs[0]
            if arg == "--":
                del rargs[0]
                return
            if arg.startswith("--"):
                self._process_long_opt(rargs, values)
            elif arg.startswith("-") and len(arg) > 1:
                self._process_short_opts(rargs, values)
            elif self.allow_interspersed_args:
                largs.append(arg)
                del rargs[0]
            else:
                return

    def _match_long_opt(self, opt: str) -> str:
        if opt in self._long_opt:
            return opt
        possible = sorted([name for name in self._long_opt if name.startswith(opt)])
        if not possible:
            raise BadOptionError(opt)
        if len(possible) > 1:
            raise AmbiguousOptionError(opt, possible)
        return possible[0]

    def _process_long_opt(self, rargs: list[str], values: Values) -> None:
        name, equals, value = rargs.pop(0).partition("=")
        if equals:
            rargs.insert(0, value)
        opt = self._match_long_opt(name)
        option = self._long_opt[opt]
        if equals and not option.takes_value():
            self.error(f"{opt} option does not take a value")
        option._act(option, opt, self._take(option, opt, rargs), values, self)

    def _process_short_opts(self, rargs: list[str], values: Values) -> None:
        letters = rargs.pop(0)
        at = 1
        while at < len(letters):
            opt = "-" + letters[at]
            option = self._short_opt.get(opt)
            at += 1
            if option is None:
                raise BadOptionError(opt)
            if option.takes_value() and at < len(letters):
                rargs.insert(0, letters[at:])
                at = len(letters)
            option._act(option, opt, self._take(option, opt, rargs), values, self)

    # The values for an option, which come next.
    def _take(self, option: Option, opt: str, rargs: list[str]) -> list[str]:
        count = (option.nargs or 0) if option.takes_value() else 0
        if len(rargs) < count:
            self.error(f"{opt} option requires {count} argument{'' if count == 1 else 's'}")
        texts = rargs[:count]
        del rargs[:count]
        return texts

    def get_prog_name(self) -> str:
        return os.path.basename(sys.argv[0]) if self.prog is None else self.prog

    def expand_prog_name(self, s: str) -> str:
        return s.replace("%prog", self.get_prog_name())

    def get_description(self) -> str | None:
        if self.description is None:
            raise AttributeError("'NoneType' object has no attribute 'replace'")
        return self.expand_prog_name(self.description)

    def exit(self, status: int = 0, msg: str | None = None) -> NoReturn:
        if msg:
            sys.stderr.write(msg)
        sys.exit(status)

    def error(self, msg: str) -> NoReturn:
        self.print_usage(sys.stderr)
        self.exit(2, f"{self.get_prog_name()}: error: {msg}\n")

    def get_usage(self) -> str:
        return self.formatter.format_usage(self.expand_prog_name(self.usage)) if self.usage else ""

    def print_usage(self, file: TextIOBase | None = None) -> None:
        if self.usage:
            _say(self.get_usage() + "\n", file)

    def get_version(self) -> str:
        return self.expand_prog_name(self.version) if self.version else ""

    def print_version(self, file: TextIOBase | None = None) -> None:
        if self.version:
            _say(self.get_version() + "\n", file)

    def format_option_help(self, formatter: HelpFormatter | None = None) -> str:
        form = self.formatter if formatter is None else formatter
        form.store_option_strings(self)
        heading = form.format_heading("Options")
        form.indent()
        parts = [super().format_option_help(form)] if self.option_list else []
        parts += [group.format_help(form) for group in self.option_groups]
        form.dedent()
        return heading + "\n".join(parts) if parts else ""

    def format_epilog(self, formatter: HelpFormatter) -> str:
        return formatter.format_epilog(self.epilog)

    def format_help(self, formatter: HelpFormatter | None = None) -> str:
        form = self.formatter if formatter is None else formatter
        text = self.get_usage() + "\n" if self.usage else ""
        if self.description:
            text += self.format_description(form) + "\n"
        return text + self.format_option_help(form) + self.format_epilog(form)

    def print_help(self, file: TextIOBase | None = None) -> None:
        _say(self.format_help(), file)
