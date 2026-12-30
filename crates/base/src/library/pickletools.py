# What a pickle says, one operation after the other.
# Later: OpcodeInfo.doc ArgumentDescriptor.reader ArgumentDescriptor.doc StackObject.obtype StackObject.doc
import sys
from io import BufferedIOBase, BytesIO, TextIOBase
from struct import StructReadFloat
from typing import Any, Iterator, final

UP_TO_NEWLINE = -1
TAKEN_FROM_ARGUMENT1 = -2
TAKEN_FROM_ARGUMENT4 = -3
TAKEN_FROM_ARGUMENT4U = -4
TAKEN_FROM_ARGUMENT8U = -5

@final
class ArgumentDescriptor:
    def __init__(self, name: str, n: int) -> None:
        self.name = name
        self.n = n

@final
class StackObject:
    def __init__(self, name: str) -> None:
        self.name = name

    def __repr__(self) -> str:
        return self.name

@final
class OpcodeInfo:
    def __init__(self, name: str, code: str, arg: ArgumentDescriptor | None, stack_before: list[StackObject],
                 stack_after: list[StackObject], proto: int, about: str) -> None:
        self.name = name
        self.code = code
        self.arg = arg
        self.stack_before = stack_before
        self.stack_after = stack_after
        self.proto = proto
        self._about = about

# The code, the name, the argument, what is taken from the stack, what is put there, the first protocol that has it,
# and what it is for.
_TABLE = r"""
    I|INT|decimalnl_short||int_or_bool|0|Push an integer or bool.
    J|BININT|int4||int|1|Push a four-byte signed integer.
    K|BININT1|uint1||int|1|Push a one-byte unsigned integer.
    M|BININT2|uint2||int|1|Push a two-byte unsigned integer.
    L|LONG|decimalnl_long||int|0|Push a long integer.
    \x8a|LONG1|long1||int|2|Long integer using one-byte length.
    \x8b|LONG4|long4||int|2|Long integer using four-byte length.
    S|STRING|stringnl||bytes_or_str|0|Push a Python string object.
    T|BINSTRING|string4||bytes_or_str|1|Push a Python string object.
    U|SHORT_BINSTRING|string1||bytes_or_str|1|Push a Python string object.
    B|BINBYTES|bytes4||bytes|3|Push a Python bytes object.
    C|SHORT_BINBYTES|bytes1||bytes|3|Push a Python bytes object.
    \x8e|BINBYTES8|bytes8||bytes|4|Push a Python bytes object.
    \x96|BYTEARRAY8|bytearray8||bytearray|5|Push a Python bytearray object.
    \x97|NEXT_BUFFER|||buffer|5|Push an out-of-band buffer object.
    \x98|READONLY_BUFFER||buffer|buffer|5|Make an out-of-band buffer object read-only.
    N|NONE|||None|0|Push None on the stack.
    \x88|NEWTRUE|||bool|2|Push True onto the stack.
    \x89|NEWFALSE|||bool|2|Push False onto the stack.
    V|UNICODE|unicodestringnl||str|0|Push a Python Unicode string object.
    \x8c|SHORT_BINUNICODE|unicodestring1||str|4|Push a Python Unicode string object.
    X|BINUNICODE|unicodestring4||str|1|Push a Python Unicode string object.
    \x8d|BINUNICODE8|unicodestring8||str|4|Push a Python Unicode string object.
    F|FLOAT|floatnl||float|0|Newline-terminated decimal float literal.
    G|BINFLOAT|float8||float|1|Float stored in binary form, with 8 bytes of data.
    ]|EMPTY_LIST|||list|1|Push an empty list.
    a|APPEND||list,any|list|0|Append an object to a list.
    e|APPENDS||list,mark,stackslice|list|1|Extend a list by a slice of stack objects.
    l|LIST||mark,stackslice|list|0|Build a list out of the topmost stack slice, after markobject.
    )|EMPTY_TUPLE|||tuple|1|Push an empty tuple.
    t|TUPLE||mark,stackslice|tuple|0|Build a tuple out of the topmost stack slice, after markobject.
    \x85|TUPLE1||any|tuple|2|Build a one-tuple out of the topmost item on the stack.
    \x86|TUPLE2||any,any|tuple|2|Build a two-tuple out of the top two items on the stack.
    \x87|TUPLE3||any,any,any|tuple|2|Build a three-tuple out of the top three items on the stack.
    }|EMPTY_DICT|||dict|1|Push an empty dict.
    d|DICT||mark,stackslice|dict|0|Build a dict out of the topmost stack slice, after markobject.
    s|SETITEM||dict,any,any|dict|0|Add a key+value pair to an existing dict.
    u|SETITEMS||dict,mark,stackslice|dict|1|Add an arbitrary number of key+value pairs to an existing dict.
    \x8f|EMPTY_SET|||set|4|Push an empty set.
    \x90|ADDITEMS||set,mark,stackslice|set|4|Add an arbitrary number of items to an existing set.
    \x91|FROZENSET||mark,stackslice|frozenset|4|Build a frozenset out of the topmost slice, after markobject.
    0|POP||any||0|Discard the top stack item, shrinking the stack by one item.
    2|DUP||any|any,any|0|Push the top stack item onto the stack again, duplicating it.
    (|MARK|||mark|0|Push markobject onto the stack.
    1|POP_MARK||mark,stackslice||1|Pop all the stack objects at and above the topmost markobject.
    g|GET|decimalnl_short||any|0|Read an object from the memo and push it on the stack.
    h|BINGET|uint1||any|1|Read an object from the memo and push it on the stack.
    j|LONG_BINGET|uint4||any|1|Read an object from the memo and push it on the stack.
    p|PUT|decimalnl_short|||0|Store the stack top into the memo.  The stack is not popped.
    q|BINPUT|uint1|||1|Store the stack top into the memo.  The stack is not popped.
    r|LONG_BINPUT|uint4|||1|Store the stack top into the memo.  The stack is not popped.
    \x94|MEMOIZE||any|any|4|Store the stack top into the memo.  The stack is not popped.
    \x82|EXT1|uint1||any|2|Extension code.
    \x83|EXT2|uint2||any|2|Extension code.
    \x84|EXT4|int4||any|2|Extension code.
    c|GLOBAL|stringnl_noescape_pair||any|0|Push a global object (module.attr) on the stack.
    \x93|STACK_GLOBAL||str,str|any|4|Push a global object (module.attr) on the stack.
    R|REDUCE||any,any|any|0|Push an object built from a callable and an argument tuple.
    b|BUILD||any,any|any|0|Finish building an object, via __setstate__ or dict update.
    i|INST|stringnl_noescape_pair|mark,stackslice|any|0|Build a class instance.
    o|OBJ||mark,any,stackslice|any|1|Build a class instance.
    \x81|NEWOBJ||any,any|any|2|Build an object instance.
    \x92|NEWOBJ_EX||any,any,any|any|4|Build an object instance.
    \x80|PROTO|uint1|||2|Protocol version indicator.
    .|STOP||any||0|Stop the unpickling machine.
    \x95|FRAME|uint8|||4|Indicate the beginning of a new frame.
    P|PERSID|stringnl_noescape||any|0|Push an object identified by a persistent ID.
    Q|BINPERSID||any|any|1|Push an object identified by a persistent ID.
"""

