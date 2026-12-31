# Later: defaultaction filters onceregistry warn(skip_file_prefixes)
# The compiler adds the place of each call of `warn`, and the line of code there.
import codecs
import re
import sys
from collections.abc import Callable
from linecache import getline
from typing import Literal, TextIO

def RefuseLater(allowed: bool, text: str) -> None: ...

def RefuseValue(allowed: bool, text: str) -> None: ...

# What was shown before, with its place. Python shows it once.
_shown: set[tuple[str, str, type[Warning], int]] = set()
# What says how to treat a warning, if the program has rules of its own for that.
_decide: Callable[[Warning, str, int, str | None], str] | None = None
# What gets a warning in place of the standard way to show it.
_receive: Callable[[Warning, str, int, str | None, object], None] | None = None

def _show(warning: Warning, source: object, _file: str, _line: int, _code: str, _module: str) -> None:
    if not _line:
        # It is about the caller, so the compiler gives the whole place as one text.
        RefuseLater(_file != "", "a warning about the caller, which is a function of the library, is not supported yet")
        _file, line, _, _, _module = _file.split("\0")
        _line = int(line)
        _code = getline(_file, _line)
    action = _usual(warning, _module) if _decide is None else _decide(warning, _file, _line, _module)
    if action == "ignore":
        return
    if action == "error":
        raise warning
    if action not in ("always", "all"):
        text, kind = str(warning), type(warning)
        here = (_file, text, kind, _line)
        # These show it once for all lines of a file.
        whole = (_file, text, kind, -1)
        if here in _shown or action != "default" and whole in _shown:
            return
        _shown.add(here)
        if action != "default":
            _shown.add(whole)
    if _receive is None:
        _write(_text_of(warning, type(warning).__name__, _file, _line, _code, source))
    else:
        _receive(warning, _file, _line, _module, source)

def _usual(warning: Warning, module: str | None) -> str:
    if isinstance(warning, (PendingDeprecationWarning, ImportWarning, ResourceWarning)):
        return "ignore"
    return "ignore" if isinstance(warning, DeprecationWarning) and module != "__main__" else "default"

def _write(text: str) -> None:
    try:
        sys.stderr.write(text)
    except OSError:
        # Nobody can see it then, which is what Python says too.
        pass

def _text_of(message: Warning | str, kind: str, file: str, line: int, code: str, source: object = None) -> str:
    text = f"{file if line < 0 else f'{file}:{line}'}: {kind}: {message}\n"
    code = code.strip()
    if code:
        text += f"  {code}\n"
    return text if source is None else f"{text}{kind}: Enable tracemalloc to get the object allocation traceback\n"

def warn(
    message: str, *, stacklevel: int = 1, source: object = None,
    _file: str, _line: int, _code: str, _module: str,
) -> None:
    _show(UserWarning(message), source, _file, _line, _code, _module)

def warn(
    message: str, category: type[Warning] | None, stacklevel: int = 1, source: object = None, *,
    _file: str, _line: int, _code: str, _module: str,
) -> None:
    warning = UserWarning(message) if category is None else category(message)
    _show(warning, source, _file, _line, _code, _module)

def warn(
    message: Warning, category: type[Warning] | None = None, stacklevel: int = 1, source: object = None, *,
    _file: str, _line: int, _code: str, _module: str,
) -> None:
    _show(message, source, _file, _line, _code, _module)

# Warns about something in the code of the library, which has no lines that a program can see.
def _show_from(warning: Warning, file: str) -> None:
    _show(warning, None, file, -1, "", file)

# Warns about the call of a function of the library, whose place the compiler gives it.
def _warned_here(warning: Warning, place: str) -> None:
    _show(warning, None, place, 0, "", "")

def _deprecated_here(text: str, place: str) -> None:
    _show(DeprecationWarning(text), None, place, 0, "", "")

# What `@deprecated` does at the start of a function.
def _deprecated(text: str, place: str, category: type[Warning] = DeprecationWarning) -> None:
    _show(category(text), None, place, 0, "", "")

# A module that nobody gave. With `None` in its place Python shows nothing at all.
_NO_MODULE = "\0"

