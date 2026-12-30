# Windows: ABOVE_NORMAL_PRIORITY_CLASS BELOW_NORMAL_PRIORITY_CLASS CREATE_BREAKAWAY_FROM_JOB CREATE_DEFAULT_ERROR_MODE CREATE_NEW_CONSOLE CREATE_NEW_PROCESS_GROUP CREATE_NO_WINDOW DETACHED_PROCESS HIGH_PRIORITY_CLASS IDLE_PRIORITY_CLASS NORMAL_PRIORITY_CLASS REALTIME_PRIORITY_CLASS STARTF_FORCEOFFFEEDBACK STARTF_FORCEONFEEDBACK STARTF_USESHOWWINDOW STARTF_USESTDHANDLES STARTUPINFO STD_ERROR_HANDLE STD_INPUT_HANDLE STD_OUTPUT_HANDLE SW_HIDE
# Later on Windows: Handle STARTUPINFO.hStdError STARTUPINFO.hStdInput STARTUPINFO.hStdOutput STARTUPINFO.lpAttributeList
# Later: list2cmdline_windows Popen.universal_newlines Popen.text_mode Popen.encoding Popen.errors Popen.pipesize Popen(extra_groups) Popen(group) Popen(user)
# Starts other programs.
import os
import time
from builtins.programs import _KILL, _launched, _number_of, _result_of, _send
from builtins.system import _call, _pipe, _poll, _read_part, _write_part
from errno import EAGAIN, EINVAL, ENOSPC
from io import TextIOWrapper, _BufferedFile, open
from typing import Any, Callable, Iterable, Literal, Mapping, Protocol, Sequence

def RefuseLater(allowed: bool, text: str) -> None: ...
def SystemText(what: int, number: int) -> str: ...

PIPE = -1
STDOUT = -2
DEVNULL = -3
CREATE_NEW_CONSOLE = 0x10
CREATE_NEW_PROCESS_GROUP = 0x200
CREATE_NO_WINDOW = 0x8000000
CREATE_DEFAULT_ERROR_MODE = 0x4000000
CREATE_BREAKAWAY_FROM_JOB = 0x1000000
DETACHED_PROCESS = 0x8
ABOVE_NORMAL_PRIORITY_CLASS = 0x8000
BELOW_NORMAL_PRIORITY_CLASS = 0x4000
HIGH_PRIORITY_CLASS = 0x80
IDLE_PRIORITY_CLASS = 0x40
NORMAL_PRIORITY_CLASS = 0x20
REALTIME_PRIORITY_CLASS = 0x100
STARTF_USESTDHANDLES = 0x100
STARTF_USESHOWWINDOW = 0x1
STARTF_FORCEONFEEDBACK = 0x40
STARTF_FORCEOFFFEEDBACK = 0x80
STD_INPUT_HANDLE = 0xFFFFFFF6
STD_OUTPUT_HANDLE = 0xFFFFFFF5
STD_ERROR_HANDLE = 0xFFFFFFF4
SW_HIDE = 0

_IS_WINDOWS = os.name == "nt"
# How much a pipe holds.
_ROOM = 65536

class _Path(Protocol):
    def __fspath__(self) -> str: ...
    def __repr__(self) -> str: ...

class SubprocessError(Exception): pass

class CalledProcessError(SubprocessError):
    def __init__(self, returncode: int, cmd: object, output: Any = None, stderr: Any = None) -> None:
        super().__init__(returncode, cmd)
        self.returncode = returncode
        self.cmd = cmd
        self.output = output
        self.stderr = stderr

    @property
    def stdout(self) -> Any:
        return self.output

    def __str__(self) -> str:
        if self.returncode < 0:
            name = _name_of_signal(-self.returncode)
            if name:
                return f"Command '{self.cmd}' died with <Signals.{name}: {-self.returncode}>."
            return f"Command '{self.cmd}' died with unknown signal {-self.returncode}."
        return f"Command {self.cmd!r} returned non-zero exit status {self.returncode}."

class TimeoutExpired(SubprocessError):
    def __init__(self, cmd: object, timeout: int | float, output: Any = None, stderr: Any = None) -> None:
        super().__init__(cmd, timeout)
        self.cmd = cmd
        self.timeout = timeout
        self.output = output
        self.stderr = stderr

    @property
    def stdout(self) -> Any:
        return self.output

    def __str__(self) -> str:
        return f"Command '{self.cmd}' timed out after {self.timeout} seconds"

