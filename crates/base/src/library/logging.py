# Later: Formatter.converter LogRecord.exc_info LogRecord.stack_info Logger.findCaller Logger.makeRecord Logger.manager Manager PlaceHolder StrFormatStyle StringTemplateStyle PercentStyle logThreads logProcesses logMultiprocessing logAsyncioTasks
import os
import sys
import time
from builtins.formats import _braces, _dollars, _named_places, _names_after_dollars, _names_in_braces, _percent
from collections.abc import Callable, Iterable, Mapping
from io import TextIOBase, TextIOWrapper, open
from traceback import format_exception
from typing import Any, Literal, TextIO
from warnings import _current_show, _deprecated_here, _set_showwarning, formatwarning

def RefuseLater(allowed: bool, text: str) -> None: ...
def TimeText(format: str, seconds: int, is_local: int) -> str: ...

NOTSET = 0
DEBUG = 10
INFO = 20
WARNING = 30
WARN = 30
ERROR = 40
CRITICAL = 50
FATAL = 50
BASIC_FORMAT = "%(levelname)s:%(name)s:%(message)s"
raiseExceptions = True

_names: dict[int, str] = {
    50: "CRITICAL", 40: "ERROR", 30: "WARNING", 20: "INFO", 10: "DEBUG", 0: "NOTSET",
}
_levels: dict[str, int] = {
    "CRITICAL": 50, "FATAL": 50, "ERROR": 40, "WARN": 30, "WARNING": 30, "INFO": 20, "DEBUG": 10, "NOTSET": 0,
}
_start: int = time.time_ns()

def getLevelName(level: int) -> str:
    return _names[level] if level in _names else f"Level {level}"

def getLevelName(level: str) -> int | str:
    return _levels[level] if level in _levels else f"Level {level}"

def getLevelNamesMapping() -> dict[str, int]:
    return _levels.copy()

def addLevelName(level: int, levelName: str) -> None:
    _names[level] = levelName
    _levels[levelName] = level

def _level_of(level: int | str) -> int:
    if isinstance(level, int):
        return level
    if level not in _levels:
        raise ValueError(f"Unknown level: {level!r}")
    return _levels[level]

class LogRecord:
    def __init__(
        self, name: str, level: int, pathname: str, lineno: int, msg: object, args: tuple[object, ...] | None,
        exc_info: BaseException | None, func: str | None = None, sinfo: str | None = None,
    ) -> None:
        now = time.time_ns()
        self.name = name
        self.msg = msg
        self.args: tuple[object, ...] | None = args
        self.levelname: str = getLevelName(level)
        self.levelno = level
        self.pathname = pathname
        self.filename = pathname[pathname.rfind("/") + 1:]
        self.module = self.filename
        if "." in self.module[1:]:
            self.module = self.module[:self.module.rfind(".")]
        self.exc_text: str | None = None
        self.lineno = lineno
        self.funcName: str | None = func
        self.created: float = now / 1e9
        self.msecs: float = now % 1_000_000_000 // 1_000_000 + 0.0
        self.relativeCreated: float = (now - _start) / 1e6
        self.thread = os.getpid()
        self.threadName = "MainThread"
        self.processName = "MainProcess"
        self.process = self.thread
        self.taskName: str | None = None
        self.message = ""
        self.asctime = ""
        self._error: BaseException | None = exc_info
        self._place_is_known = True
        self._extra: dict[str, object] | None = None

    def __repr__(self) -> str:
        return f'<LogRecord: {self.name}, {self.levelno}, {self.pathname}, {self.lineno}, "{self.msg}">'

    def getMessage(self) -> str:
        text = str(self.msg)
        args = self.args
        if args is None or len(args) == 0:
            return text
        if len(args) == 1:
            only = args[0]
            if isinstance(only, dict) and len(only) > 0:
                names: dict[str, object] = {str(name): value for name, value in only.items()}
                return _percent(text, (names,), names)
        return _percent(text, args)

    # What a format can say, unless a program added it.
    def _value(self, name: str) -> object:
        extra = self._extra
        if extra is not None and name in extra:
            return extra[name]
        if name in ("pathname", "filename", "module", "lineno", "funcName"):
            RefuseLater(self._place_is_known, "`stacklevel` together with the place of a call is not supported yet")
            if name == "pathname":
                return self.pathname
            if name == "filename":
                return self.filename
            if name == "module":
                return self.module
            return self.lineno if name == "lineno" else self.funcName
        if name in ("message", "asctime", "name", "levelname", "threadName", "processName"):
            if name == "message":
                return self.message
            if name == "asctime":
                return self.asctime
            if name == "name":
                return self.name
            if name == "levelname":
                return self.levelname
            return self.threadName if name == "threadName" else self.processName
        if name == "levelno":
            return self.levelno
        if name == "created":
            return self.created
        if name == "msecs":
            return self.msecs
        if name == "relativeCreated":
            return self.relativeCreated
        if name in ("process", "thread"):
            return self.process
        if name == "taskName":
            return self.taskName
        if name == "msg":
            return self.msg
        if name == "exc_text":
            return self.exc_text
        RefuseLater(name not in ("args", "exc_info", "stack_info"), "this part of a record is not supported yet in a format")
        raise ValueError(f"Formatting field not found in record: {name!r}")

