# Later: traceback.tb_lasti frame.f_back frame.f_builtins frame.f_globals frame.f_lasti frame.f_lineno frame.f_locals frame.f_trace frame.clear code.co_argcount code.co_code code.co_consts code.co_firstlineno code.co_flags code.co_names code.co_qualname code.co_varnames
# Windows: OSError.winerror
# The exceptions that Python has built in. A program that mentions one starts with this code.
from typing import Any, Self

class BaseException:
    _text: str
    _args: str | None
    _cause: BaseException | None
    _context: BaseException | None
    _is_quiet: bool
    _place: int
    _trace: list[int] | None
    # Only programs that look at them have these. The last one says for how many places in the
    # traceback the one before it has objects.
    _notes: list[str] | None = None
    _calls: _traceback | None = None
    _count: int = 0
    _arguments: tuple[Any, ...] | None = None
    _shows_later: bool = False

    def __init__(self) -> None:
        self._text = ""
        self._args = ""
        self._cause = None
        self._context = None
        self._is_quiet = False
        self._place = 0
        self._trace = None

    # The first lines of both are only there if some exception has arguments that can change. Then
    # its texts are made when somebody looks.
    def __str__(self) -> str:
        self._make_texts(False)
        return self._text

    def __repr__(self) -> str:
        self._make_texts(True)
        args = self._args
        return type(self).__name__ + "(" + (repr(self._text) if args is None else args) + ")"

    def _make_texts(self, is_repr: bool) -> None:
        values = self._arguments
        if not self._shows_later or values is None:
            return
        if not is_repr and len(values) == 1 and not isinstance(self, KeyError):
            self._text = str(values[0])
            return
        self._args = ", ".join([repr(one) for one in values])
        self._text = self._args if len(values) < 2 else f"({self._args})"

    @property
    def __cause__(self) -> BaseException | None:
        return self._cause

    @__cause__.setter
    def __cause__(self, value: BaseException | None) -> None:
        self._cause = value
        self._is_quiet = True

    @property
    def __context__(self) -> BaseException | None:
        return self._context

    @__context__.setter
    def __context__(self, value: BaseException | None) -> None:
        self._context = value

    @property
    def __suppress_context__(self) -> bool:
        return self._is_quiet

    @__suppress_context__.setter
    def __suppress_context__(self, value: bool) -> None:
        self._is_quiet = value

    @property
    def __notes__(self) -> list[str]:
        notes = self._notes
        if notes is None:
            error = AttributeError(f"'{type(self).__name__}' object has no attribute '__notes__'")
            ErrorNear(error, "__notes__", "__ne__")
            raise error
        return notes

    @__notes__.setter
    def __notes__(self, value: list[str]) -> None:
        self._notes = value

    @__notes__.deleter
    def __notes__(self) -> None:
        self.__notes__
        self._notes = None

    def add_note(self, note: str, /) -> None:
        if self._notes is None:
            self._notes = []
        self._notes.append(note)

    @property
    def __traceback__(self) -> _traceback | None:
        count = ErrorPlaces(self)
        if count < self._count:
            self._calls = None
            self._count = 0
        while self._count < count:
            self._calls = _calls_at(ErrorPlace(self, self._count), self._calls)
            self._count += 1
        return self._calls

    @__traceback__.setter
    def __traceback__(self, value: _traceback | None) -> None:
        places: list[int] = []
        call = value
        while call is not None:
            places.append(call._place)
            call = call._next
        ErrorForgets(self, 0)
        for place in reversed(places):
            ErrorPasses(self, place)
        self._calls = value
        self._count = len(places)

    def with_traceback(self, tb: _traceback | None, /) -> Self:
        self.__traceback__ = tb
        return self

    # A program that only gives texts to its exceptions gets this from the compiler.
    @property
    def args(self) -> tuple[Any, ...]:
        self._take_parts()
        values = self._arguments
        if values is None:
            shown = self._args
            is_known = shown is not None or not isinstance(self, UnicodeError)
            RefuseLater(is_known, "the `args` of this exception are not supported yet")
            values = (self._text,) if shown is None else tuple(_values_in(shown))
            self._arguments = values
        return values

    def _take_parts(self) -> None:
        if self._arguments is None and isinstance(self, UnicodeDecodeError):
            self._arguments = (self.encoding, self.object, self.start, self.end, self.reason)

    @args.setter
    def args(self, value: tuple[Any, ...]) -> None:
        has_parts = isinstance(self, (OSError, UnicodeError, SystemExit))
        RefuseLater(not has_parts, "changing the `args` of an exception with other attributes is not supported yet")
        self._arguments = value
        self._shows_later = True