# How Windows starts a program, and how it shows its window.
class STARTUPINFO:
    def __init__(self, *, dwFlags: int = 0, wShowWindow: int = 0) -> None:
        self.dwFlags = dwFlags
        self.wShowWindow = wShowWindow

    def copy(self) -> STARTUPINFO:
        return STARTUPINFO(dwFlags=self.dwFlags, wShowWindow=self.wShowWindow)

_SIGNALS = (
    " SIGHUP SIGINT SIGQUIT SIGILL SIGTRAP SIGABRT SIGEMT SIGFPE SIGKILL SIGBUS SIGSEGV SIGSYS SIGPIPE SIGALRM SIGTERM "
    "SIGURG SIGSTOP SIGTSTP SIGCONT SIGCHLD SIGTTIN SIGTTOU SIGIO SIGXCPU SIGXFSZ SIGVTALRM SIGPROF SIGWINCH SIGINFO "
    "SIGUSR1 SIGUSR2"
)
_SIGNALS_OF_LINUX = (
    " SIGHUP SIGINT SIGQUIT SIGILL SIGTRAP SIGABRT SIGBUS SIGFPE SIGKILL SIGUSR1 SIGSEGV SIGUSR2 SIGPIPE SIGALRM "
    "SIGTERM SIGSTKFLT SIGCHLD SIGCONT SIGSTOP SIGTSTP SIGTTIN SIGTTOU SIGURG SIGXCPU SIGXFSZ SIGVTALRM SIGPROF "
    "SIGWINCH SIGIO SIGPWR SIGSYS"
)

def _name_of_signal(number: int) -> str:
    names = (_SIGNALS if EAGAIN == 35 else _SIGNALS_OF_LINUX).split(" ")
    return names[number] if number < len(names) else ""

def _word(word: str | _Path) -> str:
    return word if isinstance(word, str) else word.__fspath__()

def _words(args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...]) -> list[str]:
    if isinstance(args, str):
        return [args]
    if isinstance(args, (list, tuple)):
        return [_word(arg) for arg in args]
    return [args.__fspath__()]

def _same(data: bytes) -> bytes:
    return data

class _Letters:
    def __init__(self, encoding: str | None, errors: str | None) -> None:
        self._encoding = "utf-8" if encoding is None else encoding
        self._errors = "strict" if errors is None else errors

    def decode(self, data: bytes) -> str:
        return data.decode(self._encoding, self._errors).replace("\r\n", "\n").replace("\r", "\n")

    def encode(self, text: str) -> bytes:
        return (text.replace("\n", "\r\n") if _IS_WINDOWS else text).encode(self._encoding, self._errors)

    # How many letters this was made of.
    def count(self, data: bytes) -> int:
        text = data.decode(self._encoding, "replace")
        return len(text) - (text.count("\r\n") if _IS_WINDOWS else 0)

# The same for a program that only decides while it runs whether it wants text.
def _to_either(letters: _Letters | None) -> Callable[[bytes], str | bytes]:
    def turn(data: bytes) -> str | bytes:
        return data if letters is None else letters.decode(data)

    return turn

def _from_either(letters: _Letters | None) -> Callable[[str | bytes], bytes]:
    def turn(data: str | bytes) -> bytes:
        if isinstance(data, str):
            if letters is None:
                raise TypeError("a bytes-like object is required, not 'str'")
            return letters.encode(data)
        if letters is not None:
            raise TypeError("write() argument must be str, not bytes")
        return data

    return turn