# What makes the records of all loggers.
_factory: Callable[
    [str, int, str, int, object, tuple[object, ...] | None, BaseException | None, str | None, str | None], LogRecord
] = LogRecord

def setLogRecordFactory(factory: Callable[
    [str, int, str, int, object, tuple[object, ...] | None, BaseException | None, str | None, str | None], LogRecord
]) -> None:
    global _factory
    _factory = factory

def getLogRecordFactory() -> Callable[
    [str, int, str, int, object, tuple[object, ...] | None, BaseException | None, str | None, str | None], LogRecord
]:
    return _factory

# A record with these attributes, which another program may have sent.
def makeLogRecord(dict: Mapping[str, Any]) -> LogRecord:
    RefuseLater("name" in dict and "levelno" in dict, "`makeLogRecord` without a `name` and a `levelno` is not supported yet")
    record = _factory("", 0, "", 0, "", (), None, None, None)
    record.levelname = "Level None"
    for name, value in dict.items():
        _set_part(record, name, value)
    return record

def _set_text(record: LogRecord, name: str, text: str) -> None:
    if name == "name":
        record.name = text
    elif name == "levelname":
        record.levelname = text
    elif name == "pathname":
        record.pathname = text
    elif name == "filename":
        record.filename = text
    elif name == "module":
        record.module = text
    elif name == "threadName":
        record.threadName = text
    elif name == "processName":
        record.processName = text
    elif name == "message":
        record.message = text
    else:
        record.asctime = text

def _args_of(value: Any) -> tuple[object, ...]:
    if not isinstance(value, tuple):
        return (value,) if value else ()
    args: list[object] = []
    for one in value:
        args.append(one)
    return tuple(args)

def _set_part(record: LogRecord, name: str, value: Any) -> None:
    if name in _TEXTS and isinstance(value, str):
        _set_text(record, name, value)
    elif name in ("exc_text", "funcName", "taskName") and (value is None or isinstance(value, str)):
        if name == "exc_text":
            record.exc_text = value
        elif name == "funcName":
            record.funcName = value
        else:
            record.taskName = value
    elif name in ("created", "msecs", "relativeCreated") and isinstance(value, float):
        if name == "created":
            record.created = value
        elif name == "msecs":
            record.msecs = value
        else:
            record.relativeCreated = value
    elif name in ("levelno", "lineno", "process", "thread") and isinstance(value, int) and not isinstance(value, bool):
        if name == "levelno":
            record.levelno = value
        elif name == "lineno":
            record.lineno = value
        elif name == "process":
            record.process = value
        else:
            record.thread = value
    elif name == "msg":
        record.msg = value
    elif name == "args":
        record.args = _args_of(value)
    elif name == "exc_info":
        RefuseLater(value is None, "an error in `makeLogRecord` is not supported yet")
    else:
        RefuseLater(name not in _OWN, "this value for a part of a record is not supported yet")
        if record._extra is None:
            record._extra = {}
        record._extra[name] = value

