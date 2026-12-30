# Later: Action ArgumentParser(argument_default) ArgumentParser(conflict_handler) ArgumentParser(fromfile_prefix_chars) ArgumentParser(prefix_chars) format_help(formatter) format_usage(formatter)
# What a program is told when it starts. The compiler knows from the calls of `add_argument` which
# attributes the result has: `V` is what a single text becomes, and `B` what the attribute can be
# apart from `None`. Each of them is a property of `Namespace` that is a copy of `_kept` or `_sure`.
import sys
from collections.abc import Callable, Iterable, Sequence
from difflib import get_close_matches
from io import BufferedReader, BufferedWriter, TextIOWrapper
from os.path import basename
from shutil import get_terminal_size
from textwrap import fill, wrap
from typing import Any, Literal, NoReturn

# The text itself, for whoever knows that `V` is `str`.
def Same[V](text: str) -> V: ...

class _Hidden:
    def __repr__(self) -> str:
        return "'==SUPPRESS=='"

    def __str__(self) -> str:
        return "==SUPPRESS=="

SUPPRESS: _Hidden = _Hidden()
OPTIONAL = "?"
ZERO_OR_MORE = "*"
ONE_OR_MORE = "+"
REMAINDER = "..."
PARSER = "A..."

class _Slot:
    def text(self) -> str:
        raise NotImplementedError("this version can't show a namespace with functions in it")

    def is_same(self, other: _Slot) -> bool:
        raise NotImplementedError("this version can't compare namespaces with functions in them")

    def whatever(self) -> Any:
        raise NotImplementedError("this version can't give the value of any argument")

    # These two are for `optparse`: what the help shows for a default, and a default that is a text.
    def as_default(self) -> str | None:
        return None

    def as_text(self) -> str | None:
        return None

class _Held[B](_Slot):
    def __init__(self, value: B | None) -> None:
        self.value = value

    def text(self) -> str:
        return repr(self.value)

    def is_same(self, other: _Slot) -> bool:
        return isinstance(other, _Held) and self.value == other.value

    def whatever(self) -> Any:
        return self.value

    def as_default(self) -> str | None:
        return None if self.value is None else str(self.value)

    def as_text(self) -> str | None:
        value = self.value
        return value if isinstance(value, str) else None

class Namespace:
    def __init__(self) -> None:
        self._all: dict[str, _Slot] = {}
        self._rest: list[str] = []

    def __repr__(self) -> str:
        shown = [f"{name}={slot.text()}" for name, slot in self._all.items() if name.isidentifier()]
        others = [f"{name!r}: {slot.text()}" for name, slot in self._all.items() if not name.isidentifier()]
        if others:
            shown.append("**{" + ", ".join(others) + "}")
        return "Namespace(" + ", ".join(shown) + ")"

    def __eq__(self, other: Namespace) -> bool:
        if len(self._all) != len(other._all):
            return False
        for name, slot in self._all.items():
            if name not in other._all or not slot.is_same(other._all[name]):
                return False
        return True

    def __contains__(self, key: str) -> bool:
        return key in self._all

    def _find(self, name: str) -> _Slot:
        if name not in self._all:
            raise AttributeError(f"'{type(self).__name__}' object has no attribute '{name}'")
        return self._all[name]

    @property
    def _kept[B](self) -> B | None:
        slot = self._find("?")
        if not isinstance(slot, _Held):
            raise AttributeError("?")
        return slot.value

    @property
    def _sure[B](self) -> B:
        slot = self._find("?")
        if not isinstance(slot, _Held) or slot.value is None:
            raise AttributeError("?")
        return slot.value

    def _put[B](self, value: B | None) -> None:
        self._all["?"] = _Held[B](value)

def _attributes_of(space: Namespace) -> dict[str, Any]:
    return {name: slot.whatever() for name, slot in space._all.items()}

def _take_argument(space: Namespace, name: str) -> Any:
    return space._all.pop(name).whatever()

def _take_argument_or(space: Namespace, name: str, other: Any) -> Any:
    return space._all.pop(name).whatever() if name in space._all else other

def _argument(space: Namespace, name: str) -> Any:
    return space._find(name).whatever()

def _argument_or(space: Namespace, name: str, other: Any) -> Any:
    return space._all[name].whatever() if name in space._all else other

def _has_argument(space: Namespace, name: str) -> bool:
    return name in space._all

def _drop_argument(space: Namespace, name: str) -> None:
    space._find(name)
    del space._all[name]

# One attribute of `Namespace(name=value)`.
def _with[B](space: Namespace, name: str, value: B | None) -> Namespace:
    space._all[name] = _Held[B](value)
    return space

class ArgumentTypeError(Exception): pass

class ArgumentError(Exception):
    def __init__(self, argument: _Action | None, message: str) -> None:
        name = None if argument is None else argument._name()
        self.argument_name = name
        self.message = message
        super().__init__(message if name is None else f"argument {name}: {message}")

def _name_of[V](type: Callable[[str], V] | None) -> str:
    return "None" if type is None else getattr(type, "__name__", repr(type))

def _class_of[V](convert: Callable[[str], V]) -> str:
    return type(convert).__name__