# One end of a pipe to or from another program.
class _Pipe[T]:
    def __init__(
        self, _number: int, _to: Callable[[bytes], T], _from: Callable[[T], bytes], _letters: _Letters | None,
        _bufsize: int, _writes: bool,
    ) -> None:
        self._number = _number
        self._name = _number
        self._writes = _writes
        self._to = _to
        self._from = _from
        self._letters = _letters
        self._bufsize = _bufsize
        self._data = b""
        self._at = 0
        self._out = bytearray()

    def __enter__(self) -> _Pipe[T]:
        self._check()
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    @property
    def closed(self) -> bool:
        return self._number < 0

    @property
    def name(self) -> int:
        return self._name

    def __repr__(self) -> str:
        if self._letters is not None:
            return f"<_io.TextIOWrapper name={self._name} encoding={self._letters._encoding!r}>"
        if self._bufsize == 0:
            mode = "wb" if self._writes else "rb"
            return "<_io.FileIO [closed]>" if self._number < 0 else f"<_io.FileIO name={self._name} mode='{mode}' closefd=True>"
        return f"<_io.Buffered{'Writer' if self._writes else 'Reader'} name={self._name}>"

    def _check(self) -> None:
        if self._number < 0:
            raise ValueError("I/O operation on closed file" + ("." if self._letters is not None else ""))

    def fileno(self) -> int:
        self._check()
        return self._number

    def isatty(self) -> bool:
        self._check()
        return False

    # Reads one more part. Returns false at the end.
    def _more(self) -> bool:
        data = _read_part(self._number, 65536)
        self._data = self._data[self._at:] + data
        self._at = 0
        return len(data) > 0

    def _take(self, end: int) -> bytes:
        data = self._data[self._at:end]
        self._at = end
        return data

    def read(self, size: int | None = -1) -> T:
        self._check()
        if size is None or size < 0:
            parts = [self._data[self._at:]]
            self._data = b""
            self._at = 0
            while part := _read_part(self._number, 65536):
                parts.append(part)
            return self._to(b"".join(parts))
        if self._bufsize == 0 and self._letters is None:
            return self._to(_read_part(self._number, size))
        if self._letters is not None and self._letters._encoding.lower().replace("_", "-") in ("utf-8", "utf8"):
            return self._to(self._take(self._end_of_letters(size)))
        while len(self._data) - self._at < size:
            if not self._more():
                break
        return self._to(self._take(min(self._at + size, len(self._data))))

    # Where so many letters end. A line that ends with two of them counts only one.
    def _end_of_letters(self, count: int) -> int:
        at = 0
        while True:
            data = self._data
            byte = data[self._at + at] if self._at + at < len(data) else -1
            if byte < 0:
                if not self._more():
                    return len(self._data)
                continue
            if byte & 0xC0 != 0x80:
                is_pair = byte == 10 and at > 0 and data[self._at + at - 1] == 13
                if not is_pair:
                    if count == 0:
                        return self._at + at
                    count -= 1
            at += 1

    def readline(self, size: int = -1) -> T:
        self._check()
        RefuseLater(size < 0, "a `readline` with a size from another program is not supported yet")
        return self._to(self._take(self._end_of_line()))

    def _end_of_line(self) -> int:
        seen = 0
        while True:
            end = self._data.find(b"\n", self._at + seen)
            if self._letters is not None:
                other = self._data.find(b"\r", self._at + seen, end if end >= 0 else len(self._data))
                if other >= 0 and (other + 1 < len(self._data) or not self._more()):
                    other = self._data.find(b"\r", self._at + seen)
                    return other + (2 if self._data.startswith(b"\n", other + 1) else 1)
                if other >= 0:
                    continue
            if end >= 0:
                return end + 1
            seen = len(self._data) - self._at
            if not self._more():
                return len(self._data)

    def readlines(self) -> list[T]:
        lines: list[T] = []
        for line in self:
            lines.append(line)
        return lines

    def __iter__(self) -> _Pipe[T]:
        self._check()
        return self

    def __next__(self) -> T:
        self._check()
        end = self._end_of_line()
        if end == self._at:
            raise StopIteration
        return self._to(self._take(end))

    def write(self, data: T) -> int:
        self._check()
        out = self._from(data)
        if self._bufsize == 0:
            at = 0
            while at < len(out):
                at += _write_part(self._number, out, at)
            return len(out)
        self._out.extend(out)
        if len(self._out) > 8192 or self._bufsize == 1 and self._letters is not None and b"\n" in out:
            self.flush()
        return len(out) if self._letters is None else self._letters.count(out)

    def writelines(self, lines: Iterable[T]) -> None:
        for line in lines:
            self.write(line)

    def flush(self) -> None:
        self._check()
        out = bytes(self._out)
        self._out.clear()
        at = 0
        while at < len(out):
            at += _write_part(self._number, out, at)

    def close(self) -> None:
        if self._number >= 0:
            number = self._number
            try:
                self.flush()
            finally:
                self._number = -1
                _call(0, number)