def RefuseLater(allowed: bool, text: str) -> None: ...
def BytesOf(text: str, is_utf8: int) -> bytes: ...

# The runtime only says how `repr` shows the arguments of its own exceptions.
def _values_in(shown: str) -> list[Any]:
    values: list[Any] = []
    at = 0
    while at < len(shown):
        value, at = _value_at(shown, at)
        values.append(value)
        at += 2
    return values

def _value_at(shown: str, at: int) -> tuple[Any, int]:
    if shown[at] in "'\"":
        return _quoted_at(shown, at)
    end = at + 1
    if shown[at] == "(":
        parts: list[Any] = []
        while shown[end] != ")":
            part, end = _value_at(shown, end)
            parts.append(part)
            end += {",)": 1, ", ": 2}.get(shown[end:end + 2], 0)
        return tuple(parts), end + 1
    while end < len(shown) and shown[end] not in ",)":
        end += 1
    word = shown[at:end]
    if word in ("True", "False", "None"):
        return {"True": True, "False": False}.get(word), end
    if word.removeprefix("-").isdecimal():
        return int(word), end
    is_float = word.removeprefix("-").replace(".", "").replace("e-", "").replace("e+", "").isdecimal()
    RefuseLater(is_float, "the `args` of an exception that Python raised with this value are not supported yet")
    return float(word), end

def ErrorPlaces(error: BaseException) -> int: ...
def ErrorPlace(error: BaseException, index: int) -> int: ...
def ErrorPasses(error: BaseException, place: int) -> None: ...
def ErrorForgets(error: BaseException, left: int) -> None: ...
def ErrorNear(error: BaseException, name: str, names: str) -> None: ...
def ErrorTrace(error: BaseException) -> str: ...

class _code:
    def __init__(self, _filename: str, _name: str) -> None:
        self._filename = _filename
        self._name = _name

    @property
    def co_filename(self) -> str:
        return self._filename

    @property
    def co_name(self) -> str:
        return self._name

class _frame:
    def __init__(self, _code: _code) -> None:
        self._code = _code

    @property
    def f_code(self) -> _code:
        return self._code

# A call on the way from where an exception was handled to where it was raised.
class _traceback:
    def __init__(self, _place: int, _shown_call: str, _next: _traceback | None) -> None:
        self._place = _place
        self._shown_call = _shown_call
        self._next = _next
        lines = [line for line in _shown_call.splitlines() if line.startswith('  File "')]
        whole, _, name = lines[-1].rpartition(", in ")
        file, _, number = whole.rpartition(", line ")
        self._line = int(number)
        self._frame = _frame(_code(file[8:-1], name))

    @property
    def tb_frame(self) -> _frame:
        return self._frame

    @property
    def tb_lineno(self) -> int:
        return self._line

    @property
    def tb_next(self) -> _traceback | None:
        return self._next

    @tb_next.setter
    def tb_next(self, value: _traceback | None) -> None:
        RefuseLater(value is self._next, "changing `tb_next` is not supported yet")

# The calls at one place of a traceback, which can be several if some of them are in the code of
# others. The highest bits of a place can say which of them is meant.
def _calls_at(place: int, next: _traceback | None) -> _traceback | None:
    index = 1
    while True:
        one = place + (index << 56)
        error = BaseException()
        ErrorPasses(error, one)
        text = ErrorTrace(error).removeprefix("Traceback (most recent call last):\n").removesuffix("BaseException\n")
        if not text:
            return next
        next = _traceback(one, text, next)
        index += 1

class Exception(BaseException): pass
class KeyboardInterrupt(BaseException): pass
class GeneratorExit(BaseException): pass
class ArithmeticError(Exception): pass
class FloatingPointError(ArithmeticError): pass
class OverflowError(ArithmeticError): pass
class ZeroDivisionError(ArithmeticError): pass
class AssertionError(Exception): pass
class AttributeError(Exception): pass
class BufferError(Exception): pass
class EOFError(Exception): pass
class ImportError(Exception): pass
class ModuleNotFoundError(ImportError): pass
class ImportCycleError(ImportError): pass
class LookupError(Exception): pass
class IndexError(LookupError): pass
class KeyError(LookupError): pass
class MemoryError(Exception): pass
class NameError(Exception): pass
class UnboundLocalError(NameError): pass
def RefuseLater(allowed: bool, text: str) -> None: ...