class _Action:
    def __init__(self, names: list[str], dest: str | None, nargs: int | str | None, required: bool,
                 help: str | _Hidden | None, metavar: str | tuple[str, ...] | None, deprecated: bool) -> None:
        self.option_strings = names
        self.dest = dest
        self.nargs = nargs
        self.required = required
        self.help = help
        self.metavar = metavar
        self.deprecated = deprecated
        # The rest is only here as text.
        self._choices: list[str] | None = None
        self._type = "None"
        # The class of a type without a name.
        self._unnamed = "NoneType"
        self._default: str | None = "None"
        self._const = "None"
        self._usage = names[0] if names else ""
        self._suggests = True

    def _set_type[V](self, type: Callable[[str], V] | None) -> None:
        self._type = _name_of(type)
        if type is not None:
            self._unnamed = "" if hasattr(type, "__name__") else _class_of(type)

    def _name(self) -> str | None:
        metavar = self.metavar
        if self.option_strings:
            return "/".join(self.option_strings)
        if isinstance(metavar, str):
            return metavar
        if metavar is not None:
            if self.nargs == "+" or self.nargs == "*" and len(metavar) == 2:
                return f"{metavar[0]}[, {metavar[1]}]"
            return ", ".join(metavar)
        if self.dest is None and self._choices:
            return "{" + ",".join(self._choices) + "}"
        return self.dest

    # Puts the default where the result will be.
    def _start(self, space: Namespace) -> None:
        pass

    # Turns the default into what it means, if it is a text and still there.
    def _finish(self, space: Namespace) -> None:
        pass

    # What the texts mean, unless they mean nothing.
    def _read(self, space: Namespace, texts: list[str], option: str) -> _Slot | None:
        return None

    def _act(self, parser: ArgumentParser, space: Namespace, texts: list[str]) -> None:
        pass

    def _set_default(self, slot: _Slot) -> None:
        pass

    def _below(self) -> list[_Action]:
        return []

    def _any_default(self) -> Any:
        return None

    def _convert[V](self, type: Callable[[str], V] | None, text: str) -> V:
        if type is None:
            return Same(text)
        try:
            return type(text)
        except ArgumentTypeError as error:
            raise ArgumentError(self, str(error))
        except (TypeError, ValueError):
            raise ArgumentError(self, f"invalid {_name_of(type)} value: {text!r}")

    def _check[V](self, value: V, choices: list[V] | None) -> V:
        if choices is None or value in choices:
            return value
        texts = self._choices or []
        closest: list[str] = []
        if self._suggests and isinstance(value, str):
            closest = get_close_matches(value, texts, 1)
        hint = f", maybe you meant {closest[0]!r}?" if closest else ""
        shown = ", ".join([repr(text) for text in texts])
        raise ArgumentError(self, f"invalid choice: {str(value)!r}{hint} (choose from {shown})")

    # How many of these arguments an option takes: `A` stands for a text, `O` for an option.
    def _count(self, pattern: str) -> int:
        nargs = self.nargs
        texts = len(pattern) - len(pattern.lstrip("A"))
        if nargs is None and texts > 0:
            return 1
        if nargs == "?":
            return min(texts, 1)
        if nargs == "*" or nargs == "+" and texts > 0:
            return texts
        if nargs == "...":
            return len(pattern)
        if isinstance(nargs, int):
            if len(pattern) >= nargs and "-" not in pattern[:nargs]:
                return nargs
            raise ArgumentError(self, f"expected {nargs} argument{'' if nargs == 1 else 's'}")
        raise ArgumentError(self, "expected one argument" if nargs is None else "expected at least one argument")

    # Whether exactly these can be for an argument without a name. `-` stands for `--`.
    def _fits(self, pattern: str) -> bool:
        nargs = self.nargs
        texts = pattern.count("A")
        if nargs == "...":
            return True
        if nargs == "A...":
            return pattern.lstrip("-").startswith("A")
        if "O" in pattern:
            return False
        if isinstance(nargs, int):
            return texts == nargs
        return nargs == "*" or (texts == 1 if nargs is None else texts <= 1 if nargs == "?" else texts > 0)

# An argument with a value. `read` gets what the attribute was before.
class _Valued[B](_Action):
    def __init__(self, place: _Place, nargs: int | str | None, help: str | _Hidden | None,
                 metavar: str | tuple[str, ...] | None, deprecated: bool, is_hidden: bool, default: B | None,
                 text: str | None, convert: Callable[[_Action, str], B] | None,
                 read: Callable[[_Action, B | None, list[str], str], B | None]) -> None:
        super().__init__(place.names, place.dest, nargs, place.required, help, metavar, deprecated)
        self._first: _Held[B] | None = None if is_hidden else _Held[B](default)
        self._text = text
        self._convert_text = convert
        self._reads = read
        self._default = None if is_hidden else str(default) if text is None else text

    def _start(self, space: Namespace) -> None:
        if self._first is not None and self.dest is not None and self.dest not in space._all:
            space._all[self.dest] = self._first

    def _finish(self, space: Namespace) -> None:
        if (self._text is not None and self._convert_text is not None and self.dest is not None
                and space._all.get(self.dest) is self._first):
            space._all[self.dest] = _Held[B](self._convert_text(self, self._text))

    def _read(self, space: Namespace, texts: list[str], option: str) -> _Slot | None:
        slot = space._all.get(self.dest or "")
        if not texts and not self.option_strings:
            if self.nargs == "?" and self._first is None:
                return None
            if self._text is not None and self._convert_text is not None:
                return _Held[B](self._convert_text(self, self._text))
            if self.nargs == "?" or self.nargs == "*" and self._first is not None and self._first.value is not None:
                return self._first
        return _Held[B](self._reads(self, slot.value if isinstance(slot, _Held) else None, texts, option))

    def _any_default(self) -> Any:
        if self._text is not None:
            return self._text
        return "==SUPPRESS==" if self._first is None else self._first.value

    def _set_default(self, slot: _Slot) -> None:
        if isinstance(slot, _Held):
            self._first = slot
            self._default = str(slot.value)
            self._text = None
            if isinstance(slot.value, str):
                self._text = slot.value

class _Help(_Action):
    def _act(self, parser: ArgumentParser, space: Namespace, texts: list[str]) -> None:
        parser.print_help()
        parser.exit()

class _Version(_Action):
    version = ""

    def _act(self, parser: ArgumentParser, space: Namespace, texts: list[str]) -> None:
        formatter = parser.formatter_class(parser.prog)
        sys.stdout.write(formatter._whole(formatter._paragraph(self.version, 0)))
        parser.exit()

class BooleanOptionalAction: pass

def _file_type(mode: str, bufsize: int, encoding: str | None = None, errors: str | None = None) -> str:
    given = [repr(mode)]
    if bufsize != -1:
        given.append(repr(bufsize))
    if encoding is not None:
        given.append(f"encoding={encoding!r}")
    if errors is not None:
        given.append(f"errors={errors!r}")
    return f"FileType({', '.join(given)})"

# For `type=`: opens the file with this name, for bytes.
class _InputType:
    def __init__(self, mode: str, bufsize: int) -> None:
        self._mode = mode
        self._bufsize = bufsize

    def __call__(self, string: str) -> BufferedReader:
        if string == "-" and isinstance(standard := sys.stdin.buffer, BufferedReader):
            return standard
        try:
            return open(string, "rb", self._bufsize)
        except OSError as e:
            raise ArgumentTypeError(f"can't open '{string}': {e}")

    def __repr__(self) -> str:
        return _file_type(self._mode, self._bufsize)

class _OutputType:
    def __init__(self, mode: str, bufsize: int) -> None:
        self._mode = mode
        self._bufsize = bufsize

    def __call__(self, string: str) -> BufferedWriter:
        if string == "-" and isinstance(standard := sys.stdout.buffer, BufferedWriter):
            return standard
        try:
            if "w" in self._mode:
                return open(string, "wb", self._bufsize)
            return open(string, "ab", self._bufsize) if "a" in self._mode else open(string, "xb", self._bufsize)
        except OSError as e:
            raise ArgumentTypeError(f"can't open '{string}': {e}")

    def __repr__(self) -> str:
        return _file_type(self._mode, self._bufsize)