def warn_explicit(
    message: str, category: type[Warning], filename: str, lineno: int, module: str | None = _NO_MODULE,
    registry: Literal[None] = None, module_globals: Literal[None] = None, source: object = None,
) -> None:
    warn_explicit(category(message), category, filename, lineno, module, source=source)

def warn_explicit(
    message: Warning, category: type[Warning] | None, filename: str, lineno: int, module: str | None = _NO_MODULE,
    registry: Literal[None] = None, module_globals: Literal[None] = None, source: object = None,
) -> None:
    if module is None:
        return
    name = None if module == _NO_MODULE else module
    decide = _by_rules if _decide is None else _decide
    action = decide(message, filename, lineno, name)
    if action == "error":
        raise message
    if action == "once":
        whole = ("", str(message), type(message), -1)
        if whole in _once:
            return
        _once.add(whole)
    if action != "ignore":
        receive = _hand_on if _receive is None else _receive
        receive(message, filename, lineno, name, source)

# What `warn_explicit` showed for a rule that says `once`.
_once: set[tuple[str, str, type[Warning], int]] = set()

class _Rule:
    def __init__(
        self, action: str, category: type[Warning], lineno: int = 0, message: str = "", module: str = "",
    ) -> None:
        self.action = action
        self.category = category
        self.lineno = lineno
        self._message = message.lower()
        self._module = module

    def fits(self, warning: Warning, file: str, line: int, module: str | None) -> bool:
        if not isinstance(warning, self.category) or self.lineno not in (0, line):
            return False
        return self._fits_text(str(warning)) and self._fits_module(file, module)

    def _fits_text(self, text: str) -> bool:
        return text.lower().startswith(self._message)

    def _fits_module(self, file: str, module: str | None) -> bool:
        if not self._module or module is not None:
            return not self._module or module == self._module
        path, name = _names_of(file)
        return (path or "<unknown>") == self._module or name == self._module or name.endswith("." + self._module)

class _PatternRule(_Rule):
    def __init__(self, action: str, category: type[Warning], lineno: int, message: str, module: str) -> None:
        super().__init__(action, category, lineno)
        self._text = re.compile(message, re.IGNORECASE)
        self._name = re.compile(module)
        self._has_name = module != ""

    def _fits_text(self, text: str) -> bool:
        return self._text.match(text) is not None

    def _fits_module(self, file: str, module: str | None) -> bool:
        if not self._has_name:
            return True
        return _is_file_of(self._name, file) if module is None else self._name.match(module) is not None

# The path of a file without the end that those of Python have, and the name that it has as a module.
def _names_of(file: str) -> tuple[str, str]:
    if sys.platform != "win32":
        path = file.removesuffix(".py")
        return path, (path if path == file else path.removesuffix("/__init__")).replace("/", ".")
    path = file[:-3] if file[-3:].lower() == ".py" else file
    name = (file[:-4] if file[-4:].lower() == ".pyw" else path).replace("\\", "/")
    if name != file.replace("\\", "/") and name[-9:].lower() == "/__init__":
        name = name[:-9]
    return path, name.replace("/", ".")

def _is_file_of(pattern: re.Pattern[str], file: str) -> bool:
    if not file:
        return pattern.match("<unknown>") is not None
    if file[0] == "<" and file[-1] == ">":
        return pattern.match(file) is not None
    path, name = _names_of(file)
    if pattern.match(path):
        return True
    at = 0
    while pattern.match(name, at) is None:
        at = name.find(".", at) + 1
        if not at:
            return False
    return True

# The first one that fits counts.
_rules: list[_Rule] = [
    _Rule("default", DeprecationWarning, module="__main__"),
    _Rule("ignore", DeprecationWarning),
    _Rule("ignore", PendingDeprecationWarning),
    _Rule("ignore", ImportWarning),
    _Rule("ignore", ResourceWarning),
]

def _by_rules(warning: Warning, file: str, line: int, module: str | None) -> str:
    for rule in _rules:
        if rule.fits(warning, file, line, module):
            return rule.action
    return "default"

# Whatever was shown before can be shown again with other rules.
def _rules_change() -> None:
    global _decide
    _decide = _by_rules
    _shown.clear()

def _add_rule(rule: _Rule, is_last: bool) -> None:
    _rules_change()
    _rules.insert(len(_rules) if is_last else 0, rule)