_SIZES = {
    "uint1": 1, "uint2": 2, "int4": 4, "uint4": 4, "uint8": 8, "float8": 8, "long1": -2, "string1": -2, "bytes1": -2,
    "unicodestring1": -2, "long4": -3, "string4": -3, "bytes4": -4, "unicodestring4": -4, "bytes8": -5,
    "bytearray8": -5, "unicodestring8": -5,
}

def _all_opcodes() -> list[OpcodeInfo]:
    arguments: dict[str, ArgumentDescriptor] = {}
    objects: dict[str, StackObject] = {}
    def stack(names: str) -> list[StackObject]:
        return [objects.setdefault(name, StackObject(name)) for name in names.split(",") if name]
    found: list[OpcodeInfo] = []
    for line in _TABLE.strip().split("\n"):
        code, name, argument, before, after, proto, about = line.strip().split("|")
        given: ArgumentDescriptor | None = None
        if argument:
            given = arguments.setdefault(argument, ArgumentDescriptor(argument, _SIZES.get(argument, -1)))
        letter = chr(int(code[2:], 16)) if len(code) > 1 else code
        found.append(OpcodeInfo(name, letter, given, stack(before), stack(after), int(proto), about))
    return found

opcodes = _all_opcodes()
code2op = {opcode.code: opcode for opcode in opcodes}

def _bytes(file: BufferedIOBase, count: int, kind: str) -> bytes:
    data = file.read(count)
    if len(data) != count:
        raise ValueError(f"not enough data in stream to read {kind}")
    return data

def _line(file: BufferedIOBase, kind: str) -> bytes:
    data = file.readline()
    if not data.endswith(b"\n"):
        raise ValueError(f"no newline found when trying to read {kind}")
    return data[:-1]

def _whole(file: BufferedIOBase, count: int, kind: str) -> bytes:
    if count > sys.maxsize:
        raise ValueError(f"{kind} byte count > sys.maxsize: {count}")
    data = file.read(count)
    if len(data) != count:
        raise ValueError(f"expected {count} bytes in a {kind}, but only {len(data)} remain")
    return data