# The same for texts.
class FileType:
    def __init__(self, mode: str = "r", bufsize: int = -1, encoding: str | None = None,
                 errors: str | None = None) -> None:
        self._mode = mode
        self._bufsize = bufsize
        self._encoding = encoding
        self._errors = errors

    def __call__(self, string: str) -> TextIOWrapper:
        if string == "-":
            if "r" in self._mode:
                return sys.stdin
            if any([c in self._mode for c in "wax"]):
                return sys.stdout
            raise ValueError(f'argument "-" with mode {self._mode!r}')
        try:
            return open(string, self._mode, self._bufsize, self._encoding, self._errors)
        except OSError as e:
            raise ArgumentTypeError(f"can't open '{string}': {e}")

    def __repr__(self) -> str:
        return _file_type(self._mode, self._bufsize, self._encoding, self._errors)

def FileType(mode: Literal["rb", "br"], bufsize: int = -1) -> _InputType:
    return _InputType(mode, bufsize)

def FileType(mode: Literal["wb", "bw", "ab", "ba", "xb", "bx"], bufsize: int = -1) -> _OutputType:
    return _OutputType(mode, bufsize)

# The names of an argument, where its value goes, and whether it has to be there.
class _Place:
    def __init__(self, names: Sequence[str], dest: str | None, nargs: int | str | None, required: bool | None) -> None:
        if not names or len(names) == 1 and not names[0].startswith("-"):
            if names and dest is not None:
                raise TypeError("dest supplied twice for positional argument, did you mean metavar?")
            if required is not None:
                raise TypeError("'required' is an invalid argument for positionals")
            if nargs == 0:
                raise ValueError("nargs for positionals must be != 0")
            self.names: list[str] = []
            self.dest = names[0] if names else dest or ""
            self.required = nargs not in ("?", "*", "...")
            return
        for name in names:
            if not name.startswith("-"):
                raise ValueError(f"invalid option string {name!r}: must start with a character '-'")
        self.names = list(names)
        self.required = required or False
        if dest is None:
            long = [name for name in names if len(name) > 2 and name[1] == "-"]
            wide = [name for name in names if len(name) > 2]
            dest = (long or wide or self.names)[0].lstrip("-")
            if not dest:
                shown = ", ".join([repr(name) for name in names])
                raise TypeError(f"dest= is required for options like {shown}")
            dest = dest.replace("-", "_")
        self.dest = dest

    # For an option that takes no value.
    def flag(self, action: str) -> _Place:
        if not self.names:
            raise ValueError(f"action {action!r} is not valid for positional arguments")
        return self

# What a parser and its groups have in common.
class _Shared:
    def __init__(self) -> None:
        self.actions: list[_Action] = []
        self.options: dict[str, _Action] = {}
        self.defaults: dict[str, _Slot] = {}
        self.exclusive: list[_MutuallyExclusiveGroup] = []
        self.has_numbers = False
        self.suggests = True