def simplefilter(
    action: str, category: type[Warning] = Warning, lineno: int = 0, append: bool = False,
) -> None:
    if action not in _ACTIONS:
        raise ValueError(f"invalid action: {action!r}")
    RefuseValue(lineno >= 0, "lineno must be an int >= 0")
    _add_rule(_Rule(action, category, lineno), append)

_ACTIONS = ("always", "all", "ignore", "module", "once", "error", "default")

def filterwarnings(
    action: str, message: str = "", category: type[Warning] = Warning, module: str = "", lineno: int = 0,
    append: bool = False,
) -> None:
    if action not in _ACTIONS:
        raise ValueError(f"invalid action: {action!r}")
    RefuseValue(lineno >= 0, "lineno must be an int >= 0")
    _add_rule(_PatternRule(action, category, lineno, message, module), append)

_KINDS: tuple[type[Warning], ...] = (
    Warning, UserWarning, DeprecationWarning, PendingDeprecationWarning, SyntaxWarning, RuntimeWarning, FutureWarning,
    ImportWarning, UnicodeWarning, BytesWarning, ResourceWarning, EncodingWarning,
)

# Adds the rule of one option such as `error::DeprecationWarning`, or returns what is wrong with it.
def _set_option(option: str) -> str:
    parts = [part.strip() for part in option.split(":")]
    if len(parts) > 5:
        return f"too many fields (max 5): {option!r}"
    given, message, kind, module, line = parts + [""] * (5 - len(parts))
    actions = [name for name in ("default", *_ACTIONS) if name.startswith(given)]
    if not actions:
        return f"invalid action: {given!r}"
    RefuseLater("." not in kind, "a category from a module in `PYTHONWARNINGS` is not supported yet")
    categories = [category for category in _KINDS if category.__name__ == (kind or "Warning")]
    if not categories:
        return f"unknown warning category: {kind!r}"
    is_pattern = any(len(text) > 1 and text[0] == text[-1] == "/" for text in (message, module))
    RefuseLater(not is_pattern, "a pattern in `PYTHONWARNINGS` is not supported yet")
    # This is small, and `int` isn't.
    number = 0
    for digit in line.removeprefix("-"):
        if not "0" <= digit <= "9":
            return f"invalid lineno {line!r}"
        number = min(number * 10 + ord(digit) - 48, 1 << 40)
    if line.startswith("-") and number > 0:
        return f"invalid lineno {line}"
    _add_rule(_Rule(actions[0], categories[0], number, message, module), False)
    return ""

for _option in sys.warnoptions:
    if _problem := _set_option(_option):
        _write(f"Invalid -W option ignored: {_problem}\n")

def resetwarnings() -> None:
    _rules_change()
    _rules.clear()

class WarningMessage:
    def __init__(
        self, message: Warning, category: type[Warning], filename: str, lineno: int, file: TextIO | None = None,
        line: str | None = None, source: object = None, module: str | None = None,
    ) -> None:
        self.message = message
        self.category = category
        self.filename = filename
        self.lineno = lineno
        self.file = file
        self.line = line
        self.source = source
        self.module = module

    def __str__(self) -> str:
        return (
            f"{{message : {self.message!r}, category : {self.category.__name__!r}, module : {self.module!r}, "
            f"filename : {self.filename!r}, lineno : {self.lineno}, line : {self.line!r}}}"
        )

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self}>"

def WarningMessage(
    message: str, category: type[Warning], filename: str, lineno: int, file: TextIO | None = None,
    line: str | None = None, source: object = None, module: str | None = None,
) -> WarningMessage:
    RefuseLater(False, "a `WarningMessage` of a text is not supported yet; the warning itself works")
    return WarningMessage(category(message), category, filename, lineno, file, line, source, module)

def formatwarning(
    message: Warning | str, category: type[Warning], filename: str, lineno: int, line: str | None = None,
) -> str:
    code = getline(filename, lineno) if line is None else line
    return _text_of(message, category.__name__, filename, lineno, code)

def showwarning(
    message: Warning | str, category: type[Warning], filename: str, lineno: int, file: TextIO | None = None,
    line: str | None = None,
) -> None:
    if _log is None:
        text = _formatwarning(message, category, filename, lineno, line)
        if file is None:
            _write(text)
        else:
            file.write(text)
    elif isinstance(message, Warning):
        _log.append(WarningMessage(message, category, filename, lineno, file, line))
    else:
        RefuseLater(isinstance(message, Warning), "recording a text that is no warning is not supported yet")