_TEXTS = (
    "name", "levelname", "pathname", "filename", "module", "threadName", "processName", "message", "asctime",
)

class Formatter:
    default_time_format: str = "%Y-%m-%d %H:%M:%S"
    default_msec_format: str | None = "%s,%03d"

    def __init__(
        self, fmt: str | None = None, datefmt: str | None = None, style: str = "%", validate: bool = True, *,
        defaults: Mapping[str, object] | None = None,
    ) -> None:
        if style not in ("%", "{", "$"):
            raise ValueError("Style must be one of: %,{,$")
        usual = "%(message)s" if style == "%" else "{message}" if style == "{" else "${message}"
        self._style = style
        self._fmt: str = fmt or usual
        self.datefmt: str | None = datefmt
        self._defaults: dict[str, object] = {}
        if defaults is not None:
            for name, value in defaults.items():
                self._defaults[name] = value
        self._used: list[str] = []
        problem = ""
        if style == "%":
            self._used, has_fields = _named_places(self._fmt)
            if not has_fields:
                problem = f"Invalid format '{self._fmt}' for '%' style"
        elif style == "{":
            self._used = _names_in_braces(self._fmt)
            for name in self._used:
                if problem == "" and not all([letter.isalnum() or letter == "_" for letter in name]):
                    RefuseLater("." not in name and "[" not in name, "attributes and items in a format are not supported yet here")
                    problem = f"invalid format: invalid field name/expression: {name!r}"
            if not self._used:
                problem = "invalid format: no fields"
        else:
            self._used, is_bare = _names_after_dollars(self._fmt)
            if is_bare or not self._used:
                problem = "invalid format: bare '$' not allowed" if is_bare else "invalid format: no fields"
        if validate and problem:
            raise ValueError(problem)
        self._has_time = "asctime" in self._used

    def usesTime(self) -> bool:
        return self._has_time

    def formatTime(self, record: LogRecord, datefmt: str | None = None) -> str:
        seconds = int(record.created // 1)
        if datefmt:
            return TimeText(datefmt, seconds, 1)
        text = TimeText(self.default_time_format, seconds, 1)
        with_parts = self.default_msec_format
        return _percent(with_parts, (text, record.msecs)) if with_parts else text

    def formatException(self, ei: BaseException) -> str:
        text = "".join(format_exception(ei))
        return text[:-1] if text.endswith("\n") else text

    def formatStack(self, stack_info: str) -> str:
        return stack_info

    def formatMessage(self, record: LogRecord) -> str:
        values = self._defaults.copy()
        for name in self._used:
            if name not in values or name in _OWN or record._extra is not None and name in record._extra:
                values[name] = record._value(name)
        if self._style == "%":
            return _percent(self._fmt, (), values)
        return _braces(self._fmt, values) if self._style == "{" else _dollars(self._fmt, values, False)

    def format(self, record: LogRecord) -> str:
        record.message = record.getMessage()
        if self.usesTime():
            record.asctime = self.formatTime(record, self.datefmt)
        text = self.formatMessage(record)
        error = record._error
        if error is not None and not record.exc_text:
            record.exc_text = self.formatException(error)
        if record.exc_text:
            if not text.endswith("\n"):
                text += "\n"
            text += record.exc_text
        return text

_usual = Formatter()

class BufferingFormatter:
    def __init__(self, linefmt: Formatter | None = None) -> None:
        self.linefmt: Formatter = linefmt or _usual

    def formatHeader(self, records: list[LogRecord]) -> str:
        return ""

    def formatFooter(self, records: list[LogRecord]) -> str:
        return ""

    def format(self, records: list[LogRecord]) -> str:
        if len(records) == 0:
            return ""
        lines = "".join([self.linefmt.format(record) for record in records])
        return self.formatHeader(records) + lines + self.formatFooter(records)

class Filter:
    def __init__(self, name: str = "") -> None:
        self.name = name

    def filter(self, record: LogRecord) -> bool:
        return self.name == "" or record.name == self.name or record.name.startswith(self.name + ".")

class _ByFunction(Filter):
    def __init__(self, function: Callable[[LogRecord], bool]) -> None:
        super().__init__()
        self._function = function

    def filter(self, record: LogRecord) -> bool:
        return self._function(record)

class Filterer:
    def __init__(self) -> None:
        self.filters: list[Filter] = []

    def addFilter(self, filter: Filter) -> None:
        if not any([filter is other for other in self.filters]):
            self.filters.append(filter)

    def addFilter(self, filter: Callable[[LogRecord], bool]) -> None:
        self.filters.append(_ByFunction(filter))

    def removeFilter(self, filter: Filter) -> None:
        self.filters = [other for other in self.filters if other is not filter]

    def filter(self, record: LogRecord) -> bool:
        for one in self.filters:
            if not one.filter(record):
                return False
        return True

class Handler(Filterer):
    def __init__(self, level: int | str = NOTSET) -> None:
        super().__init__()
        self._name: str | None = None
        self.level: int = _level_of(level)
        self.formatter: Formatter | None = None
        self._is_open = True
        self._is_noted = False

    def __repr__(self) -> str:
        return f"<{type(self).__name__} ({getLevelName(self.level)})>"

    @property
    def name(self) -> str | None:
        return self._name

    @name.setter
    def name(self, name: str | None) -> None:
        if self._name in _handlers:
            del _handlers[self._name]
        self._name = name
        if name:
            _handlers[name] = self

    def get_name(self) -> str | None:
        return self._name

    def set_name(self, name: str | None) -> None:
        self.name = name

    def createLock(self) -> None:
        pass

    def acquire(self) -> None:
        pass

    def release(self) -> None:
        pass

    def setLevel(self, level: int | str) -> None:
        self.level = _level_of(level)

    def setFormatter(self, fmt: Formatter | None) -> None:
        self.formatter = fmt

    def format(self, record: LogRecord) -> str:
        return (self.formatter or _usual).format(record)

    def emit(self, record: LogRecord) -> None:
        raise NotImplementedError("emit must be implemented by Handler subclasses")

    def handle(self, record: LogRecord) -> bool:
        if not self.filter(record):
            return False
        self.emit(record)
        return True

    def flush(self) -> None:
        pass

    def close(self) -> None:
        self._is_open = False
        if self._name in _handlers and _handlers[self._name] is self:
            del _handlers[self._name]

    def handleError(self, record: LogRecord) -> None:
        if not raiseExceptions:
            return
        error = sys.exception()
        lines = ["--- Logging error ---\n", *format_exception(error)]
        lines.append(f"Message: {record.msg!r}\nArguments: {record.args!r}\n")
        try:
            sys.stderr.write("".join(lines))
        except OSError:
            pass

_handlers: dict[str | None, Handler] = {}

def getHandlerByName(name: str) -> Handler | None:
    return _handlers.get(name)

def getHandlerNames() -> frozenset[str]:
    return frozenset([name for name in _handlers if name is not None])

# All that a logger got, for `shutdown`.
_noted: list[Handler] = []

class NullHandler(Handler):
    def handle(self, record: LogRecord) -> bool:
        return True

    def emit(self, record: LogRecord) -> None:
        pass

class StreamHandler(Handler):
    terminator: str = "\n"

    def __init__(self, stream: TextIOBase | None = None) -> None:
        super().__init__()
        self._out: TextIOBase | None = sys.stderr if stream is None else stream

    def __repr__(self) -> str:
        out = self._out
        name = f"{out.name} " if isinstance(out, TextIOWrapper) else ""
        return f"<{type(self).__name__} {name}({getLevelName(self.level)})>"

    @property
    def stream(self) -> TextIOBase:
        out = self._out
        RefuseLater(out is not None, "the stream of a handler without an open file is not supported yet")
        assert out is not None
        return out

    @stream.setter
    def stream(self, stream: TextIOBase) -> None:
        self._out = stream

    def setStream(self, stream: TextIOBase) -> TextIOBase | None:
        old = self._out
        if old is stream:
            return None
        self.flush()
        self._out = stream
        return old

    def flush(self) -> None:
        out = self._out
        if out is not None:
            out.flush()

    def emit(self, record: LogRecord) -> None:
        try:
            text = self.format(record)
            out = self._out
            if out is not None:
                out.write(text + self.terminator)
            self.flush()
        except Exception:
            self.handleError(record)

class FileHandler(StreamHandler):
    def __init__(
        self, filename: str, mode: str = "a", encoding: str | None = None, delay: bool = False,
        errors: str | None = None,
    ) -> None:
        super().__init__()
        self.baseFilename: str = os.path.abspath(filename)
        self.mode = mode
        self.encoding: str | None = encoding or "locale"
        self.errors: str | None = errors
        self.delay = delay
        self._out = None if delay else self._open()

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self.baseFilename} ({getLevelName(self.level)})>"

    def _open(self) -> TextIOBase:
        RefuseLater("b" not in self.mode, "a log in a file with bytes is not supported yet")
        encoding = "utf-8" if self.encoding == "locale" else self.encoding
        # What this would replace can't be in a text.
        errors = None if self.errors == "backslashreplace" else self.errors
        return open(self.baseFilename, _mode_of(self.mode), encoding=encoding, errors=errors)

    def close(self) -> None:
        out = self._out
        if out is not None:
            self.flush()
            self._out = None
            out.close()
        super().close()

    def emit(self, record: LogRecord) -> None:
        if self._out is None and (self.mode != "w" or self._is_open):
            self._out = self._open()
        if self._out is not None:
            super().emit(record)