class _ActionsContainer:
    # Options go to the first list, and all others to the second one.
    def __init__(self, shared: _Shared, options: list[_Action], others: list[_Action]) -> None:
        self._shared = shared
        self._options = options
        self._others = others

    def _add(self, action: _Action) -> None:
        shared = self._shared
        same = [name for name in action.option_strings if name in shared.options]
        if same:
            raise ArgumentError(action, f"conflicting option string{'s' if len(same) > 1 else ''}: {', '.join(same)}")
        shared.actions.append(action)
        for name in action.option_strings:
            shared.options[name] = action
            shared.has_numbers = shared.has_numbers or _is_number(name)
        (self._options if action.option_strings else self._others).append(action)

    def _keep(self, action: _Action) -> _Action:
        action._suggests = self._shared.suggests
        slot = self._shared.defaults.get(action.dest or "")
        if slot is not None and action._default == "None":
            action._set_default(slot)
        formatter = HelpFormatter("", width=80)
        try:
            formatter._values(action)
        except TypeError:
            raise ValueError("length of metavar tuple does not match nargs")
        formatter._check(action)
        self._add(action)
        return action

    # A single value.
    def add_argument[V, B](
            self, *name_or_flags: str, action: Literal["store"] = "store", nargs: Literal["?"] | None = None,
            const: B | str | None = None, default: B | str | _Hidden | None = None, type: Callable[[str], V] | None = None,
            choices: Iterable[V] | None = None, required: bool | None = None, help: str | _Hidden | None = None,
            metavar: str | tuple[str, ...] | None = None, dest: str | None = None, deprecated: bool = False) -> _Action:
        allowed = None if choices is None else list(choices)
        if const is not None and nargs is None:
            raise ValueError("nargs must be '?' to supply const")
        def read(action: _Action, before: B | None, texts: list[str], option: str) -> B | None:
            if texts:
                return action._check(action._convert(type, texts[0]), allowed)
            return action._convert(type, const) if isinstance(const, str) else const
        first: B | None = None
        text: str | None = None
        if isinstance(default, str):
            text = default
        elif default is not None and not isinstance(default, _Hidden):
            first = default
        new = _Valued[B](_Place(name_or_flags, dest, nargs, required), nargs, help, metavar, deprecated,
                         isinstance(default, _Hidden), first, text, lambda action, text: action._convert(type, text), read)
        new._set_type(type)
        new._const = str(const)
        new._choices = None if allowed is None else [str(choice) for choice in allowed]
        return self._keep(new)

    # A list of them.
    def add_argument[V, B](
            self, *name_or_flags: str, action: Literal["store"] = "store", nargs: int | str,
            default: B | _Hidden | None = None, type: Callable[[str], V] | None = None,
            choices: Iterable[V] | None = None, required: bool | None = None, help: str | _Hidden | None = None,
            metavar: str | tuple[str, ...] | None = None, dest: str | None = None, deprecated: bool = False) -> _Action:
        allowed = None if choices is None else list(choices)
        if nargs == 0:
            raise ValueError("nargs for store actions must be != 0; if you have nothing to store, "
                             "actions such as store true or store const may be more appropriate")
        def read_list(action: _Action, before: B | None, texts: list[str], option: str) -> B | None:
            values = [action._convert(type, text) for text in texts]
            return values if nargs == "..." else [action._check(value, allowed) for value in values]
        new = _Valued[B](_Place(name_or_flags, dest, nargs, required), nargs, help, metavar, deprecated,
                         isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None, read_list)
        new._set_type(type)
        new._choices = None if allowed is None else [str(choice) for choice in allowed]
        return self._keep(new)

    # One more value for a list.
    def add_argument[V, B](
            self, *name_or_flags: str, action: Literal["append"], nargs: Literal[None] = None,
            default: B | _Hidden | None = None, type: Callable[[str], V] | None = None,
            choices: Iterable[V] | None = None, required: bool | None = None, help: str | _Hidden | None = None,
            metavar: str | tuple[str, ...] | None = None, dest: str | None = None, deprecated: bool = False) -> _Action:
        allowed = None if choices is None else list(choices)
        def read_next(action: _Action, before: B | None, texts: list[str], option: str) -> B | None:
            value = action._check(action._convert(type, texts[0]), allowed)
            return [*before, value] if isinstance(before, list) else [value]
        new = _Valued[B](_Place(name_or_flags, dest, None, required), None, help, metavar, deprecated,
                         isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None, read_next)
        new._set_type(type)
        new._choices = None if allowed is None else [str(choice) for choice in allowed]
        return self._keep(new)

    # One more list for a list of lists.
    def add_argument[V, B](
            self, *name_or_flags: str, action: Literal["append"], nargs: int | str,
            default: B | _Hidden | None = None, type: Callable[[str], V] | None = None,
            choices: Iterable[V] | None = None, required: bool | None = None, help: str | _Hidden | None = None,
            metavar: str | tuple[str, ...] | None = None, dest: str | None = None, deprecated: bool = False) -> _Action:
        allowed = None if choices is None else list(choices)
        def read_next_list(action: _Action, before: B | None, texts: list[str], option: str) -> B | None:
            values = [action._check(action._convert(type, text), allowed) for text in texts]
            return [*before, values] if isinstance(before, list) else [values]
        new = _Valued[B](_Place(name_or_flags, dest, nargs, required), nargs, help, metavar, deprecated,
                         isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None, read_next_list)
        new._set_type(type)
        new._choices = None if allowed is None else [str(choice) for choice in allowed]
        return self._keep(new)

    # Several more values for a list.
    def add_argument[V, B](
            self, *name_or_flags: str, action: Literal["extend"], nargs: int | str,
            default: B | _Hidden | None = None, type: Callable[[str], V] | None = None,
            choices: Iterable[V] | None = None, required: bool | None = None, help: str | _Hidden | None = None,
            metavar: str | tuple[str, ...] | None = None, dest: str | None = None, deprecated: bool = False) -> _Action:
        allowed = None if choices is None else list(choices)
        def read_more(action: _Action, before: B | None, texts: list[str], option: str) -> B | None:
            values = [action._check(action._convert(type, text), allowed) for text in texts]
            return [*before, *values] if isinstance(before, list) else values
        new = _Valued[B](_Place(name_or_flags, dest, nargs, required), nargs, help, metavar, deprecated,
                         isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None, read_more)
        new._set_type(type)
        new._choices = None if allowed is None else [str(choice) for choice in allowed]
        return self._keep(new)

    def add_argument[B](
            self, *name_or_flags: str, action: Literal["store_true"], default: B | _Hidden | None = False,
            required: bool | None = None, help: str | _Hidden | None = None, dest: str | None = None,
            deprecated: bool = False) -> _Action:
        return self._keep(_Valued[B](
            _Place(name_or_flags, dest, None, required).flag(action), 0, help, None, deprecated,
            isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None,
            lambda action, before, texts, option: True))

    def add_argument[B](
            self, *name_or_flags: str, action: Literal["store_false"], default: B | _Hidden | None = True,
            required: bool | None = None, help: str | _Hidden | None = None, dest: str | None = None,
            deprecated: bool = False) -> _Action:
        return self._keep(_Valued[B](
            _Place(name_or_flags, dest, None, required).flag(action), 0, help, None, deprecated,
            isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None,
            lambda action, before, texts, option: False))

    def add_argument[B](
            self, *name_or_flags: str, action: Literal["store_const"], const: B | None = None,
            default: B | _Hidden | None = None, required: bool | None = None, help: str | _Hidden | None = None,
            metavar: str | tuple[str, ...] | None = None, dest: str | None = None, deprecated: bool = False) -> _Action:
        new = _Valued[B](
            _Place(name_or_flags, dest, None, required).flag(action), 0, help, metavar, deprecated,
            isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None,
            lambda action, before, texts, option: const)
        new._const = str(const)
        return self._keep(new)

    def add_argument[C, B](
            self, *name_or_flags: str, action: Literal["append_const"], const: C,
            default: B | _Hidden | None = None, required: bool | None = None, help: str | _Hidden | None = None,
            metavar: str | tuple[str, ...] | None = None, dest: str | None = None, deprecated: bool = False) -> _Action:
        new = _Valued[B](
            _Place(name_or_flags, dest, None, required).flag(action), 0, help, metavar, deprecated,
            isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None,
            lambda action, before, texts, option: [*before, const] if isinstance(before, list) else [const])
        new._const = str(const)
        return self._keep(new)

    def add_argument[B](
            self, *name_or_flags: str, action: Literal["count"], default: B | _Hidden | None = None,
            required: bool | None = None, help: str | _Hidden | None = None, dest: str | None = None,
            deprecated: bool = False) -> _Action:
        return self._keep(_Valued[B](
            _Place(name_or_flags, dest, None, required).flag(action), 0, help, None, deprecated,
            isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None,
            lambda action, before, texts, option: before + 1 if isinstance(before, int) else 1))

    # `--color` and `--no-color`
    def add_argument[B](
            self, *name_or_flags: str, action: type[BooleanOptionalAction], default: B | _Hidden | None = None,
            required: bool | None = None, help: str | _Hidden | None = None, dest: str | None = None,
            deprecated: bool = False) -> _Action:
        place = _Place(name_or_flags, dest, None, required).flag("BooleanOptionalAction")
        names: list[str] = []
        opposite: list[str] = []
        for name in place.names:
            names.append(name)
            if len(name) > 2:
                start = "--" if name[1] == "-" else "-"
                no = "no-" if name[1] == "-" else "no"
                if name.startswith(no, len(start)):
                    raise ValueError(f"invalid option name {name!r} for BooleanOptionalAction")
                opposite.append(start + no + name[len(start):])
                names.append(opposite[-1])
        place.names = names
        new = _Valued[B](
            place, 0, help, None, deprecated,
            isinstance(default, _Hidden), None if isinstance(default, _Hidden) else default, None, None,
            lambda action, before, texts, option: option not in opposite)
        new._usage = " | ".join(names)
        return self._keep(new)

    def add_argument(self, *name_or_flags: str, action: Literal["help"], help: str | _Hidden | None = None,
                     dest: str | None = None, deprecated: bool = False) -> _Action:
        new = _Help(_Place(name_or_flags, dest, None, None).flag(action).names, None, 0, False, help, None, deprecated)
        new._default = None
        return self._keep(new)

    def add_argument(self, *name_or_flags: str, action: Literal["version"], version: str,
                     help: str | _Hidden | None = None, dest: str | None = None, deprecated: bool = False) -> _Action:
        new = _Version(_Place(name_or_flags, dest, None, None).flag(action).names, None, 0, False,
                       "show program's version number and exit" if help is None else help, None, deprecated)
        new.version = version
        new._default = None
        return self._keep(new)

    def add_mutually_exclusive_group(self, *, required: bool = False) -> _MutuallyExclusiveGroup:
        group = _MutuallyExclusiveGroup(self, required)
        self._shared.exclusive.append(group)
        return group

    def set_defaults[B](self, **kwargs: B) -> None:
        for name, value in kwargs.items():
            slot = self._shared.defaults[name] = _Held[B](value)
            for action in self._shared.actions:
                if action.dest == name:
                    action._set_default(slot)