def _number(file: BufferedIOBase, kind: str) -> int:
    match kind:
        case "uint1":
            return _bytes(file, 1, kind)[0]
        case "uint2":
            return int.from_bytes(_bytes(file, 2, kind), "little")
        case "int4":
            return int.from_bytes(_bytes(file, 4, kind), "little", signed=True)
        case "uint4":
            return int.from_bytes(_bytes(file, 4, kind), "little")
    return int.from_bytes(_bytes(file, 8, kind), "little")

def _quoted(file: BufferedIOBase) -> str:
    data = _line(file, "stringnl")
    quote = data[:1]
    if quote != b'"' and quote != b"'":
        raise ValueError(f"no string quotes around {data!r}")
    if not data.endswith(quote):
        raise ValueError(f"string quote {quote!r} not found at both ends of {data!r}")
    # Only a `str` with any character knows `\\u`, `\\U` and `\\N`.
    parts = [part.replace(b"\\u", b"\\\\u").replace(b"\\U", b"\\\\U").replace(b"\\N", b"\\\\N")
             for part in data[1:-1].split(b"\\\\")]
    try:
        return b"\\\\".join(parts).decode("unicode_escape")
    except UnicodeDecodeError as error:
        if error.reason.startswith("\\"):
            raise ValueError("Trailing \\ in string")
        raise ValueError(f"invalid \\x escape at position {error.start}")

def _argument(file: BufferedIOBase, kind: str) -> Any:
    match kind:
        case "uint1" | "uint2" | "int4" | "uint4" | "uint8":
            return _number(file, kind)
        case "decimalnl_short":
            data = _line(file, "stringnl")
            if data == b"00" or data == b"01":
                return data == b"01"
            return int(data)
        case "decimalnl_long":
            data = _line(file, "stringnl")
            return int(data[:-1] if data.endswith(b"L") else data)
        case "long1":
            return int.from_bytes(_bytes(file, _number(file, "uint1"), kind), "little", signed=True)
        case "long4":
            count = _number(file, "int4")
            if count < 0:
                raise ValueError(f"long4 byte count < 0: {count}")
            return int.from_bytes(_bytes(file, count, kind), "little", signed=True)
        case "stringnl":
            return _quoted(file)
        case "stringnl_noescape":
            return _line(file, "stringnl").decode()
        case "stringnl_noescape_pair":
            module = _line(file, "stringnl").decode()
            return f"{module} {_line(file, 'stringnl').decode()}"
        case "string1":
            return _whole(file, _number(file, "uint1"), kind).decode("latin-1")
        case "string4":
            count = _number(file, "int4")
            if count < 0:
                raise ValueError(f"string4 byte count < 0: {count}")
            return _whole(file, count, kind).decode("latin-1")
        case "bytes1":
            return _whole(file, _number(file, "uint1"), kind)
        case "bytes4":
            return _whole(file, _number(file, "uint4"), kind)
        case "bytes8":
            return _whole(file, _number(file, "uint8"), kind)
        case "bytearray8":
            return bytearray(_whole(file, _number(file, "uint8"), kind))
        case "unicodestring1":
            return _whole(file, _number(file, "uint1"), kind).decode("utf-8", "surrogatepass")
        case "unicodestring4":
            return _whole(file, _number(file, "uint4"), kind).decode("utf-8", "surrogatepass")
        case "unicodestring8":
            return _whole(file, _number(file, "uint8"), kind).decode("utf-8", "surrogatepass")
        case "unicodestringnl":
            return _line(file, kind).decode("raw-unicode-escape")
        case "floatnl":
            return float(_line(file, "stringnl"))
    return StructReadFloat(_bytes(file, 8, "float8"), 0, 8, 0)

def genops(pickle: bytes | bytearray | BufferedIOBase) -> Iterator[tuple[OpcodeInfo, Any, int | None]]:
    file: BufferedIOBase = pickle if isinstance(pickle, BufferedIOBase) else BytesIO(bytes(pickle))
    while True:
        at = file.tell()
        code = file.read(1)
        opcode = code2op.get(code.decode("latin-1"))
        if opcode is None:
            if not code:
                raise ValueError("pickle exhausted before seeing STOP")
            raise ValueError(f"at position {at}, opcode {code!r} unknown")
        value: Any = None
        if opcode.arg is not None:
            value = _argument(file, opcode.arg.name)
        yield opcode, value, at
        if code == b".":
            return

# The number under which an operation stores or gets something. Python takes `True` for 1.
def _key(value: Any) -> int:
    return int(value) if isinstance(value, int) else 0

def _say(text: str, out: TextIOBase | None) -> None:
    if out is None:
        sys.stdout.write(text)
    else:
        out.write(text)