class CompletedProcess[T]:
    def __init__(self, args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], returncode: int, stdout: T | None = None, stderr: T | None = None) -> None:
        self.args: object = args
        self.returncode = returncode
        self._stdout = stdout
        self._stderr = stderr

    @property
    def stdout(self) -> T:
        found = self._stdout
        if found is None:
            RefuseLater(False, "asking for the `stdout` of a program that wasn't captured is not supported yet")
            raise ValueError
        return found

    @property
    def stderr(self) -> T:
        found = self._stderr
        if found is None:
            RefuseLater(False, "asking for the `stderr` of a program that wasn't captured is not supported yet")
            raise ValueError
        return found

    def __repr__(self) -> str:
        text = f"CompletedProcess(args={self.args!r}, returncode={self.returncode!r}"
        if self._stdout is not None:
            text += f", stdout={self._stdout!r}"
        if self._stderr is not None:
            text += f", stderr={self._stderr!r}"
        return text + ")"

    def check_returncode(self) -> None:
        if self.returncode != 0:
            raise CalledProcessError(self.returncode, self.args, self._stdout, self._stderr)

class Popen[T]:
    def __init__(self, _to: Callable[[bytes], T], _from: Callable[[T], bytes], _letters: _Letters | None) -> None:
        self._to = _to
        self._from = _from
        self._letters = _letters
        self.args: object = ""
        self.pid = 0
        self._process = 0
        self.returncode: int | None = None
        self._in: _Pipe[T] | None = None
        self._out: _Pipe[T] | None = None
        self._err: _Pipe[T] | None = None
        # What is still to be sent, and what came until now, for one who asks again.
        self._input: bytes | None = None
        self._sent = 0
        self._parts: tuple[list[bytes], list[bytes]] = [], []

    def _start(
        self, args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
        umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
    ) -> None:
        self.args = args
        words = _words(args)
        if _IS_WINDOWS:
            RefuseLater(not pass_fds, "`pass_fds` is not supported on Windows")
            if not isinstance(args, str):
                if shell and not isinstance(args, (list, tuple)):
                    raise TypeError("path-like args is not allowed when shell is true")
                words = [list2cmdline(words)]
            info = STARTUPINFO() if startupinfo is None else startupinfo
            wishes = [creationflags, info.dwFlags, info.wShowWindow]
        else:
            if creationflags != 0:
                raise ValueError("creationflags is only supported on Windows platforms")
            if any([file < 0 for file in pass_fds]):
                raise ValueError("bad value(s) in fds_to_keep")
            group = -1 if process_group is None else process_group
            wishes = [int(start_new_session), group, umask, int(restore_signals), *pass_fds]
        # The ends that go to the other program, and those that stay here.
        ends = [-1, -1, -1]
        own = [-1, -1, -1]
        to_close: list[int] = []
        try:
            for place, file in enumerate((stdin, stdout, stderr)):
                if file is None:
                    continue
                if not isinstance(file, int):
                    ends[place] = file.fileno()
                elif file == PIPE:
                    reads, writes = _pipe(_ROOM)
                    ends[place] = reads if place == 0 else writes
                    own[place] = writes if place == 0 else reads
                    to_close.append(ends[place])
                elif file == DEVNULL:
                    ends[place] = os.open(os.devnull, os.O_RDWR)
                    to_close.append(ends[place])
                elif file == STDOUT and place == 2:
                    ends[place] = ends[1] if ends[1] >= 0 else 1
                elif file == STDOUT:
                    raise ValueError("STDOUT can only be used for stderr")
                else:
                    ends[place] = file
            program, folder = "" if executable is None else _word(executable), None if cwd is None else _word(cwd)
            self._process = _launched(words, program, shell, folder, None if env is None else dict(env), ends, close_fds or bool(pass_fds), wishes)
        except BaseException:
            for file in own:
                if file >= 0:
                    _call(0, file)
            raise
        finally:
            for file in to_close:
                _call(0, file)
        self.pid = _number_of(self._process)
        if own[0] >= 0:
            self._in = _Pipe(own[0], self._to, self._from, self._letters, bufsize, True)
        if own[1] >= 0:
            self._out = _Pipe(own[1], self._to, self._from, self._letters, bufsize, False)
        if own[2] >= 0:
            self._err = _Pipe(own[2], self._to, self._from, self._letters, bufsize, False)

    @property
    def stdin(self) -> _Pipe[T]:
        if (found := self._in) is None:
            RefuseLater(False, "asking for a `stdin` that isn't a `PIPE` is not supported yet")
            raise ValueError
        return found

    @property
    def stdout(self) -> _Pipe[T]:
        if (found := self._out) is None:
            RefuseLater(False, "asking for a `stdout` that isn't a `PIPE` is not supported yet")
            raise ValueError
        return found

    @property
    def stderr(self) -> _Pipe[T]:
        if (found := self._err) is None:
            RefuseLater(False, "asking for a `stderr` that isn't a `PIPE` is not supported yet")
            raise ValueError
        return found

    def __repr__(self) -> str:
        text = f"<Popen: returncode: {self.returncode} args: {self.args!r}>"
        return text if len(text) <= 80 else text[:76] + "...>"

    def __enter__(self) -> Popen[T]:
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        for pipe in (self._out, self._err):
            if pipe is not None:
                pipe.close()
        try:
            if (pipe := self._in) is not None:
                pipe.close()
        finally:
            self.wait()

    def poll(self) -> int | None:
        if self.returncode is None:
            self.returncode = _result_of(self._process, False)
        return self.returncode

    def wait(self, timeout: int | float | None = None) -> int:
        if self.returncode is None:
            if timeout is None:
                self.returncode = _result_of(self._process, True)
            else:
                self._wait_until(time.monotonic() + timeout, timeout)
        code = self.returncode
        return 0 if code is None else code

    def _wait_until(self, end: float, timeout: int | float) -> None:
        pause = 0.0005
        while True:
            if self.poll() is not None:
                return
            left = end - time.monotonic()
            if left <= 0:
                raise TimeoutExpired(self.args, timeout)
            pause = min(pause * 2, left, 0.05)
            time.sleep(pause)

    def send_signal(self, sig: int) -> None:
        if self.poll() is None:
            _send(self._process, sig)

    def terminate(self) -> None:
        self.send_signal(15)

    def kill(self) -> None:
        self.send_signal(_KILL)

    def communicate(
        self, input: T | None = None, timeout: int | float | None = None, _place: str = __place__
    ) -> tuple[T, Any]:
        self._exchange_all(None if input is None else self._from(input), timeout)
        out = self._output(0)
        if out is None:
            is_unused = _place.split("\0")[3] == "0"
            RefuseLater(is_unused, "asking for the output of a program without `stdout=PIPE` is not supported yet")
            out = self._to(b"")
        return out, self._output(1)

    # What came through one of the two pipes, if it is there.
    def _output(self, place: int) -> T | None:
        return self._to(b"".join(self._parts[place])) if (self._out, self._err)[place] is not None else None

    def _exchange_all(self, input: bytes | None, timeout: int | float | None) -> None:
        end = None if timeout is None else time.monotonic() + timeout
        if input is not None:
            if self._input is not None:
                raise ValueError("Cannot send input after starting communication")
            if self._in is not None:
                self._input = input
        if (pipe := self._in) is not None and not pipe.closed:
            try:
                pipe.flush()
            except BrokenPipeError:
                pass
            if self._input is None:
                self._close_input()
        self._exchange(end, 0.0 if timeout is None else timeout)
        if end is None:
            self.wait()
        elif self.returncode is None:
            self._wait_until(end, 0.0 if timeout is None else timeout)

    def _close_input(self) -> None:
        if (pipe := self._in) is not None:
            try:
                pipe.close()
            except BrokenPipeError:
                pass

    # Sends what is there to send while it reads all that comes.
    def _exchange(self, end: float | None, timeout: int | float) -> None:
        while True:
            sends = self._in
            out = self._out
            err = self._err
            sender = -1 if sends is None or sends.closed else sends.fileno()
            readers = [-1 if out is None or out.closed else out.fileno(), -1 if err is None or err.closed else err.fileno()]
            if sender < 0 and readers == [-1, -1]:
                return
            left = -1
            if end is not None:
                seconds = end - time.monotonic()
                if seconds < 0:
                    raise TimeoutExpired(self.args, timeout, *self._so_far())
                left = int(seconds * 1000) + 1
            answers = _poll(f"{sender} 4 {readers[0]} 1 {readers[1]} 1", left)
            if not answers:
                continue
            if answers[0] != "0" and sender >= 0:
                self._send(sender)
            for place, pipe in enumerate((out, err)):
                if answers[place + 1] != "0" and readers[place] >= 0 and pipe is not None:
                    if pipe._at < len(pipe._data):
                        self._parts[place].append(pipe._take(len(pipe._data)))
                    part = _read_part(readers[place], 65536)
                    if part:
                        self._parts[place].append(part)
                    else:
                        pipe.close()

    def _so_far(self) -> tuple[bytes | None, bytes | None]:
        if _IS_WINDOWS:
            return None, None
        out, err = b"".join(self._parts[0]), b"".join(self._parts[1])
        return out or None, err or None

    def _send(self, file: int) -> None:
        data = self._input
        if data is None:
            data = b""
        try:
            if self._sent < len(data):
                # So much always fits when there is room at all.
                self._sent += _write_part(file, data[self._sent:self._sent + 512])
        except OSError as error:
            # Windows says so if there is too little room, or if the program doesn't read any more.
            if error.errno == ENOSPC:
                return
            if not isinstance(error, BrokenPipeError) and not (_IS_WINDOWS and error.errno == EINVAL):
                raise
            self._sent = len(data)
        if self._sent >= len(data):
            self._close_input()