class _ArgumentGroup(_ActionsContainer):
    def __init__(self, shared: _Shared, title: str | None, description: str | None) -> None:
        self.title = title
        self.description = description
        self._actions: list[_Action] = []
        super().__init__(shared, self._actions, self._actions)

class _MutuallyExclusiveGroup(_ActionsContainer):
    def __init__(self, around: _ActionsContainer, required: bool) -> None:
        super().__init__(around._shared, around._options, around._others)
        self.required = required
        self._actions: list[_Action] = []

    def _add(self, action: _Action) -> None:
        if action.required:
            raise ValueError("mutually exclusive arguments must be optional")
        super()._add(action)
        self._actions.append(action)

    def add_mutually_exclusive_group(self, *, required: bool = False) -> _MutuallyExclusiveGroup:
        raise ValueError("mutually exclusive groups cannot be nested")

class _SubParsersAction(_Action):
    def __init__(self, dest: str | None, required: bool, help: str | _Hidden | None,
                 metavar: str | tuple[str, ...] | None, prog: str, keep: Callable[[str | None], _Slot]) -> None:
        super().__init__([], dest, "A...", required, help, metavar, False)
        self._prog = prog
        self._keep = keep
        self._names: list[str] = []
        self._choices = self._names
        self._parsers: dict[str, ArgumentParser] = {}
        self._shown: list[_Action] = []
        self._deprecated: list[str] = []

    def add_parser(self, name: str, *, deprecated: bool = False, help: str | _Hidden | None = None,
                   aliases: Sequence[str] = (), prog: str | None = None, usage: str | None = None,
                   description: str | None = None, epilog: str | None = None, parents: Sequence[ArgumentParser] = (),
                   formatter_class: Callable[[str], HelpFormatter] | None = None, add_help: bool = True,
                   allow_abbrev: bool = True, exit_on_error: bool = True, suggest_on_error: bool = True,
                   color: bool = True) -> ArgumentParser:
        for other in [name, *aliases]:
            if other in self._parsers:
                raise ValueError(f"conflicting subparser{'' if other == name else ' alias'}: {other}")
        parser = ArgumentParser(f"{self._prog} {name}" if prog is None else prog, usage, description, epilog, parents,
                                HelpFormatter if formatter_class is None else formatter_class, add_help=add_help, allow_abbrev=allow_abbrev,
                                exit_on_error=exit_on_error, suggest_on_error=suggest_on_error)
        if help is not None:
            shown = f"{name} ({', '.join(aliases)})" if aliases else name
            self._shown.append(_Action([], name, None, False, help, shown, False))
            HelpFormatter("", width=80)._check(self._shown[-1])
        for other in [name, *aliases]:
            self._names.append(other)
            self._parsers[other] = parser
            if deprecated:
                self._deprecated.append(other)
        return parser

    def _start(self, space: Namespace) -> None:
        if self.dest is not None and self.dest not in space._all:
            space._all[self.dest] = self._keep(None)

    def _read(self, space: Namespace, texts: list[str], option: str) -> _Slot | None:
        self._check(texts[0], self._names)
        return None if self.dest is None else self._keep(texts[0])

    def _act(self, parser: ArgumentParser, space: Namespace, texts: list[str]) -> None:
        if texts[0] in self._deprecated:
            parser._warn(f"command '{texts[0]}' is deprecated")
        inner, rest = self._parsers[texts[0]].parse_known_args(texts[1:])
        for name, slot in inner._all.items():
            space._all[name] = slot
        space._rest.extend(rest)

    def _below(self) -> list[_Action]:
        return self._shown

def _squeezed(text: str) -> str:
    for space in "\t\n\x0b\x0c\r":
        text = text.replace(space, " ")
    return " ".join([part for part in text.split(" ") if part]).strip()

def _is_number(text: str) -> bool:
    digits = text[2:] if text.startswith("-.") else text[1:]
    return text.startswith("-") and digits[:1].isdecimal()

# `text % values`, where all values are texts.
def _filled(text: str, values: dict[str, str]) -> str:
    result = ""
    at = 0
    while (start := text.find("%", at)) >= 0:
        result += text[at:start]
        end = text.find(")", start)
        if text.startswith("%", start + 1):
            result += "%"
            at = start + 2
        elif not text.startswith("(", start + 1) or end < 0:
            raise ValueError("incomplete format")
        else:
            value = values[text[start + 2:end]]
            letter = text[end + 1:end + 2]
            if letter != "s" and not (letter == "d" and value.isdecimal()):
                raise NotImplementedError(f"this version can't show {text[start:end + 2]!r}")
            result += value
            at = end + 2
    return result + text[at:]