# What stands for the two functions above as long as the program sets nothing else.
class _StandardShow:
    def __call__(
        self, message: Warning, category: type[Warning], filename: str, lineno: int, file: TextIO | None,
        line: str | None,
    ) -> None:
        showwarning(message, category, filename, lineno, file, line)

class _StandardFormat:
    def __call__(
        self, message: Warning | str, category: type[Warning], filename: str, lineno: int, line: str | None,
    ) -> str:
        return formatwarning(message, category, filename, lineno, line)

_standard_show = _StandardShow()
_standard_format = _StandardFormat()
_showwarning: Callable[[Warning, type[Warning], str, int, TextIO | None, str | None], None] = _standard_show
_formatwarning: Callable[[Warning | str, type[Warning], str, int, str | None], str] = _standard_format
# Where `catch_warnings` puts what it records.
_log: list[WarningMessage] | None = None

def _hand_on(warning: Warning, file: str, line: int, module: str | None, source: object) -> None:
    kind = type(warning)
    if _showwarning is not _standard_show:
        _showwarning(warning, kind, file, line, None, None)
    elif _log is not None:
        _log.append(WarningMessage(warning, kind, file, line, None, None, source, module))
    elif _formatwarning is not _standard_format:
        _write(_formatwarning(warning, kind, file, line, None))
    else:
        _write(_text_of(warning, kind.__name__, file, line, getline(file, line), source))

def _current_show() -> Callable[[Warning, type[Warning], str, int, TextIO | None, str | None], None]:
    return _showwarning

def _set_showwarning(
    show: Callable[[Warning, type[Warning], str, int, TextIO | None, str | None], None]
) -> None:
    global _showwarning, _receive
    _showwarning, _receive = show, _hand_on

def _set_formatwarning(show: Callable[[Warning | str, type[Warning], str, int, str | None], str]) -> None:
    global _formatwarning, _receive
    _formatwarning, _receive = show, _hand_on

class _CaughtWarnings:
    _is_recording = False

    def __init__(
        self, action: str | None, category: type[Warning], lineno: int, append: bool,
    ) -> None:
        self._action = action
        self._category = category
        self._lineno = lineno
        self._append = append
        self._is_entered = False
        self._rules: list[_Rule] = []
        self._log: list[WarningMessage] | None = None
        self._show = _showwarning

    def __repr__(self) -> str:
        return "catch_warnings(record=True)" if self._is_recording else "catch_warnings()"

    def _enter(self) -> None:
        if self._is_entered:
            raise RuntimeError(f"Cannot enter {self!r} twice")
        self._is_entered = True
        self._rules, self._log, self._show = _rules[:], _log, _showwarning
        _rules_change()

    def _filter(self) -> None:
        if self._action is not None:
            simplefilter(self._action, self._category, self._lineno, self._append)

    def __exit__(self, *error: object) -> None:
        global _log
        if not self._is_entered:
            raise RuntimeError(f"Cannot exit {self!r} without entering first")
        _rules[:] = self._rules
        _log = self._log
        _set_showwarning(self._show)
        _rules_change()

class _RecordedWarnings(_CaughtWarnings):
    _is_recording = True

    def __enter__(self) -> list[WarningMessage]:
        global _log
        self._enter()
        log: list[WarningMessage] = []
        _log = log
        _set_showwarning(_standard_show)
        self._filter()
        return log

class catch_warnings(_CaughtWarnings):
    def __init__(
        self, *, record: Literal[False] = False, module: Literal[None] = None, action: str | None = None,
        category: type[Warning] = Warning, lineno: int = 0, append: bool = False,
    ) -> None:
        super().__init__(action, category, lineno, append)

    def __enter__(self) -> None:
        self._enter()
        self._filter()

def catch_warnings(
    *, record: Literal[True], module: Literal[None] = None, action: str | None = None, category: type[Warning] = Warning,
    lineno: int = 0, append: bool = False,
) -> _RecordedWarnings:
    return _RecordedWarnings(action, category, lineno, append)