def _mode_of(mode: str) -> Literal["w", "a", "x", "a+", "w+"]:
    if mode in ("w", "wt"):
        return "w"
    if mode in ("x", "xt"):
        return "x"
    if mode == "a+":
        return "a+"
    if mode == "w+":
        return "w+"
    RefuseLater(mode in ("a", "at"), "this mode for a log is not supported yet")
    return "a"

class _LastHandler(StreamHandler):
    pass

lastResort: Handler | None = _LastHandler()
lastResort.setLevel(WARNING)

class Logger(Filterer):
    def __init__(self, name: str, level: int | str = NOTSET) -> None:
        super().__init__()
        self.name = name
        self.level: int = _level_of(level)
        self.parent: Logger | None = None
        self.propagate = True
        self.handlers: list[Handler] = []
        self.disabled = False

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self.name} ({getLevelName(self.getEffectiveLevel())})>"

    @property
    def root(self) -> Logger:
        return root

    def setLevel(self, level: int | str) -> None:
        self.level = _level_of(level)

    def getEffectiveLevel(self) -> int:
        logger: Logger | None = self
        while logger is not None:
            if logger.level:
                return logger.level
            logger = logger.parent
        return NOTSET

    def isEnabledFor(self, level: int) -> bool:
        return not self.disabled and level > _off[0] and level >= self.getEffectiveLevel()

    def getChild(self, suffix: str) -> Logger:
        return getLogger(suffix if self is root else f"{self.name}.{suffix}")

    def getChildren(self) -> set[Logger]:
        depth = 0 if self is root else self.name.count(".") + 1
        return {one for one in _loggers.values() if one.parent is self and one.name.count(".") == depth}

    def addHandler(self, hdlr: Handler) -> None:
        if not any([hdlr is other for other in self.handlers]):
            self.handlers.append(hdlr)
        if not hdlr._is_noted:
            hdlr._is_noted = True
            _noted.append(hdlr)

    def removeHandler(self, hdlr: Handler) -> None:
        self.handlers = [other for other in self.handlers if other is not hdlr]

    def hasHandlers(self) -> bool:
        logger: Logger | None = self
        while logger is not None:
            if logger.handlers:
                return True
            logger = logger.parent if logger.propagate else None
        return False

    def callHandlers(self, record: LogRecord) -> None:
        logger: Logger | None = self
        found = 0
        while logger is not None:
            for handler in logger.handlers:
                found += 1
                if record.levelno >= handler.level:
                    handler.handle(record)
            logger = logger.parent if logger.propagate else None
        last = lastResort
        if found == 0 and last is not None and record.levelno >= last.level:
            last.handle(record)

    def handle(self, record: LogRecord) -> None:
        if not self.disabled and self.filter(record):
            self.callHandlers(record)

    def _log(
        self, level: int, msg: object, args: tuple[object, ...], exc_info: bool | BaseException | None,
        stack_info: bool, stacklevel: int, extra: Mapping[str, object] | None, place: str,
    ) -> None:
        RefuseLater(not stack_info, "`stack_info` is not supported yet")
        error = sys.exception() if isinstance(exc_info, bool) else exc_info
        if isinstance(exc_info, bool) and not exc_info:
            error = None
        path, line, function, _, _ = (place or "\0000\0\0\0").split("\0")
        record = _factory(self.name, level, path, int(line), msg, args, error, function, None)
        if isinstance(exc_info, bool) and exc_info and error is None:
            record.exc_text = "NoneType: None"
        record._place_is_known = stacklevel == 1 and place != ""
        if extra is not None:
            own: dict[str, object] = {}
            for name, value in extra.items():
                if name in _OWN:
                    raise KeyError(f"Attempt to overwrite {name!r} in LogRecord")
                own[name] = value
            record._extra = own
        self.handle(record)

    def log(
        self, level: int, msg: object, *args: object, exc_info: bool | BaseException | None = None,
        stack_info: bool = False, stacklevel: int = 1, extra: Mapping[str, object] | None = None,
        _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(level):
            self._log(level, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def debug(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(DEBUG):
            self._log(DEBUG, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def info(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(INFO):
            self._log(INFO, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def warning(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(WARNING):
            self._log(WARNING, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def warn(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        _deprecated_here("The 'warn' method is deprecated, use 'warning' instead", _place)
        self.warning(msg, *args, exc_info=exc_info, stack_info=stack_info, stacklevel=stacklevel, extra=extra, _place=_place)

    def error(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(ERROR):
            self._log(ERROR, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def exception(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = True, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(ERROR):
            self._log(ERROR, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def critical(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(CRITICAL):
            self._log(CRITICAL, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def fatal(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(CRITICAL):
            self._log(CRITICAL, msg, args, exc_info, stack_info, stacklevel, extra, _place)

_OWN = (
    "name", "msg", "args", "levelname", "levelno", "pathname", "filename", "module", "exc_info", "exc_text",
    "stack_info", "lineno", "funcName", "created", "msecs", "relativeCreated", "thread", "threadName",
    "processName", "process", "taskName", "message", "asctime",
)

class RootLogger(Logger):
    def __init__(self, level: int | str) -> None:
        super().__init__("root", level)

root: Logger = RootLogger(WARNING)
# What `getLogger` calls.
_make: Callable[[str], Logger] = Logger
_class: list[type[Logger]] = []

def setLoggerClass(klass: type[Logger]) -> None:
    global _make
    _make = lambda name: klass(name)
    _class[:] = [klass]

def getLoggerClass() -> type[Logger]:
    return _class[0] if _class else Logger

# How warnings were shown before the root got them.
_shown_before: Callable[[Warning, type[Warning], str, int, TextIO | None, str | None], None] | None = None

def captureWarnings(capture: bool) -> None:
    global _shown_before
    if capture and _shown_before is None:
        _shown_before = _current_show()
        _set_showwarning(_log_warning)
    elif not capture and _shown_before is not None:
        _set_showwarning(_shown_before)
        _shown_before = None

def _log_warning(
    message: Warning, category: type[Warning], filename: str, lineno: int, file: TextIO | None, line: str | None,
) -> None:
    if file is not None:
        if _shown_before is not None:
            _shown_before(message, category, filename, lineno, file, line)
        return
    logger = getLogger("py.warnings")
    if not logger.handlers:
        logger.addHandler(NullHandler())
    logger.warning(formatwarning(message, category, filename, lineno, line), _place="")
_loggers: dict[str, Logger] = {}
# Levels up to this one are off for all loggers.
_off: list[int] = [0]

def getLogger(name: str | None = None) -> Logger:
    if not name or name == "root":
        return root
    if name in _loggers:
        return _loggers[name]
    logger = _make(name)
    parent, above = name, root
    while "." in parent:
        parent = parent[:parent.rfind(".")]
        if parent in _loggers:
            above = _loggers[parent]
            break
    logger.parent = above
    for other in _loggers.values():
        if other.name.startswith(name + ".") and other.parent is above:
            other.parent = logger
    _loggers[name] = logger
    return logger

def disable(level: int | str = CRITICAL) -> None:
    _off[0] = _level_of(level)

class LoggerAdapter:
    def __init__(self, logger: Logger, extra: Mapping[str, object] | None = None, merge_extra: bool = False) -> None:
        self.logger = logger
        self.extra: dict[str, object] | None = None
        if extra is not None:
            self.extra = {name: value for name, value in extra.items()}
        self.merge_extra = merge_extra

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self.logger.name} ({getLevelName(self.logger.getEffectiveLevel())})>"

    @property
    def name(self) -> str:
        return self.logger.name

    def process(self, msg: object, kwargs: dict[str, object]) -> tuple[object, dict[str, object]]:
        merged: dict[str, object] = {}
        own, given = self.extra, kwargs.get("extra")
        if own is not None:
            merged.update(own)
        if self.merge_extra and isinstance(given, dict):
            for name, value in given.items():
                merged[str(name)] = value
        kwargs["extra"] = merged
        return msg, kwargs

    def setLevel(self, level: int | str) -> None:
        self.logger.setLevel(level)

    def isEnabledFor(self, level: int) -> bool:
        return self.logger.isEnabledFor(level)

    def getEffectiveLevel(self) -> int:
        return self.logger.getEffectiveLevel()

    def hasHandlers(self) -> bool:
        return self.logger.hasHandlers()

    def _log(
        self, level: int, msg: object, args: tuple[object, ...], exc_info: bool | BaseException | None,
        stack_info: bool, stacklevel: int, extra: Mapping[str, object] | None, place: str,
    ) -> None:
        kwargs: dict[str, object] = {}
        if extra is not None:
            given: dict[str, object] = {name: value for name, value in extra.items()}
            kwargs["extra"] = given
        msg, kwargs = self.process(msg, kwargs)
        more: dict[str, object] = {}
        found = kwargs.get("extra")
        if isinstance(found, dict):
            for name, value in found.items():
                more[str(name)] = value
        self.logger._log(level, msg, args, exc_info, stack_info, stacklevel, more, place)

    def log(
        self, level: int, msg: object, *args: object, exc_info: bool | BaseException | None = None,
        stack_info: bool = False, stacklevel: int = 1, extra: Mapping[str, object] | None = None,
        _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(level):
            self._log(level, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def debug(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(DEBUG):
            self._log(DEBUG, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def info(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(INFO):
            self._log(INFO, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def warning(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(WARNING):
            self._log(WARNING, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def warn(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        _deprecated_here("The 'warn' method is deprecated, use 'warning' instead", _place)
        self.warning(msg, *args, exc_info=exc_info, stack_info=stack_info, stacklevel=stacklevel, extra=extra, _place=_place)

    def error(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(ERROR):
            self._log(ERROR, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def exception(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = True, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(ERROR):
            self._log(ERROR, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def critical(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(CRITICAL):
            self._log(CRITICAL, msg, args, exc_info, stack_info, stacklevel, extra, _place)

    def fatal(
        self, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
        stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
    ) -> None:
        if self.isEnabledFor(CRITICAL):
            self._log(CRITICAL, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def basicConfig(
    *, filename: str | None = None, filemode: str = "a", format: str | None = None, datefmt: str | None = None,
    style: str = "%", level: int | str | None = None, stream: TextIOBase | None = None,
    handlers: Iterable[Handler] | None = None, force: bool = False, encoding: str | None = None,
    errors: str | None = "backslashreplace",
) -> None:
    if force:
        for handler in root.handlers:
            handler.close()
        root.handlers = []
    if root.handlers:
        return
    used: list[Handler] = []
    if handlers is None:
        if stream is not None and filename is not None:
            raise ValueError("'stream' and 'filename' should not be specified together")
        if filename is not None:
            used.append(FileHandler(filename, filemode, encoding=encoding, errors=errors))
        else:
            used.append(StreamHandler(stream))
    else:
        if stream is not None or filename is not None:
            raise ValueError("'stream' or 'filename' should not be specified together with 'handlers'")
        used.extend(handlers)
    if style not in ("%", "{", "$"):
        raise ValueError("Style must be one of: %,{,$")
    usual = BASIC_FORMAT
    if style != "%":
        usual = "{levelname}:{name}:{message}" if style == "{" else "${levelname}:${name}:${message}"
    formatter = Formatter(usual if format is None else format, datefmt, style)
    for handler in used:
        if handler.formatter is None:
            handler.setFormatter(formatter)
        root.addHandler(handler)
    if level is not None:
        root.setLevel(level)

def log(
    level: int, msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    if not root.handlers:
        basicConfig()
    if root.isEnabledFor(level):
        root._log(level, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def debug(
    msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    if not root.handlers:
        basicConfig()
    if root.isEnabledFor(DEBUG):
        root._log(DEBUG, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def info(
    msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    if not root.handlers:
        basicConfig()
    if root.isEnabledFor(INFO):
        root._log(INFO, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def warning(
    msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    if not root.handlers:
        basicConfig()
    if root.isEnabledFor(WARNING):
        root._log(WARNING, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def warn(
    msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    _deprecated_here("The 'warn' function is deprecated, use 'warning' instead", _place)
    warning(msg, *args, exc_info=exc_info, stack_info=stack_info, stacklevel=stacklevel, extra=extra, _place=_place)

def error(
    msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    if not root.handlers:
        basicConfig()
    if root.isEnabledFor(ERROR):
        root._log(ERROR, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def exception(
    msg: object, *args: object, exc_info: bool | BaseException | None = True, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    if not root.handlers:
        basicConfig()
    if root.isEnabledFor(ERROR):
        root._log(ERROR, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def critical(
    msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    if not root.handlers:
        basicConfig()
    if root.isEnabledFor(CRITICAL):
        root._log(CRITICAL, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def fatal(
    msg: object, *args: object, exc_info: bool | BaseException | None = None, stack_info: bool = False,
    stacklevel: int = 1, extra: Mapping[str, object] | None = None, _place: str = __place__,
) -> None:
    if not root.handlers:
        basicConfig()
    if root.isEnabledFor(CRITICAL):
        root._log(CRITICAL, msg, args, exc_info, stack_info, stacklevel, extra, _place)

def shutdown() -> None:
    for handler in reversed(_noted):
        if handler._is_open:
            handler.flush()
            handler.close()