class HelpFormatter:
    def __init__(self, prog: str, indent_increment: int = 2, max_help_position: int = 24,
                 width: int | None = None) -> None:
        if width is None:
            width = get_terminal_size().columns - 2
        self._prog = prog
        self._step = indent_increment
        self._most = min(max_help_position, max(width - 20, indent_increment * 2))
        self._width: int = width
        self._longest = 0

    # What the other formatters change.
    def _help_of(self, action: _Action) -> str:
        return action.help if isinstance(action.help, str) else ""

    def _split_lines(self, text: str, width: int) -> list[str]:
        return wrap(_squeezed(text), width)

    def _fill_text(self, text: str, width: int, indent: str) -> str:
        return fill(_squeezed(text), width, initial_indent=indent, subsequent_indent=indent)

    def _whole(self, text: str) -> str:
        while "\n\n\n" in text:
            text = text.replace("\n\n\n", "\n\n")
        return text.strip("\n") + "\n" if text else ""

    def _paragraph(self, text: str | None, indent: int) -> str:
        if text is None:
            return ""
        if "%(prog)" in text:
            text = _filled(text, {"prog": self._prog})
        return self._fill_text(text, max(self._width - indent, 11), " " * indent) + "\n\n"

    def _expanded(self, action: _Action) -> str:
        text = self._help_of(action)
        if "%" not in text:
            return text
        metavar = action.metavar
        values = {"prog": self._prog, "nargs": str(action.nargs), "const": action._const, "type": action._type,
                  "required": str(action.required), "help": text, "metavar": str(metavar),
                  "choices": "None" if action._choices is None else ", ".join(action._choices)}
        if action.dest is not None:
            values["dest"] = action.dest
        if action._default is not None:
            values["default"] = action._default
        return _filled(text, values)

    def _check(self, action: _Action) -> None:
        try:
            self._expanded(action)
        except (ValueError, TypeError, KeyError) as error:
            raise ValueError("badly formed help string") from error

    # What stands for the value of an argument without a `metavar`.
    def _value_of(self, action: _Action) -> str:
        if action.option_strings:
            return (action.dest or "").upper()
        return "==SUPPRESS==" if action.dest is None else action.dest

    def _metavars(self, action: _Action, default: str, count: int) -> list[str]:
        metavar = action.metavar
        if isinstance(metavar, str):
            default = metavar
        elif metavar is not None:
            return list(metavar)
        elif action._choices is not None:
            default = "{" + ",".join(action._choices) + "}"
        return [default] * count

    # `N`, `[N]`, `[N ...]` or `N [N ...]`
    def _values(self, action: _Action) -> str:
        default = self._value_of(action)
        nargs = action.nargs
        if nargs == "...":
            return "..."
        count = nargs if isinstance(nargs, int) else 2 if nargs == "+" else 1
        names = self._metavars(action, default, count)
        if nargs == "*" and len(names) == 2:
            return f"[{names[0]} [{names[1]} ...]]"
        if len(names) != count:
            raise TypeError("not all arguments converted during string formatting")
        if nargs is None or isinstance(nargs, int):
            return " ".join(names)
        if nargs == "?":
            return f"[{names[0]}]"
        if nargs == "*":
            return f"[{names[0]} ...]"
        if nargs == "+":
            return f"{names[0]} [{names[1]} ...]"
        if nargs == "A...":
            return f"{names[0]} ..."
        raise ValueError("invalid nargs value")

    def _invocation(self, action: _Action) -> str:
        if not action.option_strings:
            return " ".join(self._metavars(action, self._value_of(action), 1))
        names = ", ".join(action.option_strings)
        return names if action.nargs == 0 else f"{names} {self._values(action)}"

    def _measure(self, action: _Action, indent: int) -> None:
        if not isinstance(action.help, _Hidden):
            self._longest = max(self._longest, len(self._invocation(action)) + indent)
            for below in action._below():
                self._longest = max(self._longest, len(self._invocation(below)) + indent + self._step)

    def _argument(self, action: _Action, indent: int) -> str:
        if isinstance(action.help, _Hidden):
            return ""
        place = min(self._longest + 2, self._most)
        width = place - indent - 2
        text = " " * indent + self._invocation(action)
        first = place
        if action.help and len(text) - indent <= width:
            text = text.ljust(indent + width) + "  "
            first = 0
        else:
            text += "\n"
        if action.help and action.help.strip():
            for line in self._split_lines(self._expanded(action), max(self._width - place, 11)):
                text += " " * first + line + "\n"
                first = place
        elif not text.endswith("\n"):
            text += "\n"
        return text + "".join([self._argument(below, indent + self._step) for below in action._below()])

    def _section(self, group: _ArgumentGroup) -> str:
        text = self._paragraph(group.description, self._step)
        text += "".join([self._argument(action, self._step) for action in group._actions])
        if not text:
            return ""
        return "\n" + ("" if group.title is None else f"{group.title}:\n") + text + "\n"

    def _usage(self, usage: str | None, actions: list[_Action], groups: list[_MutuallyExclusiveGroup],
               start: str = "usage: ") -> str:
        if usage is not None:
            return start + _filled(usage, {"prog": self._prog}) + "\n\n"
        options, others = self._usage_parts(actions, groups)
        usage = " ".join([self._prog, *options, *others])
        if len(start) + len(usage) > self._width:
            indent = len(start) + len(self._prog) + 1
            if len(start) + len(self._prog) <= 0.75 * self._width:
                lines = self._lines([self._prog, *(options or others)], indent, len(start))
                if options:
                    lines += self._lines(others, indent, indent)
            else:
                indent = len(start)
                lines = self._lines(options + others, indent, indent)
                if len(lines) > 1:
                    lines = self._lines(options, indent, indent) + self._lines(others, indent, indent)
                lines.insert(0, self._prog)
            usage = "\n".join(lines)
        return start + usage + "\n\n"

    # Puts as many of the parts in each line as there is room for. Something that is as long as
    # `first` stands in front of the first line already.
    def _lines(self, parts: list[str], indent: int, first: int) -> list[str]:
        lines: list[str] = []
        line: list[str] = []
        size = first - 1
        for part in parts:
            if size + 1 + len(part) > self._width and line:
                lines.append(" " * indent + " ".join(line))
                line = []
                size = indent - 1
            line.append(part)
            size += len(part) + 1
        if line:
            lines.append(" " * indent + " ".join(line))
        if first != indent:
            lines[0] = lines[0][indent:]
        return lines

    # The parts of the usage for the options, and those for all others.
    def _usage_parts(self, actions: list[_Action], groups: list[_MutuallyExclusiveGroup]) -> tuple[list[str], list[str]]:
        left = [action for action in actions if not isinstance(action.help, _Hidden)]
        options: list[str] = []
        others: list[str] = []
        for is_option in (False, True):
            for action in left.copy():
                if action not in left or bool(action.option_strings) != is_option:
                    continue
                left.remove(action)
                group: _MutuallyExclusiveGroup | None = None
                for known in groups:
                    if action in known._actions:
                        group = known
                together = [action]
                if group is not None:
                    more = [other for other in group._actions if other.option_strings and other in left]
                    left = [other for other in left if other not in more]
                    together = [action, *more] if is_option else [*more, action]
                parts = options if is_option else others
                parts.extend(self._usage_of(together, group is not None and group.required))
        return options, others

    def _usage_of(self, actions: list[_Action], required: bool) -> list[str]:
        parts: list[str] = []
        for action in actions:
            if not action.option_strings:
                part = self._values(action)
                if len(actions) > 1 and part.startswith("[") and part.endswith("]"):
                    part = part[1:-1]
            else:
                part = action._usage
                if action.nargs != 0:
                    part += " " + self._values(action)
                if not (action.required or required or len(actions) > 1):
                    part = f"[{part}]"
            parts.append(part)
        if len(actions) > 1:
            parts = [part + " |" for part in parts[:-1]] + parts[-1:]
            parts[0] = ("(" if required else "[") + parts[0]
            parts[-1] += ")" if required else "]"
        return parts