class OSError(Exception):
    # The system says "[Errno 2] No such file or directory: 'path'", or "[WinError 2] ..." with a
    # number of Windows. Of what a program raises itself, none of this is known.
    @property
    def errno(self) -> int | None:
        number, is_known, _ = (self._args or "").partition(", ")
        return int(number) if is_known else None

    @property
    def strerror(self) -> str | None:
        _, is_known, text = (self._args or "").partition(", ")
        return _quoted_at(text, 0)[0] if is_known else None

    @property
    def winerror(self) -> int | None:
        start, _, rest = self._text.partition(" ")
        return int(rest.partition("]")[0]) if start == "[WinError" and self._args else None

    @property
    def filename(self) -> str | None:
        what = self.strerror
        if what is None:
            return None
        # After the number and the text comes a path as `repr` shows it, and maybe another one.
        start = self._text.find("] ") + len(what) + 4
        if start >= len(self._text):
            return None
        is_text = self._text[start] in "'\""
        RefuseLater(is_text, "the `filename` of an error is only supported yet if it is a `str`")
        return _quoted_at(self._text, start)[0]

# The text that `repr` shows at a place, and where that ends.
def _quoted_at(shown: str, start: int) -> tuple[str, int]:
    text = ""
    at = start + 1
    while at < len(shown) and shown[at] != shown[start]:
        letter = shown[at]
        if letter == "\\":
            at += 1
            letter = shown[at]
            size = {"x": 2, "u": 4, "U": 8}.get(letter, 0)
            if size > 0:
                letter = chr(int(shown[at + 1:at + 1 + size], 16))
                at += size
            else:
                letter = {"n": "\n", "r": "\r", "t": "\t"}.get(letter, letter)
        text += letter
        at += 1
    return text, at + 1

class BlockingIOError(OSError): pass
class ChildProcessError(OSError): pass
class ConnectionError(OSError): pass
class BrokenPipeError(ConnectionError): pass
class ConnectionAbortedError(ConnectionError): pass
class ConnectionRefusedError(ConnectionError): pass
class ConnectionResetError(ConnectionError): pass
class FileExistsError(OSError): pass
class FileNotFoundError(OSError): pass
class InterruptedError(OSError): pass
class IsADirectoryError(OSError): pass
class NotADirectoryError(OSError): pass
class PermissionError(OSError): pass
class ProcessLookupError(OSError): pass
class TimeoutError(OSError): pass
class ReferenceError(Exception): pass
class RuntimeError(Exception): pass
class NotImplementedError(RuntimeError): pass
class PythonFinalizationError(RuntimeError): pass
class RecursionError(RuntimeError): pass
class StopIteration(Exception): pass
class SystemExit(BaseException):
    @property
    def code(self) -> int | str | None:
        given = self._args
        if given is None:
            return self._text
        if given == "" or given == "None":
            return None
        return int(given)
class StopAsyncIteration(Exception): pass
class SyntaxError(Exception): pass
class IndentationError(SyntaxError): pass
class TabError(IndentationError): pass
class SystemError(Exception): pass
class TypeError(Exception): pass
class ValueError(Exception): pass
class UnicodeError(ValueError):
    # The runtime raises such errors with nothing but their text, so the parts come from there:
    # "'utf-8' codec can't decode byte 0xff in position 2: invalid start byte".
    def _positions(self) -> list[int]:
        _, _, after = self._text.partition(" in position ")
        return [int(number) for number in after.partition(":")[0].split("-")]

    @property
    def start(self) -> int:
        return self._positions()[0]

    @property
    def end(self) -> int:
        return self._positions()[-1] + 1

    @property
    def reason(self) -> str:
        _, _, after = self._text.partition(" in position ")
        return after.partition(": ")[2]
class UnicodeDecodeError(UnicodeError):
    @property
    def encoding(self) -> str:
        return _quoted_at(self._args or "", 0)[0]

    @property
    def object(self) -> bytes:
        shown = self._args or ""
        start = _quoted_at(shown, 0)[1]
        return BytesOf(_quoted_at(shown, start + 3)[0], 0)
class UnicodeEncodeError(UnicodeError):
    @property
    def encoding(self) -> str:
        return _quoted_at(self._args or "", 0)[0]

    @property
    def object(self) -> str:
        shown = self._args or ""
        start = _quoted_at(shown, 0)[1]
        return _quoted_at(shown, start + 2)[0]
class UnicodeTranslateError(UnicodeError):
    @property
    def object(self) -> str:
        return _quoted_at(self._args or "", 0)[0]
class Warning(Exception): pass
class DeprecationWarning(Warning): pass
class FutureWarning(Warning): pass
class RuntimeWarning(Warning): pass
class BytesWarning(Warning): pass
class EncodingWarning(Warning): pass
class ImportWarning(Warning): pass
class PendingDeprecationWarning(Warning): pass
class ResourceWarning(Warning): pass
class SyntaxWarning(Warning): pass
class UnicodeWarning(Warning): pass
class UserWarning(Warning): pass