def dis(pickle: bytes | bytearray | BufferedIOBase, out: TextIOBase | None = None,
        memo: dict[int, StackObject] | None = None, indentlevel: int = 4, annotate: int = 0) -> None:
    known = {} if memo is None else memo
    stack: list[StackObject] = []
    marks: list[int | None] = []
    highest = -1
    column = annotate
    for opcode, value, at in genops(pickle):
        name, before, after = opcode.name, opcode.stack_before, opcode.stack_after
        line = "" if at is None else f"{at:5d}: "
        start = len(line)
        line += f"{repr(opcode.code)[1:-1]:<4} {' ' * indentlevel * len(marks)}{name}"
        highest = max(highest, opcode.proto)
        count = len(before)
        note = ""
        problem = ""
        has_mark = any(one.name == "mark" for one in before)
        if has_mark or name == "POP" and stack and stack[-1].name == "mark":
            if marks:
                place = marks.pop()
                note = "(MARK at unknown opcode offset)" if place is None else f"(MARK at {place})"
                while stack.pop().name != "mark":
                    pass
                count = [one.name for one in before].index("mark") if has_mark else 0
            else:
                problem = "no MARK exists on stack"
        if name in ("PUT", "BINPUT", "LONG_BINPUT", "MEMOIZE"):
            number = len(known)
            if name == "MEMOIZE":
                note = f"(as {number})"
            else:
                number = _key(value)
            if not stack:
                problem = "stack is empty -- can't store into memo"
            elif stack[-1].name == "mark":
                problem = "can't store markobject in the memo"
            else:
                known[number] = stack[-1]
        elif name in ("GET", "BINGET", "LONG_BINGET"):
            number = _key(value)
            if number in known:
                after = [known[number]]
            else:
                problem = f"memo key {value!r} has never been stored into"
        if value is not None or note:
            line += " " * (10 - len(name))
            if value is not None:
                line += " " + (ascii(value) if name in ("STRING", "BINSTRING", "SHORT_BINSTRING") else repr(value))
            if note:
                line += " " + note
        if annotate:
            size = len(line) - start
            line += " " * (column - size)
            column = max(size, column)
            if column > 50:
                column = annotate
            line += " " + opcode._about
        _say(line + "\n", out)
        if problem:
            raise ValueError(problem)
        if len(stack) < count:
            raise ValueError(f"tries to pop {count} items from stack with only {len(stack)} items")
        if count:
            del stack[-count:]
        if any(one.name == "mark" for one in after):
            marks.append(at)
        stack.extend(after)
    _say(f"highest protocol among opcodes = {highest}\n", out)
    if stack:
        raise ValueError(f"stack not empty after STOP: {stack!r}")

# Collects operations in frames, as a pickler does.
@final
class _Frames:
    def __init__(self, proto: int) -> None:
        self.all = bytearray()
        self._frame = bytearray()
        self._has_frames = proto >= 4

    def add(self, data: bytes) -> None:
        is_large = len(data) > 65536
        if is_large or len(self._frame) >= 65536:
            self.end()
        if is_large or not self._has_frames:
            self.all += data
        else:
            self._frame += data

    def end(self) -> None:
        if len(self._frame) >= 4:
            self.all += b"\x95" + len(self._frame).to_bytes(8, "little")
        self.all += self._frame
        self._frame = bytearray()

def _numbered(short: bytes, long: bytes, text: bytes, number: int, proto: int) -> bytes:
    if proto < 1:
        return text + str(number).encode() + b"\n"
    return short + bytes([number]) if number < 256 else long + number.to_bytes(4, "little")

def optimize(p: bytes | bytearray) -> bytes:
    data = bytes(p)
    file = BytesIO(data)
    # Where each operation starts and ends, or the number that it stores or gets.
    parts: list[tuple[str, int, int]] = []
    stored: set[int] = set()
    used: set[int] = set()
    proto = 0
    head = b""
    for opcode, value, at in genops(file):
        start, name = at or 0, opcode.name
        number = _key(value)
        if "PUT" in name or name == "MEMOIZE":
            if name == "MEMOIZE":
                number = len(stored)
            stored.add(number)
            parts.append(("put", number, 0))
        elif "FRAME" in name:
            pass
        elif "GET" in name:
            proto = max(proto, opcode.proto)
            used.add(number)
            parts.append(("get", number, 0))
        elif name == "PROTO":
            proto = max(proto, number)
            if start == 0:
                head = data[:file.tell()]
            else:
                parts.append(("", start, file.tell()))
        else:
            parts.append(("", start, file.tell()))
    frames = _Frames(proto)
    frames.all += head
    numbers: dict[int, int] = {}
    for kind, start, end in parts:
        if kind == "put":
            if start in used:
                number = len(numbers)
                numbers[start] = number
                frames.add(b"\x94" if proto >= 4 else _numbered(b"q", b"r", b"p", number, proto))
        elif kind == "get":
            frames.add(_numbered(b"h", b"j", b"g", numbers[start], proto))
        else:
            frames.add(data[start:end])
    frames.end()
    return bytes(frames.all)