class RawDescriptionHelpFormatter(HelpFormatter):
    def _fill_text(self, text: str, width: int, indent: str) -> str:
        return "".join([indent + line for line in text.splitlines(keepends=True)])

class RawTextHelpFormatter(RawDescriptionHelpFormatter):
    def _split_lines(self, text: str, width: int) -> list[str]:
        return text.splitlines()

class ArgumentDefaultsHelpFormatter(HelpFormatter):
    def _help_of(self, action: _Action) -> str:
        help = super()._help_of(action)
        has_default = action._default is not None and not action.required
        if has_default and "%(default)" not in help and (action.option_strings or action.nargs in ("?", "*")):
            help += " (default: %(default)s)"
        return help

class MetavarTypeHelpFormatter(HelpFormatter):
    def _value_of(self, action: _Action) -> str:
        if action._unnamed:
            raise AttributeError(f"'{action._unnamed}' object has no attribute '__name__'")
        return action._type

# An option as somebody wrote it: what it is, its whole name, `=` if there is one, and its value.
class _Option:
    def __init__(self, action: _Action | None, name: str, sep: str | None = None, value: str | None = None) -> None:
        self.action = action
        self.name = name
        self.sep = sep
        self.value = value

class ArgumentParser(_ActionsContainer):
    def __init__(self, prog: str | None = None, usage: str | None = None, description: str | None = None,
                 epilog: str | None = None, parents: Sequence[ArgumentParser] = (),
                 formatter_class: Callable[[str], HelpFormatter] = HelpFormatter, *, add_help: bool = True,
                 allow_abbrev: bool = True, exit_on_error: bool = True, suggest_on_error: bool = True,
                 color: bool = True) -> None:
        shared = _Shared()
        shared.suggests = suggest_on_error
        others = _ArgumentGroup(shared, "positional arguments", None)
        options = _ArgumentGroup(shared, "options", None)
        super().__init__(shared, options._actions, others._actions)
        self.prog = basename(sys.argv[0]) if prog is None else prog
        self.usage = usage
        self.description = description
        self.epilog = epilog
        self.formatter_class = formatter_class
        self.allow_abbrev = allow_abbrev
        self.exit_on_error = exit_on_error
        self._groups = [others, options]
        self._commands: _SubParsersAction | None = None
        if add_help:
            help = _Help(["-h", "--help"], None, 0, False, "show this help message and exit", None, False)
            help._default = None
            self._add(help)
        for parent in parents:
            self._take_from(parent)

    # Has the arguments of another parser too.
    def _take_from(self, parent: ArgumentParser) -> None:
        places: list[tuple[_Action, _ActionsContainer]] = []
        for group in parent._groups:
            own = [known for known in self._groups if known.title == group.title]
            place = own[0] if own else self.add_argument_group(group.title, group.description)
            places += [(action, place) for action in group._actions]
        for exclusive in parent._shared.exclusive:
            around: _ActionsContainer = self
            for known in parent._groups:
                if known._actions is exclusive._options and known._actions is exclusive._others:
                    around = [own for own in self._groups if own.title == known.title][0]
            twin = around.add_mutually_exclusive_group(required=exclusive.required)
            places += [(action, twin) for action in exclusive._actions]
        for action in parent._shared.actions:
            [place for known, place in places if known is action][-1]._add(action)
        for name, slot in parent._shared.defaults.items():
            self._shared.defaults[name] = slot

    def add_argument_group(self, title: str | None = None, description: str | None = None) -> _ArgumentGroup:
        group = _ArgumentGroup(self._shared, title, description)
        self._groups.append(group)
        return group

    def add_subparsers[B](self, *, title: str | None = None, description: str | None = None, prog: str | None = None,
                          dest: str | None = None, required: bool = False, help: str | _Hidden | None = None,
                          metavar: str | tuple[str, ...] | None = None) -> _SubParsersAction:
        if self._commands is not None:
            raise ValueError("cannot have multiple subparser arguments")
        place = self._others
        if title is not None or description is not None:
            place = self.add_argument_group("subcommands" if title is None else title, description)._actions
        if prog is None:
            formatter = self.formatter_class(self.prog)
            actions = self._shared.actions
            needed = [action for action in actions if action.option_strings and action.required]
            needed += [action for action in actions if not action.option_strings]
            prog = formatter._whole(formatter._usage(None, needed, self._shared.exclusive, "")).strip()
        commands = _SubParsersAction(dest, required, help, metavar, prog, lambda name: _Held[B](name))
        commands._suggests = self._shared.suggests
        self._shared.actions.append(commands)
        place.append(commands)
        self._commands = commands
        return commands

    def get_default(self, dest: str) -> Any:
        for action in self._shared.actions:
            if action.dest == dest and (value := action._any_default()) is not None:
                return value
        return self._shared.defaults[dest].whatever() if dest in self._shared.defaults else None

    def format_usage(self) -> str:
        formatter = self.formatter_class(self.prog)
        return formatter._whole(formatter._usage(self.usage, self._shared.actions, self._shared.exclusive))

    def format_help(self) -> str:
        formatter = self.formatter_class(self.prog)
        for group in self._groups:
            for action in group._actions:
                formatter._measure(action, formatter._step)
        text = formatter._usage(self.usage, self._shared.actions, self._shared.exclusive)
        text += formatter._paragraph(self.description, 0)
        text += "".join([formatter._section(group) for group in self._groups])
        return formatter._whole(text + formatter._paragraph(self.epilog, 0))

    def print_usage(self, file: TextIOWrapper | None = None) -> None:
        (file or sys.stdout).write(self.format_usage())

    def print_help(self, file: TextIOWrapper | None = None) -> None:
        (file or sys.stdout).write(self.format_help())

    def exit(self, status: int = 0, message: str | None = None) -> NoReturn:
        if message:
            sys.stderr.write(message)
        sys.exit(status)

    def error(self, message: str) -> NoReturn:
        self.print_usage(sys.stderr)
        self.exit(2, f"{self.prog}: error: {message}\n")

    def _warn(self, message: str) -> None:
        sys.stderr.write(f"{self.prog}: warning: {message}\n")

    def parse_args(self, args: Sequence[str] | None = None, namespace: Namespace | None = None) -> Namespace:
        space, rest = self.parse_known_args(args, namespace)
        if rest:
            message = f"unrecognized arguments: {' '.join(rest)}"
            if self.exit_on_error:
                self.error(message)
            raise ArgumentError(None, message)
        return space

    def parse_known_args(self, args: Sequence[str] | None = None,
                         namespace: Namespace | None = None) -> tuple[Namespace, list[str]]:
        space = Namespace() if namespace is None else namespace
        for action in self._shared.actions:
            action._start(space)
        for name, slot in self._shared.defaults.items():
            if name not in space._all:
                space._all[name] = slot
        run = _Run(self, sys.argv[1:] if args is None else list(args), space)
        try:
            run.go()
        except ArgumentError as error:
            if not self.exit_on_error:
                raise
            self.error(str(error))
        rest = run.rest + space._rest
        space._rest = []
        return space, rest

    # What a text can mean as an option. An empty list means that it isn't one.
    def _options_for(self, text: str) -> list[_Option]:
        options = self._shared.options
        if not text.startswith("-") or len(text) == 1 and text not in options:
            return []
        if text in options:
            return [_Option(options[text], text)]
        name, sep, value = text.partition("=")
        if sep and name in options:
            return [_Option(options[name], name, sep, value)]
        found: list[_Option] = []
        for option, action in options.items():
            if text[1] != "-" and option == text[:2]:
                found.append(_Option(action, option, "", text[2:]))
            elif self.allow_abbrev and option.startswith(name):
                found.append(_Option(action, option, sep, value) if sep else _Option(action, option))
        if found:
            return found
        if _is_number(text) and not self._shared.has_numbers or " " in text:
            return []
        return [_Option(None, text)]