def Popen(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, *,
    text: Literal[True], universal_newlines: bool | None = None, encoding: str | None = None,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> Popen[str]:
    letters = _Letters(encoding, errors)
    process: Popen[str] = Popen(letters.decode, letters.encode, letters)
    process._start(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, restore_signals,
        start_new_session, pass_fds, startupinfo, creationflags, umask, pipesize, process_group
    )
    return process

def Popen(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, *,
    text: bool | None = None, universal_newlines: bool | None = None, encoding: str,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> Popen[str]:
    letters = _Letters(encoding, errors)
    process: Popen[str] = Popen(letters.decode, letters.encode, letters)
    process._start(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, restore_signals,
        start_new_session, pass_fds, startupinfo, creationflags, umask, pipesize, process_group
    )
    return process

def Popen(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, *,
    text: bool | None = None, universal_newlines: Literal[True], encoding: str | None = None,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> Popen[str]:
    letters = _Letters(encoding, errors)
    process: Popen[str] = Popen(letters.decode, letters.encode, letters)
    process._start(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, restore_signals,
        start_new_session, pass_fds, startupinfo, creationflags, umask, pipesize, process_group
    )
    return process

def Popen(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, *,
    text: bool | None = None, universal_newlines: bool | None = None, encoding: str | None = None,
    errors: str, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> Popen[str]:
    letters = _Letters(encoding, errors)
    process: Popen[str] = Popen(letters.decode, letters.encode, letters)
    process._start(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, restore_signals,
        start_new_session, pass_fds, startupinfo, creationflags, umask, pipesize, process_group
    )
    return process

def Popen(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, *,
    text: Literal[False] | None = None, universal_newlines: Literal[False] | None = None,
    encoding: Literal[None] = None, errors: Literal[None] = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> Popen[bytes]:
    process: Popen[bytes] = Popen(_same, _same, None)
    process._start(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, restore_signals,
        start_new_session, pass_fds, startupinfo, creationflags, umask, pipesize, process_group
    )
    return process

def Popen(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, *,
    text: bool | None = None, universal_newlines: bool | None = None,
    encoding: str | None = None, errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> Popen[str | bytes]:
    letters: _Letters | None = None
    if text or universal_newlines or encoding is not None or errors is not None:
        letters = _Letters(encoding, errors)
    process: Popen[str | bytes] = Popen(_to_either(letters), _from_either(letters), letters)
    process._start(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, restore_signals,
        start_new_session, pass_fds, startupinfo, creationflags, umask, pipesize, process_group
    )
    return process

def run(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | None = None,
    capture_output: bool = False, timeout: int | float | None = None, check: bool = False, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: Literal[True], universal_newlines: bool | None = None, encoding: str | None = None,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> CompletedProcess[str]:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    if capture_output:
        if stdout is not None or stderr is not None:
            raise ValueError("stdout and stderr arguments may not be used with capture_output.")
        stdout = PIPE
        stderr = PIPE
    process = Popen(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, text=True, encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str](args, process.wait(), process._output(0), process._output(1))
    if check:
        done.check_returncode()
    return done

def run(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | None = None,
    capture_output: bool = False, timeout: int | float | None = None, check: bool = False, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: bool | None = None, universal_newlines: bool | None = None, encoding: str,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> CompletedProcess[str]:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    if capture_output:
        if stdout is not None or stderr is not None:
            raise ValueError("stdout and stderr arguments may not be used with capture_output.")
        stdout = PIPE
        stderr = PIPE
    process = Popen(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, text=True, encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str](args, process.wait(), process._output(0), process._output(1))
    if check:
        done.check_returncode()
    return done

def run(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | None = None,
    capture_output: bool = False, timeout: int | float | None = None, check: bool = False, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: bool | None = None, universal_newlines: Literal[True], encoding: str | None = None,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> CompletedProcess[str]:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    if capture_output:
        if stdout is not None or stderr is not None:
            raise ValueError("stdout and stderr arguments may not be used with capture_output.")
        stdout = PIPE
        stderr = PIPE
    process = Popen(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, text=True, encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str](args, process.wait(), process._output(0), process._output(1))
    if check:
        done.check_returncode()
    return done

def run(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | None = None,
    capture_output: bool = False, timeout: int | float | None = None, check: bool = False, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: bool | None = None, universal_newlines: bool | None = None, encoding: str | None = None,
    errors: str, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> CompletedProcess[str]:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    if capture_output:
        if stdout is not None or stderr is not None:
            raise ValueError("stdout and stderr arguments may not be used with capture_output.")
        stdout = PIPE
        stderr = PIPE
    process = Popen(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, text=True, encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str](args, process.wait(), process._output(0), process._output(1))
    if check:
        done.check_returncode()
    return done

def run(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: bytes | None = None,
    capture_output: bool = False, timeout: int | float | None = None, check: bool = False, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: Literal[False] | None = None, universal_newlines: Literal[False] | None = None,
    encoding: Literal[None] = None, errors: Literal[None] = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> CompletedProcess[bytes]:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    if capture_output:
        if stdout is not None or stderr is not None:
            raise ValueError("stdout and stderr arguments may not be used with capture_output.")
        stdout = PIPE
        stderr = PIPE
    process = Popen(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[bytes](args, process.wait(), process._output(0), process._output(1))
    if check:
        done.check_returncode()
    return done

def run(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | bytes | None = None,
    capture_output: bool = False, timeout: int | float | None = None, check: bool = False, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: bool | None = None, universal_newlines: bool | None = None,
    encoding: str | None = None, errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> CompletedProcess[str | bytes]:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    if capture_output:
        if stdout is not None or stderr is not None:
            raise ValueError("stdout and stderr arguments may not be used with capture_output.")
        stdout = PIPE
        stderr = PIPE
    process = Popen(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, text=text, universal_newlines=universal_newlines,
        encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str | bytes](args, process.wait(), process._output(0), process._output(1))
    if check:
        done.check_returncode()
    return done

def _finish[T](process: Popen[T], data: bytes | None, timeout: int | float | None) -> None:
    with process:
        try:
            process._exchange_all(data, timeout)
        except TimeoutExpired as error:
            process.kill()
            if _IS_WINDOWS:
                process._exchange_all(None, None)
                error.output, error.stderr = process._output(0), process._output(1)
            process.wait()
            raise
        except BaseException:
            process.kill()
            process.wait()
            raise

def check_output(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | None = None,
    timeout: int | float | None = None, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: Literal[True], universal_newlines: bool | None = None, encoding: str | None = None,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> str:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    process = Popen(
        args, bufsize, executable, stdin, PIPE, stderr, None, close_fds, shell, cwd, env, text=True, encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str](args, process.wait(), process._output(0), process._output(1))
    done.check_returncode()
    return done.stdout

def check_output(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | None = None,
    timeout: int | float | None = None, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: bool | None = None, universal_newlines: bool | None = None, encoding: str,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> str:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    process = Popen(
        args, bufsize, executable, stdin, PIPE, stderr, None, close_fds, shell, cwd, env, text=True, encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str](args, process.wait(), process._output(0), process._output(1))
    done.check_returncode()
    return done.stdout

def check_output(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | None = None,
    timeout: int | float | None = None, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: bool | None = None, universal_newlines: Literal[True], encoding: str | None = None,
    errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> str:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    process = Popen(
        args, bufsize, executable, stdin, PIPE, stderr, None, close_fds, shell, cwd, env, text=True, encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str](args, process.wait(), process._output(0), process._output(1))
    done.check_returncode()
    return done.stdout

def check_output(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | None = None,
    timeout: int | float | None = None, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: bool | None = None, universal_newlines: bool | None = None, encoding: str | None = None,
    errors: str, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> str:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    process = Popen(
        args, bufsize, executable, stdin, PIPE, stderr, None, close_fds, shell, cwd, env, text=True, encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str](args, process.wait(), process._output(0), process._output(1))
    done.check_returncode()
    return done.stdout

def check_output(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: bytes | None = None,
    timeout: int | float | None = None, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: Literal[False] | None = None, universal_newlines: Literal[False] | None = None,
    encoding: Literal[None] = None, errors: Literal[None] = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> bytes:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    process = Popen(
        args, bufsize, executable, stdin, PIPE, stderr, None, close_fds, shell, cwd, env, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[bytes](args, process.wait(), process._output(0), process._output(1))
    done.check_returncode()
    return done.stdout

def check_output(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], *, input: str | bytes | None = None,
    timeout: int | float | None = None, bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, text: bool | None = None, universal_newlines: bool | None = None,
    encoding: str | None = None, errors: str | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> str | bytes:
    if input is not None:
        if stdin is not None:
            raise ValueError("stdin and input arguments may not both be used.")
        stdin = PIPE
    process = Popen(
        args, bufsize, executable, stdin, PIPE, stderr, None, close_fds, shell, cwd, env, text=text, universal_newlines=universal_newlines,
        encoding=encoding, errors=errors, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    _finish(process, None if input is None else process._from(input), timeout)
    done = CompletedProcess[str | bytes](args, process.wait(), process._output(0), process._output(1))
    done.check_returncode()
    return done.stdout

def call(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, *,
    timeout: int | float | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> int:
    process = Popen(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, restore_signals=restore_signals,
        start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask, pipesize=pipesize, process_group=process_group
    )
    with process:
        try:
            return process.wait(timeout)
        except BaseException:
            process.kill()
            process.wait()
            raise

def check_call(
    args: str | _Path | list[str] | list[_Path] | list[str | _Path] | tuple[str, ...], bufsize: int = -1, executable: str | _Path | None = None,
    stdin: int | TextIOWrapper | _BufferedFile | None = None, stdout: int | TextIOWrapper | _BufferedFile | None = None,
    stderr: int | TextIOWrapper | _BufferedFile | None = None, preexec_fn: Literal[None] = None, close_fds: bool = True,
    shell: bool = False, cwd: str | _Path | None = None, env: Mapping[str, str] | None = None, *,
    timeout: int | float | None = None, restore_signals: bool = True,
    start_new_session: bool = False, pass_fds: Sequence[int] = (), startupinfo: STARTUPINFO | None = None, creationflags: int = 0,
    umask: int = -1, pipesize: int = -1,
    process_group: int | None = None
) -> int:
    code = call(
        args, bufsize, executable, stdin, stdout, stderr, None, close_fds, shell, cwd, env, timeout=timeout,
        restore_signals=restore_signals, start_new_session=start_new_session, pass_fds=pass_fds, startupinfo=startupinfo, creationflags=creationflags, umask=umask,
        pipesize=pipesize, process_group=process_group
    )
    if code != 0:
        raise CalledProcessError(code, args)
    return 0

def getstatusoutput(cmd: str, *, encoding: str | None = None, errors: str | None = None) -> tuple[int, str]:
    done = run(cmd, shell=True, stdout=PIPE, stderr=STDOUT, text=True, encoding=encoding, errors=errors)
    output = done.stdout
    return done.returncode, output[:-1] if output.endswith("\n") else output

def getoutput(cmd: str, *, encoding: str | None = None, errors: str | None = None) -> str:
    return getstatusoutput(cmd, encoding=encoding, errors=errors)[1]

# Writes a command as one text, with quotes the way that Windows reads them.
def list2cmdline(seq: Sequence[str]) -> str:
    result: list[str] = []
    for arg in seq:
        quoted = " " in arg or "\t" in arg or not arg
        text = ""
        slashes = 0
        for letter in arg:
            if letter == "\\":
                slashes += 1
                continue
            text += "\\" * (2 * slashes + 1 if letter == '"' else slashes) + letter
            slashes = 0
        text += "\\" * (2 * slashes if quoted else slashes)
        result.append(f'"{text}"' if quoted else text)
    return " ".join(result)