# One look at the arguments.
class _Run:
    def __init__(self, parser: ArgumentParser, texts: list[str], space: Namespace) -> None:
        self.parser = parser
        self.texts = texts
        self.space = space
        self.rest: list[str] = []
        self.options: dict[int, list[_Option]] = {}
        # What each text is: `O` for an option, `-` for the first `--`, and `A` for any other.
        self.pattern = ""
        self.others = [action for action in parser._shared.actions if not action.option_strings]
        self.seen: list[_Action] = []
        self.given: list[_Action] = []
        self.warned: list[str] = []

    def go(self) -> None:
        shared = self.parser._shared
        for at, text in enumerate(self.texts):
            if "-" in self.pattern:
                self.pattern += "A"
            elif text == "--":
                self.pattern += "-"
            else:
                options = self.parser._options_for(text)
                if options:
                    self.options[at] = options
                self.pattern += "O" if options else "A"
        at = 0
        last = max(self.options, default=-1)
        while at <= last:
            option = at
            while option not in self.options:
                option += 1
            if at != option:
                end = self.take_others(at)
                if end > at:
                    at = end
                    continue
            if at not in self.options:
                self.rest += self.texts[at:option]
                at = option
            at = self.take_option(at)
        self.rest += self.texts[self.take_others(at):]
        missing: list[str] = []
        for action in shared.actions:
            if action not in self.seen:
                if action.required:
                    missing.append(action._name() or "None")
                else:
                    action._finish(self.space)
        if missing:
            raise ArgumentError(None, f"the following arguments are required: {', '.join(missing)}")
        for group in shared.exclusive:
            if group.required and not any([action in self.given for action in group._actions]):
                names = [action._name() or "None" for action in group._actions if not isinstance(action.help, _Hidden)]
                raise ArgumentError(None, f"one of the arguments {' '.join(names)} is required")

    def take(self, action: _Action, texts: list[str], option: str) -> None:
        self.seen.append(action)
        slot = action._read(self.space, texts, option)
        if option or texts:
            self.given.append(action)
            for group in self.parser._shared.exclusive:
                if action in group._actions:
                    for other in group._actions:
                        if other is not action and other in self.given:
                            raise ArgumentError(action, f"not allowed with argument {other._name()}")
        if slot is not None and action.dest is not None:
            self.space._all[action.dest] = slot
        action._act(self.parser, self.space, texts)

    def warn(self, name: str, what: str) -> None:
        if name not in self.warned:
            self.parser._warn(f"{what} '{name}' is deprecated")
            self.warned.append(name)

    # Takes the option here and its values. Returns where that ends.
    def take_option(self, start: int) -> int:
        found = self.options[start]
        if len(found) > 1:
            names = ", ".join([option.name for option in found])
            raise ArgumentError(None, f"ambiguous option: {self.texts[start]} could match {names}")
        name, sep, value = found[0].name, found[0].sep, found[0].value
        action = found[0].action
        if action is None:
            self.rest.append(self.texts[start])
            return start + 1
        taken: list[tuple[_Action, list[str], str]] = []
        end = start + 1
        while True:
            if value is None:
                count = action._count(self.pattern[start + 1:])
                end = start + 1 + count
                taken.append((action, self.texts[start + 1:end], name))
                break
            count = action._count("A")
            if count == 1:
                taken.append((action, [value], name))
                break
            if name[1] == "-" or value == "" or sep or value[0] == "-":
                raise ArgumentError(action, f"ignored explicit argument {value!r}")
            # `-xyz` can be `-x -y -z`.
            taken.append((action, [], name))
            name = "-" + value[0]
            next = self.parser._shared.options.get(name)
            if next is None:
                self.rest.append("-" + value)
                break
            action = next
            if len(value) == 1:
                sep = value = None
            elif value[1] == "=":
                sep, value = "=", value[2:]
            else:
                sep, value = "", value[1:]
        for action, texts, name in taken:
            if action.deprecated:
                self.warn(name, "option")
            self.take(action, texts, name)
        return end

    # Gives as many texts as possible to the arguments without a name.
    def take_others(self, start: int) -> int:
        counts = self.counts_for(start)
        for action, count in zip(self.others, counts):
            texts = self.texts[start:start + count]
            pattern = self.pattern[start:start + count]
            if action.nargs != "..." and "-" in pattern and (action.nargs != "A..." or pattern[0] == "-"):
                del texts[pattern.index("-")]
            start += count
            if texts and action.deprecated:
                self.warn(action.dest or "", "argument")
            self.take(action, texts, "")
        self.others = self.others[len(counts):]
        return start

    def counts_for(self, start: int) -> list[int]:
        pattern = self.pattern[start:]
        for size in range(len(self.others), 0, -1):
            counts = self.split(self.others[:size], pattern)
            if counts is not None:
                if pattern[sum(counts):].startswith("O"):
                    while counts and counts[-1] == 0:
                        counts.pop()
                return counts
        return []

    # How many texts each of them gets. The first ones get as many as possible.
    def split(self, actions: list[_Action], pattern: str) -> list[int] | None:
        if not actions:
            return []
        for count in range(len(pattern), -1, -1):
            if actions[0]._fits(pattern[:count]):
                more = self.split(actions[1:], pattern[count:])
                if more is not None:
                    return [count, *more]
        return None
