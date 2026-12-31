# Values that most programs only write down where something uses them at once: a `range` or `slice`
# that somebody keeps, views of bytes, and complex numbers.

from typing import Any, Callable, Iterable, Iterator, Never, Protocol, cast, final

def RefuseLater(allowed: bool, text: str) -> None: ...
def RefuseValue(allowed: bool, text: str) -> None: ...
def RefuseZero(allowed: bool, text: str) -> None: ...
def SysPlatform() -> str: ...

@final
class _ellipsis:
    def __repr__(self) -> str:
        return "Ellipsis"

_Ellipsis = _ellipsis()

@final
class _code_object:
    def __init__(self, co_filename: str) -> None:
        self.co_filename = co_filename
        self.co_name = "<module>"
        self.co_firstlineno = 1


# The attributes of an object, which `vars` and `__dict__` show. An object can change afterwards, so
# they are looked up whenever somebody asks. The compiler writes what `Attributes` is for a class.
def Attributes[T](value: T, found: dict[str, Any]) -> dict[str, Any]: ...

def _attributes_of[T](value: T, found: dict[str, Any]) -> dict[str, Any]:
    return Attributes(value, found)

def _vars[T](value: T) -> _attributes:
    return _attributes(lambda: _attributes_of(value, {}))

# For a program that uses the function itself as a value.
def vars[T](value: T) -> _attributes:
    return _vars(value)

# The same where the code only uses some of them. The compiler finds those without the dictionary.
def _own_dict[T](value: T) -> _attributes:
    return _attributes(lambda: {})

def _own_get[T](value: T, name: str) -> Any:
    return _own_dict(value).get(name, None)

def _own_pop[T](value: T, name: str) -> Any:
    found: Any = _own_dict(value)[name]
    del _own_dict(value)[name]
    return found

def _own_pop_or[T, D](value: T, name: str, other: D) -> Any:
    try:
        return _own_pop(value, name)
    except KeyError:
        return other

def _own_or_new[T, D](value: T, name: str, new: D) -> Any:
    try:
        return _own_dict(value)[name]
    except KeyError:
        _own_dict(value)[name] = new
        return new

def _own_update[T, D](value: T, items: dict[str, D]) -> None:
    for name, item in items.items():
        _own_dict(value)[name] = item

def _own_update_like[T](value: T, items: _attributes) -> None:
    _own_update(value, items._dict())

def _own_clear[T](value: T) -> None:
    for name in list(_attributes_of(value, {})):
        del _own_dict(value)[name]

@final
class _attributes:
    def __init__(self, read: Callable[[], dict[str, Any]]) -> None:
        self._read = read

    def _as_any(self) -> Any:
        return self._read()

    def _dict(self) -> dict[str, Any]:
        return self._read()

    def __getitem__(self, key: str) -> Any:
        return self._read()[key]

    def __len__(self) -> int:
        return len(self._read())

    def __contains__(self, key: str) -> bool:
        return key in self._read()

    def __iter__(self) -> Iterator[str]:
        yield from self._read()

    def __repr__(self) -> str:
        return str(self._read())

# For `vars(x)` and `x.__dict__`, if `x` is of none of the classes in the program that have one.
def _no_attributes(x: Any) -> Never:
    kind = type(x).__name__
    has_none = (
        "NoneType", "bool", "int", "float", "complex", "str", "bytes", "bytearray", "list", "tuple", "dict", "set",
        "frozenset", "range", "slice", "generator", "deque", "defaultdict", "date", "datetime", "time", "timedelta",
        "Decimal", "Pattern", "Match",
    )
    RefuseLater(kind in has_none, "the dictionary with the attributes of this value of an `Any` is not supported yet")
    raise AttributeError(f"'{kind}' object has no attribute '__dict__'")

def _dict_of_any(x: Any) -> _attributes:
    _attributes_of(x, {})
    return _attributes(lambda: _attributes_of(x, {}))

def _vars_of_any(x: Any) -> _attributes:
    try:
        return _dict_of_any(x)
    except AttributeError:
        raise TypeError("vars() argument must have __dict__ attribute") from None

# What the functions do that the compiler writes for `getattr`, `setattr` and `delattr`.
def _missing(kind: str, name: str, names: str) -> Never:
    error = AttributeError(f"'{kind}' object has no attribute '{name}'")
    ErrorNear(error, name, names)
    raise error

def ErrorNear(error: BaseException, name: str, names: str) -> None: ...

def _missing_in_class(kind: str, name: str) -> Never:
    raise AttributeError(f"type object '{kind}' has no attribute '{name}'")

def _no_key(name: str) -> Never:
    raise KeyError(name)

def _no_place(kind: str, name: str) -> Never:
    raise AttributeError(f"'{kind}' object has no attribute '{name}' and no __dict__ for setting new attributes")

def _empty(name: str) -> Never:
    raise AttributeError(name)

def _no_setter(kind: str, name: str) -> Never:
    raise AttributeError(f"property '{name}' of '{kind}' object has no setter")

def _no_deleter(kind: str, name: str) -> Never:
    raise AttributeError(f"property '{name}' of '{kind}' object has no deleter")

# A class can say what its objects do as attributes of another class, but need not say all of it.
def _no_descriptor(name: str) -> Never:
    raise AttributeError(name)

# Stands for any class in the annotation `type`. Nobody makes an object of it.
class _type:
    pass

# A class in a place that takes anything. There is one object for each class, so that two of them are
# the same if the classes are. The compiler knows the number of each class, and those of all above it.
@final
class _HeldClass:
    def __init__(self, number: int, text: str, name: str, qualname: str, module: str, above: str, kind: str) -> None:
        self._number = number
        self._text = text
        self._above = above
        self._kind = kind
        self.__name__ = name
        self.__qualname__ = qualname
        self.__module__ = module

    def __repr__(self) -> str:
        return self._text

_held_classes: dict[int, _HeldClass] = {}

def _held_class(number: int, text: str, name: str, qualname: str, module: str, above: str, kind: str) -> _HeldClass:
    if number not in _held_classes:
        _held_classes[number] = _HeldClass(number, text, name, qualname, module, above, kind)
    return _held_classes[number]

# The name of the class of a class.
def _kind_of_held(held: _HeldClass) -> str:
    RefuseLater(held._kind != "", "the class of a class of the library is not supported yet")
    return held._kind

# The module of that class.
def _module_of_held(held: _HeldClass) -> str:
    match _kind_of_held(held):
        case "EnumType":
            return "enum"
        case "ABCMeta":
            return "abc"
        case "_ProtocolMeta":
            return "typing"
        case _:
            return "builtins"

# The class of a class. All of them are below `type`, whose number the compiler knows. The others get
# `free` and those below it, which no class has.
def _type_of_held(held: _HeldClass, number: int, above: str, free: int) -> _HeldClass:
    name, module = _kind_of_held(held), _module_of_held(held)
    if name == "type":
        return _held_class(number, "<class 'type'>", name, name, module, above, "type")
    number = free - ("EnumType", "ABCMeta", "_ProtocolMeta").index(name)
    if name == "_ProtocolMeta":
        above += f" {number + 1} "
    return _held_class(number, f"<class '{module}.{name}'>", name, name, module, f"{above} {number} ", "type")

# `isinstance` and `issubclass` for classes that only the running program knows.
def _is_instance[T](value: T, kind: _HeldClass) -> bool:
    return _is_subclass(type(value), kind)

def _is_subclass(one: _HeldClass, kind: _HeldClass) -> bool:
    if f" {kind._number} " in one._above:
        return True
    # A protocol or an abstract class of the library also takes classes that aren't below it.
    RefuseLater(kind._kind != "", "asking for this class with a value that isn't written there is not supported yet")
    return False

def _is_instance_of_any[T](value: T, kind: Any) -> bool:
    return _is_below_any(type(value), kind, "isinstance() arg 2 must be a type, a tuple of types, or a union")

def _is_subclass_of_any(one: Any, kind: Any) -> bool:
    if not isinstance(one, _HeldClass):
        raise TypeError("issubclass() arg 1 must be a class")
    return _is_below_any(one, kind, "issubclass() arg 2 must be a class, a tuple of classes, or a union")

def _as_any(value: Any) -> Any:
    return value

def _is_below_any(one: _HeldClass, kind: Any, problem: str) -> bool:
    if isinstance(kind, _HeldClass):
        return _is_subclass(one, kind)
    if not isinstance(kind, tuple):
        raise TypeError(problem)
    for part in cast("tuple[Any, ...]", kind):
        if _is_below_any(one, part, problem):
            return True
    return False

# What an object has beside the attributes that its class mentions, by its name.
def _has_name(all: dict[str, Any] | None, name: str) -> bool:
    return all is not None and name in all

def _name_of(all: dict[str, Any] | None, name: str) -> Any:
    return None if all is None else all.get(name)

def _with_name(all: dict[str, Any] | None, name: str, value: Any) -> dict[str, Any]:
    found: dict[str, Any] = {} if all is None else all
    found[name] = value
    return found

def _drop_name(all: dict[str, Any] | None, name: str) -> None:
    if all is not None:
        all.pop(name, None)

def _with_place(all: dict[str, Any] | None, name: str) -> dict[str, Any]:
    found: dict[str, Any] = {} if all is None else all
    if name not in found:
        found[name] = None
    return found

def _with_extras(found: dict[str, Any], extras: dict[str, Any] | None) -> dict[str, Any]:
    if extras is not None:
        for name, value in extras.items():
            found[name] = value
    return found

# The attributes of an object that notes in which order it gets them, except for the first ones.
def _in_order(found: dict[str, Any], extras: dict[str, Any] | None, first: str) -> dict[str, Any]:
    ordered: dict[str, Any] = {name: found.get(name) for name in first.split()}
    if extras is not None:
        for name, value in extras.items():
            ordered[name] = found.get(name, value)
    return ordered

def _add_names(found: list[str], extras: dict[str, Any] | None) -> None:
    if extras is not None:
        found.extend(name for name in extras if name not in found)
        found.sort()

# The program has stopped before this.
def _refused() -> Never:
    while True:
        pass

# Whether a name is one of those in a text with a space between them.
def _is_among(name: str, names: str) -> bool:
    return name in names.split(" ")

# The names that `dir` lists. The compiler writes what `Names` is for a class.
def Names[T](value: T, found: list[str]) -> list[str]: ...

def _names_of[T](value: T, found: list[str]) -> list[str]:
    return Names(value, found)

def _names_of_class[T](value: type[T], found: list[str]) -> list[str]:
    return Names(value, found)

def _dir[T](value: T) -> list[str]:
    return _names_of(value, [])

# What a class says itself about the names of its objects, and what Python says.
def _dir_by_class[T](value: T) -> list[str]:
    return sorted(value.__dir__())

def _dir_by_python[T](value: T) -> list[str]:
    return _names_of(value, [])

def _dir_of_class[T](value: type[T]) -> list[str]:
    return _names_of_class(value, [])

# A `range` that somebody keeps. Loops over it know its first three attributes, and their order.
@final
class _range:
    def __init__(self, start: int, stop: int | None = None, step: int = 1, /) -> None:
        RefuseValue(step != 0, "range() arg 3 must not be zero")
        self._start = 0 if stop is None else start
        self._stop = start if stop is None else stop
        self._step = step

    @property
    def start(self) -> int:
        return self._start

    @property
    def stop(self) -> int:
        return self._stop

    @property
    def step(self) -> int:
        return self._step

    def __iter__(self) -> Iterator[int]:
        for number in range(self._start, self._stop, self._step):
            yield number

    def __reversed__(self) -> Iterator[int]:
        for number in reversed(range(self._start, self._stop, self._step)):
            yield number

    def _size(self) -> int:
        step = self._step
        distance = self._stop - self._start
        if step > 0 and distance > 0:
            return (distance - 1) // step + 1
        if step < 0 and distance < 0:
            return (-distance - 1) // -step + 1
        return 0

    def __len__(self) -> int:
        size = self._size()
        if size > 0x7FFF_FFFF_FFFF_FFFF:
            raise OverflowError("Python int too large to convert to C ssize_t")
        return size

    def __bool__(self) -> bool:
        return self._start < self._stop if self._step > 0 else self._stop < self._start

    def __contains__(self, number: int) -> bool:
        start, stop, step = self._start, self._stop, self._step
        if step > 0:
            return start <= number < stop and (number - start) % step == 0
        return step < 0 and stop < number <= start and (start - number) % -step == 0

    def __contains__(self, number: bool) -> bool:
        return int(number) in self

    def __contains__(self, number: float) -> bool:
        return number.is_integer() and int(number) in self

    def __getitem__(self, at: int) -> int:
        size = self._size()
        place = at + size if at < 0 else at
        if not 0 <= place < size:
            raise IndexError("range object index out of range")
        return self._start + place * self._step

    def __getitem__(self, part: slice) -> _range:
        start, stop, step = part.indices(self._size())
        return _range(self._start + start * self._step, self._start + stop * self._step, step * self._step)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, _range):
            return NotImplemented
        size = self._size()
        if size != other._size() or size == 0:
            return size == other._size()
        return self._start == other._start and (size == 1 or self._step == other._step)

    def __hash__(self) -> int:
        size = self._size()
        first = None if size == 0 else self._start
        return hash((size, first, None if size < 2 else self._step))

    def __repr__(self) -> str:
        if self._step == 1:
            return f"range({self._start}, {self._stop})"
        return f"range({self._start}, {self._stop}, {self._step})"

    def index(self, number: int, /) -> int:
        if number not in self:
            raise ValueError("range.index(x): x not in range")
        return (number - self._start) // self._step

    def count(self, number: int, /) -> int:
        return int(number in self)

# What stands between the brackets of `items[1:3]`, as a value.
@final
class slice:
    def __init__(self, start: int | None, stop: int | None, step: int | None = None, /) -> None:
        self._start = start
        self._stop = stop
        self._step = step

    @property
    def start(self) -> int | None:
        return self._start

    @property
    def stop(self) -> int | None:
        return self._stop

    @property
    def step(self) -> int | None:
        return self._step

    def indices(self, size: int, /) -> tuple[int, int, int]:
        if size < 0:
            raise ValueError("length should not be negative")
        step = 1 if self._step is None else self._step
        if step == 0:
            raise ValueError("slice step cannot be zero")
        low, high = (0, size) if step > 0 else (-1, size - 1)
        start, stop = self._start, self._stop
        if start is None:
            start = low if step > 0 else high
        else:
            start = max(start + size, low) if start < 0 else min(start, high)
        if stop is None:
            stop = high if step > 0 else low
        else:
            stop = max(stop + size, low) if stop < 0 else min(stop, high)
        return (start, stop, step)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, slice):
            return NotImplemented
        return self._start == other._start and self._stop == other._stop and self._step == other._step

    def _order(self, other: slice) -> int:
        # Below, at or above zero, like for tuples.
        for a, b in ((self._start, other._start), (self._stop, other._stop), (self._step, other._step)):
            if a != b:
                if a is None or b is None:
                    RefuseLater(False, "the order of a slice with `None` is not supported yet")
                    return 0
                return -1 if a < b else 1
        return 0

    def __lt__(self, other: slice) -> bool:
        return self._order(other) < 0

    def __le__(self, other: slice) -> bool:
        return self._order(other) <= 0

    def __gt__(self, other: slice) -> bool:
        return self._order(other) > 0

    def __ge__(self, other: slice) -> bool:
        return self._order(other) >= 0

    def __hash__(self) -> int:
        # A tuple mixes how many parts it has into the same sum.
        most = 0xFFFF_FFFF_FFFF_FFFF
        mixed = hash((self._start, self._stop, self._step)) - 2870177450013471925 & most
        return mixed - most - 1 if mixed > most >> 1 else mixed

    def __repr__(self) -> str:
        return f"slice({self._start}, {self._stop}, {self._step})"

def slice(stop: int | None, /) -> slice:
    return slice(None, stop, None)

# How many views there are of this, after a change of their number. Three are never fewer again.
def BytesViews(data: bytearray, change: int) -> int: ...
def BytesOwners(view: memoryview) -> int: ...

# The compiler calls this after everything that can change a size, if there is a `memoryview`.
def _resized(data: bytearray, before: int) -> None:
    if len(data) != before and BytesViews(data, 0) > 0:
        RefuseLater(False, "changing the size of a `bytearray` while a `memoryview` of it can still be there, "
            "which `with` or `.release()` ends, is not supported yet")

# What all views have in common, for `_bytes_of`, `_bytearray_of` and `_bytes_in_one_piece`, that were made of one.
class _Viewed:
    def __init__(self, data: bytes | bytearray) -> None:
        self.data = data
        self.views = 0
        if isinstance(data, bytearray):
            _resized(data, len(data))

    def change(self, by: int) -> None:
        was_seen = self.views > 0
        self.views += by
        data = self.data
        if was_seen != (self.views > 0) and isinstance(data, bytearray):
            BytesViews(data, by)

_SIZES_IN_VIEWS = {"B": 1, "H": 2, "I": 4, "L": 4 if SysPlatform() == "win32" else 8, "Q": 8, "N": 8}

class _HasBuffer(Protocol):
    def __buffer__(self, flags: int, /) -> memoryview: ...

@final
class memoryview:
    def __init__(self, object: bytes | bytearray | memoryview) -> None:
        if isinstance(object, memoryview):
            object._check()
            self._whole = object._whole
            self._start, self._size, self._step = object._start, object._size, object._step
            self._format, self._width, self._is_fixed = object._format, object._width, object._is_fixed
        else:
            self._whole = _Viewed(object)
            self._start, self._size, self._step = 0, len(object), 1
            self._format, self._width, self._is_fixed = "B", 1, isinstance(object, bytes)
        self._is_released = False
        self._is_counted = True
        # Whether this is a view of an object with a `__buffer__`.
        self._is_hidden = False
        self._whole.change(1)

    # The compiler calls this for a view that is gone after its only use.
    def _give_back(self) -> None:
        if self._is_counted:
            self._is_counted = False
            self._whole.change(-1)

    # The same for one that a function got, once that is over and unless somebody still has it.
    def _passed(self) -> None:
        if BytesOwners(self) == 1:
            self._give_back()

    def _check(self) -> None:
        RefuseValue(not self._is_released, "operation forbidden on released memoryview object")

    def release(self) -> None:
        self._is_released = True
        self._give_back()

    def __enter__(self) -> memoryview:
        self._check()
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.release()

    @property
    def obj(self) -> bytes | bytearray:
        self._check()
        RefuseLater(not self._is_hidden, "`obj` of a view of an object with `__buffer__` is not supported yet")
        return self._whole.data

    @property
    def nbytes(self) -> int:
        self._check()
        return self._size * self._width

    @property
    def itemsize(self) -> int:
        self._check()
        return self._width

    @property
    def format(self) -> str:
        self._check()
        return self._format

    @property
    def ndim(self) -> int:
        self._check()
        return 1

    @property
    def shape(self) -> tuple[int, ...]:
        self._check()
        return (self._size,)

    @property
    def strides(self) -> tuple[int, ...]:
        self._check()
        return (self._step,)

    @property
    def suboffsets(self) -> tuple[int, ...]:
        self._check()
        return ()

    @property
    def readonly(self) -> bool:
        self._check()
        return self._is_fixed

    @property
    def c_contiguous(self) -> bool:
        self._check()
        return self._size < 2 or self._step == self._width

    @property
    def f_contiguous(self) -> bool:
        return self.c_contiguous

    @property
    def contiguous(self) -> bool:
        return self.c_contiguous

    def __len__(self) -> int:
        self._check()
        return self._size

    # The number that starts at a byte.
    def _number(self, at: int) -> int:
        data = self._whole.data
        if isinstance(data, bytes):
            number = data[at]
            for more in range(1, self._width):
                number |= data[at + more] << 8 * more
        else:
            number = data[at]
            for more in range(1, self._width):
                number |= data[at + more] << 8 * more
        bits = 8 * self._width
        return number - (1 << bits) if self._format[-1].islower() and number >> bits - 1 else number

    def _place(self, index: int) -> int:
        place = index + self._size if index < 0 else index
        if not 0 <= place < self._size:
            raise IndexError("index out of bounds on dimension 1")
        return self._start + place * self._step

    # Where a part starts, how many there are, and how far the next one is.
    def _part(self, key: slice) -> tuple[int, int, int]:
        start, stop, step = key.indices(self._size)
        count = (stop - start + step - (1 if step > 0 else -1)) // step
        return self._start + start * self._step, max(count, 0), step * self._step

    def __getitem__(self, key: int) -> int:
        self._check()
        return self._number(self._place(key))

    def __getitem__(self, key: slice) -> memoryview:
        part = memoryview(self)
        part._start, part._size, part._step = self._part(key)
        return part

    def _change(self, at: int, value: int) -> None:
        data = self._whole.data
        if isinstance(data, bytearray):
            for more in range(self._width):
                data[at + more] = value >> 8 * more & 255

    def __setitem__(self, key: int | slice, value: int | bytes | bytearray | memoryview) -> None:
        self._check()
        if self._is_fixed:
            raise TypeError("cannot modify read-only memory")
        if isinstance(key, int):
            at = self._place(key)
            if not isinstance(value, int):
                raise TypeError(f"memoryview: invalid type for format '{self._format}'")
            bits = 8 * self._width
            is_signed = self._format[-1].islower()
            if not (-1 << bits - 1 if is_signed else 0) <= value < 1 << (bits - 1 if is_signed else bits):
                raise ValueError(f"memoryview: invalid value for format '{self._format}'")
            self._change(at, value)
            return
        if isinstance(value, int):
            raise TypeError("memoryview: a bytes-like object is required, not 'int'")
        with memoryview(value) as other:
            at, size, step = self._part(key)
            items, format = other.tolist(), other._format
            if len(items) != size or format.removeprefix("@") != self._format.removeprefix("@"):
                raise ValueError("memoryview assignment: lvalue and rvalue have different structures")
            for place, item in enumerate(items):
                self._change(at + place * step, item)

    def __iter__(self) -> Iterator[int]:
        self._check()
        for place in range(self._size):
            self._check()
            yield self._number(self._start + place * self._step)

    def __reversed__(self) -> Iterator[int]:
        for number in reversed(self.tolist()):
            yield number

    def __contains__(self, item: int) -> bool:
        return item in self.tolist()

    def __eq__(self, other: object) -> bool:
        if isinstance(other, memoryview):
            if self._is_released or other._is_released:
                return self is other
            return self.tolist() == other.tolist()
        if self._is_released:
            return False
        return self.tolist() == list(other) if isinstance(other, (bytes, bytearray)) else False

    def __hash__(self) -> int:
        self._check()
        if not self._is_fixed:
            raise ValueError("cannot hash writable memoryview object")
        if self._format[-1] not in "Bb":
            raise ValueError("memoryview: hashing is restricted to formats 'B', 'b' or 'c'")
        if isinstance(self._whole.data, bytearray):
            raise TypeError("unhashable type: 'bytearray'")
        return hash(self.tobytes())

    def tolist(self) -> list[int]:
        self._check()
        return [self._number(self._start + place * self._step) for place in range(self._size)]

    def tobytes(self, order: str | None = "C") -> bytes:
        self._check()
        if order is not None and order not in ("C", "F", "A"):
            raise ValueError("order must be 'C', 'F' or 'A'")
        data, start, end = self._whole.data, self._start, self._start + self._size * self._width
        if self._step == self._width or self._size < 2:
            return data[start:end] if isinstance(data, bytes) else bytes(data[start:end])
        found = bytearray()
        for place in range(self._size):
            at = start + place * self._step
            found.extend(data[at:at + self._width])
        return bytes(found)

    def hex(self) -> str:
        return self.tobytes().hex()

    def hex(self, sep: str | bytes, bytes_per_sep: int = 1) -> str:
        return self.tobytes().hex(sep, bytes_per_sep)

    def count(self, value: int, /) -> int:
        return self.tolist().count(value)

    def index(self, value: int, start: int = 0, stop: int = 9223372036854775807, /) -> int:
        items = self.tolist()
        start = max(start + self._size, 0) if start < 0 else start
        stop = stop + self._size if stop < 0 else min(stop, self._size)
        for place in range(start, stop):
            if items[place] == value:
                return place
        raise ValueError("memoryview.index(x): x not found")

    def toreadonly(self) -> memoryview:
        view = memoryview(self)
        view._is_fixed = True
        return view

    def __buffer__(self, flags: int, /) -> memoryview:
        return memoryview(self)

    def cast(self, format: str, /) -> memoryview:
        self._check()
        plain, own = format.removeprefix("@"), self._format.removeprefix("@")
        is_other = plain in ("c", "e", "f", "d", "Zf", "Zd", "P", "?") or not format.isascii()
        RefuseLater(not is_other, "a `memoryview` of anything but whole numbers is not supported yet")
        if len(plain) != 1 or plain not in "BbHhIiLlQqNn":
            raise ValueError("memoryview: destination format must be a native format prefixed with an optional '@'")
        if not self.c_contiguous:
            raise TypeError("memoryview: casts are restricted to C-contiguous views")
        if plain not in "Bb" and own not in "Bb":
            raise TypeError("memoryview: cannot cast between two non-byte formats")
        size, width = self._size * self._width, _SIZES_IN_VIEWS[plain.upper()]
        if size % width != 0:
            raise TypeError("memoryview: length is not a multiple of itemsize")
        view = memoryview(self)
        view._size, view._step, view._format, view._width = size // width, width, format, width
        return view

def memoryview(object: memoryview, /) -> memoryview:
    return memoryview(object)

def memoryview(object: bytes, /) -> memoryview:
    return memoryview(object)

def memoryview(object: bytearray, /) -> memoryview:
    return memoryview(object)

# CPython asks for a view of everything that is only read.
def memoryview(object: _HasBuffer, /) -> memoryview:
    given = object.__buffer__(284)
    made = memoryview(given)
    given._passed()
    made._is_hidden = True
    return made

# A view of bytes that has one item of this many of them for each number.
def _view_of(data: bytearray, format: str, width: int) -> memoryview:
    view = memoryview(data)
    view._size, view._step, view._format, view._width = len(data) // width, width, format, width
    return view

# `data.__buffer__(flags)`, where the last bit asks for something to write to.
def _buffer_of(data: bytes, flags: int) -> memoryview:
    if flags & 1:
        raise BufferError("Object is not writable.")
    return memoryview(data)

def _buffer_of(data: bytearray, flags: int) -> memoryview:
    return memoryview(data)

def _bytes_of_buffer(object: _HasBuffer, /) -> bytes:
    return _bytes_given(object.__buffer__(284))

def _bytearray_of_buffer(object: _HasBuffer, /) -> bytearray:
    return bytearray(_bytes_given(object.__buffer__(284)))

# The bytes of something with a `__buffer__`, for a function that wants them in one piece.
def _bytes_in_one_piece(view: memoryview) -> bytes:
    if not view.c_contiguous:
        raise BufferError("memoryview: underlying buffer is not C-contiguous")
    return _bytes_given(view)

# What is in a view that a `__buffer__` gave, which mostly nobody else has.
def _bytes_given(view: memoryview) -> bytes:
    data = view.tobytes()
    view._passed()
    return data

# `bytes(view)` and `bytearray(view)`. Whoever has a `memoryview` can need them.
def _bytes_of(view: memoryview) -> bytes:
    return view.tobytes()

def _bytearray_of(view: memoryview) -> bytearray:
    return bytearray(view.tobytes())

def MathAtanOf(y: float, x: float) -> float: ...
def MathCopySign(size: float, sign: float) -> float: ...
def MathCosWithSin(x: float) -> float: ...
def MathExp(x: float) -> float: ...
def MathMulAdd(a: float, b: float, c: float) -> float: ...
def MathHypot(x: float, y: float) -> float: ...
def MathLog(x: float) -> float: ...
def MathPower(x: float, y: float) -> float: ...
def MathSinWithCos(x: float) -> float: ...

class _HasComplex(Protocol):
    def __complex__(self) -> complex: ...

class _HasFloat(Protocol):
    def __float__(self) -> float: ...

# `3j` is `complex(0.0, 3.0)`. The steps are those of CPython, because their rounding is visible.
@final
class complex:
    def __init__(self, real: float = 0.0, imag: float = 0.0) -> None:
        self._real = real
        self._imag = imag

    @property
    def real(self) -> float:
        return self._real

    @property
    def imag(self) -> float:
        return self._imag

    @staticmethod
    def from_number(number: complex, /) -> complex:
        return number

    @staticmethod
    def from_number(number: float, /) -> complex:
        return complex(number, 0.0)

    @staticmethod
    def from_number(number: _HasComplex, /) -> complex:
        return number.__complex__()

    @staticmethod
    def from_number(number: _HasFloat, /) -> complex:
        return complex(number.__float__(), 0.0)

    def conjugate(self) -> complex:
        return complex(self._real, -self._imag)

    def __complex__(self) -> complex:
        return self

    def __bool__(self) -> bool:
        return self._real != 0.0 or self._imag != 0.0

    def __hash__(self) -> int:
        most = 0xFFFF_FFFF_FFFF_FFFF
        mixed = hash(self._real) + 1000003 * hash(self._imag)
        if not -most >> 1 <= mixed <= most >> 1:
            mixed &= most
            mixed = mixed - most - 1 if mixed > most >> 1 else mixed
        return -2 if mixed == -1 else mixed

    def __eq__(self, other: object) -> bool:
        if isinstance(other, complex):
            return self._real == other.real and self._imag == other.imag
        if isinstance(other, int):
            return self._real == other and self._imag == 0.0
        if isinstance(other, float):
            return self._real == other and self._imag == 0.0
        return False

    def __repr__(self) -> str:
        imag = _short(self._imag)
        if self._real == 0.0 and MathCopySign(1.0, self._real) == 1.0:
            return imag + "j"
        return f"({_short(self._real)}{'' if imag[0] == '-' else '+'}{imag}j)"

    def __format__(self, format: str) -> str:
        return _ComplexFormat(format).text(self) if format else repr(self)

    def __neg__(self) -> complex:
        return complex(-self._real, -self._imag)

    def __pos__(self) -> complex:
        return self

    def __abs__(self) -> float:
        size = MathHypot(self._real, self._imag)
        if size - size != 0.0 and self._real - self._real == 0.0 and self._imag - self._imag == 0.0:
            raise OverflowError("absolute value too large")
        return size

    def __add__(self, other: complex) -> complex:
        return complex(self._real + other._real, self._imag + other._imag)

    def __add__(self, other: float) -> complex:
        return complex(self._real + other, self._imag)

    def __add__(self, other: int | float | complex) -> complex:
        return self + other if isinstance(other, complex) else self + float(other)

    def __radd__(self, other: float) -> complex:
        return complex(self._real + other, self._imag)

    def __radd__(self, other: int | float | complex) -> complex:
        return other + self if isinstance(other, complex) else float(other) + self

    def __sub__(self, other: complex) -> complex:
        return complex(self._real - other._real, self._imag - other._imag)

    def __sub__(self, other: float) -> complex:
        return complex(self._real - other, self._imag)

    def __sub__(self, other: int | float | complex) -> complex:
        return self - other if isinstance(other, complex) else self - float(other)

    def __rsub__(self, other: float) -> complex:
        return complex(other - self._real, -self._imag)

    def __rsub__(self, other: int | float | complex) -> complex:
        return other - self if isinstance(other, complex) else float(other) - self

    def __mul__(self, other: complex) -> complex:
        real = self._real * other._real - self._imag * other._imag
        imag = self._real * other._imag + self._imag * other._real
        if real != real and imag != imag:
            return _times(self, other)
        return complex(real, imag)

    def __mul__(self, other: float) -> complex:
        return complex(self._real * other, self._imag * other)

    def __mul__(self, other: int | float | complex) -> complex:
        return self * other if isinstance(other, complex) else self * float(other)

    def __rmul__(self, other: float) -> complex:
        return complex(self._real * other, self._imag * other)

    def __rmul__(self, other: int | float | complex) -> complex:
        return other * self if isinstance(other, complex) else float(other) * self

    def __truediv__(self, other: complex) -> complex:
        return _over(self, other)

    def __truediv__(self, other: float) -> complex:
        RefuseZero(other != 0.0, "division by zero")
        return complex(self._real / other, self._imag / other)

    def __truediv__(self, other: int | float | complex) -> complex:
        return self / other if isinstance(other, complex) else self / float(other)

    def __rtruediv__(self, other: float) -> complex:
        return _part_of(other, self)

    def __rtruediv__(self, other: int | float | complex) -> complex:
        return other / self if isinstance(other, complex) else float(other) / self

    def __pow__(self, other: complex) -> complex:
        return _power(self, other)

    def __pow__(self, other: float) -> complex:
        return _power(self, complex(other, 0.0))

    def __pow__(self, other: int | float | complex) -> complex:
        return self ** other if isinstance(other, complex) else self ** float(other)

    def __rpow__(self, other: float) -> complex:
        return _power(complex(other, 0.0), self)

    def __rpow__(self, other: int | float | complex) -> complex:
        return other ** self if isinstance(other, complex) else float(other) ** self

def complex(number: complex, /) -> complex:
    return number

def complex(text: str, /) -> complex:
    return _read_complex(text)

def complex(number: _HasComplex, /) -> complex:
    return number.__complex__()

def complex(number: _HasFloat, /) -> complex:
    return complex(number.__float__(), 0.0)

# A part of a complex number has no `.0` at its end.
def _short(part: float) -> str:
    return repr(part).removesuffix(".0")

# 1 for an infinity and 0 for everything else, with the same sign.
def _boxed(part: float) -> float:
    return MathCopySign(1.0 if abs(part) == float("inf") else 0.0, part)

def _without_nan(part: float) -> float:
    return MathCopySign(0.0, part) if part != part else part

# The product of two numbers if both of its parts came out as `nan`.
def _times(a: complex, b: complex) -> complex:
    inf = float("inf")
    a_real, a_imag, b_real, b_imag = a._real, a._imag, b._real, b._imag
    is_large = abs(a_real * b_real) == inf or abs(a_imag * b_imag) == inf
    is_large = is_large or abs(a_real * b_imag) == inf or abs(a_imag * b_real) == inf
    is_found = False
    if abs(a_real) == inf or abs(a_imag) == inf:
        a_real, a_imag = _boxed(a_real), _boxed(a_imag)
        b_real, b_imag = _without_nan(b_real), _without_nan(b_imag)
        is_found = True
    if abs(b_real) == inf or abs(b_imag) == inf:
        b_real, b_imag = _boxed(b_real), _boxed(b_imag)
        a_real, a_imag = _without_nan(a_real), _without_nan(a_imag)
        is_found = True
    if not is_found and is_large:
        a_real, a_imag = _without_nan(a_real), _without_nan(a_imag)
        b_real, b_imag = _without_nan(b_real), _without_nan(b_imag)
        is_found = True
    if not is_found:
        return complex(float("nan"), float("nan"))
    real = MathMulAdd(a_real, b_real, -(a_imag * b_imag))
    return complex(inf * real, inf * MathMulAdd(a_real, b_imag, a_imag * b_real))

def _over(a: complex, b: complex) -> complex:
    inf, nan = float("inf"), float("nan")
    if abs(b._real) >= abs(b._imag):
        RefuseZero(b._real != 0.0, "division by zero")
        ratio = b._imag / b._real
        below = MathMulAdd(b._imag, ratio, b._real)
        real = MathMulAdd(a._imag, ratio, a._real) / below
        imag = MathMulAdd(-a._real, ratio, a._imag) / below
    elif abs(b._imag) >= abs(b._real):
        ratio = b._real / b._imag
        below = MathMulAdd(b._real, ratio, b._imag)
        real = MathMulAdd(a._real, ratio, a._imag) / below
        imag = MathMulAdd(a._imag, ratio, -a._real) / below
    else:
        real = imag = nan
    if real != real and imag != imag:
        if (abs(a._real) == inf or abs(a._imag) == inf) and abs(b._real) < inf and abs(b._imag) < inf:
            x, y = _boxed(a._real), _boxed(a._imag)
            real = inf * MathMulAdd(x, b._real, y * b._imag)
            imag = inf * MathMulAdd(y, b._real, -(x * b._imag))
        elif (abs(b._real) == inf or abs(b._imag) == inf) and abs(a._real) < inf and abs(a._imag) < inf:
            x, y = _boxed(b._real), _boxed(b._imag)
            real = 0.0 * MathMulAdd(a._real, x, a._imag * y)
            imag = 0.0 * MathMulAdd(a._imag, x, -(a._real * y))
    return complex(real, imag)

def _part_of(a: float, b: complex) -> complex:
    inf, nan = float("inf"), float("nan")
    if abs(b._real) >= abs(b._imag):
        RefuseZero(b._real != 0.0, "division by zero")
        ratio = b._imag / b._real
        below = MathMulAdd(b._imag, ratio, b._real)
        real = a / below
        imag = -a * ratio / below
    elif abs(b._imag) >= abs(b._real):
        ratio = b._real / b._imag
        below = MathMulAdd(b._real, ratio, b._imag)
        real = a * ratio / below
        imag = -a / below
    else:
        real = imag = nan
    if real != real and imag != imag and abs(a) < inf and (abs(b._real) == inf or abs(b._imag) == inf):
        real = 0.0 * (a * _boxed(b._real))
        imag = 0.0 * (-a * _boxed(b._imag))
    return complex(real, imag)

def _power(base: complex, by: complex) -> complex:
    if by._imag == 0.0 and abs(by._real) <= 100.0 and by._real.is_integer():
        times = int(by._real)
        if times == 0:
            return complex(1.0, 0.0)
        result = _power_of(base, abs(times))
        if times < 0:
            zero = result._real == 0.0 and result._imag == 0.0
            RefuseZero(not zero, "zero to a negative or complex power")
            result = _over(complex(1.0, 0.0), result)
    elif base._real == 0.0 and base._imag == 0.0:
        RefuseZero(by._imag == 0.0 and not by._real < 0.0, "zero to a negative or complex power")
        return complex(0.0, 0.0)
    else:
        size = MathHypot(base._real, base._imag)
        length = MathPower(size, by._real)
        angle = MathAtanOf(base._imag, base._real)
        phase = angle * by._real
        if by._imag != 0.0:
            length *= MathExp(-angle * by._imag)
            phase = MathMulAdd(by._imag, MathLog(size), phase)
        result = complex(length * MathCosWithSin(phase), length * MathSinWithCos(phase))
    if abs(result._real) == float("inf") or abs(result._imag) == float("inf"):
        raise OverflowError("complex exponentiation")
    return result

def _power_of(base: complex, times: int) -> complex:
    result = complex(1.0, 0.0)
    while times > 0:
        if times % 2 == 1:
            result = result * base
        times //= 2
        base = base * base
    return result

# Where the float ends that starts here, or here if there is none.
def _end_of_float(text: str, at: int) -> int:
    start = at
    if text[at:at + 1] in ("+", "-"):
        at += 1
    word = text[at:at + 8].lower()
    if word == "infinity":
        return at + 8
    if word[:3] in ("inf", "nan"):
        return at + 3
    first = at
    while text[at:at + 1].isdigit():
        at += 1
    count = at - first
    if text[at:at + 1] == ".":
        at += 1
        first = at
        while text[at:at + 1].isdigit():
            at += 1
        count += at - first
    if count == 0:
        return start
    if text[at:at + 1] in ("e", "E"):
        end = at + 2 if text[at + 1:at + 2] in ("+", "-") else at + 1
        if text[end:end + 1].isdigit():
            at = end
            while text[at:at + 1].isdigit():
                at += 1
    return at

def _read_complex(text: str) -> complex:
    whole = text
    if not text.isascii():
        whole = "".join([str(int(c)) if c.isdecimal() else " " if c.isspace() else c if c < "\x80" else "?" for c in text])
    if "_" in whole:
        for at, c in enumerate(whole):
            if c == "_" and not (whole[at - 1:at].isdigit() and whole[at + 1:at + 2].isdigit()):
                raise ValueError(f"could not convert string to complex: {text!r}")
        whole = whole.replace("_", "")
    space = " \t\n\r\f\v"
    whole = whole.strip(space)
    if whole[:1] == "(":
        RefuseValue(whole[-1] == ")", "complex() arg is a malformed string")
        whole = whole[1:-1].strip(space)
    real = imag = 0.0
    end = _end_of_float(whole, 0)
    if end == len(whole) and end > 0:
        return complex(float(whole), 0.0)
    RefuseValue(whole[-1:] in ("j", "J"), "complex() arg is a malformed string")
    if end > 0 and whole[end] in ("+", "-"):
        real = float(whole[:end])
        whole = whole[end:]
        end = _end_of_float(whole, 0)
    if end > 0:
        imag = float(whole[:end])
    elif whole[0] in ("+", "-"):
        imag = 1.0 if whole[0] == "+" else -1.0
        end = 1
    else:
        imag = 1.0
    RefuseValue(end == len(whole) - 1, "complex() arg is a malformed string")
    return complex(real, imag)

# The text between `real` and `imag` and around them, for `format(number, how)`.
class _ComplexFormat:
    def __init__(self, how: str) -> None:
        self.how = how
        self.fill, self.align, at = " ", ">", 0
        if how[1:2] in ("<", ">", "=", "^"):
            self.fill, self.align, at = how[0], how[1], 2
        elif how[0] in ("<", ">", "=", "^"):
            self.align, at = how[0], 1
        has_fill = at > 1
        self.sign = ""
        if how[at:at + 1] in ("+", "-", " "):
            self.sign = how[at]
            at += 1
        self.no_minus = how[at:at + 1] == "z"
        at += int(self.no_minus)
        self.is_open = how[at:at + 1] == "#"
        at += int(self.is_open)
        if how[at:at + 1] == "0" and not has_fill:
            self.fill = "0"
        self.width, at = self._number(at)
        self.group, at = self._separator(at)
        self.precision, self.group_after = -1, ""
        if how[at:at + 1] == ".":
            end = at + 1
            self.precision, at = self._number(end)
            self.group_after, at = self._separator(at)
            RefuseValue(at > end, "Format specifier missing precision")
        self.kind = how[at:]
        if len(self.kind) > 1:
            raise ValueError(f"Invalid format specifier '{how}' for object of type 'complex'")
        if self.group != "" and self.kind not in ("", *"defgEG%F") and (self.group == "," or self.kind not in "boxX"):
            raise ValueError(f"Cannot specify '{self.group}' with '{self.kind}'.")
        if self.group_after != "" and self.kind == "n":
            raise ValueError(f"Cannot specify '{self.group_after}' with 'n'.")
        if self.kind != "" and self.kind not in "eEfFgGn":
            raise ValueError(f"Unknown format code '{self.kind}' for object of type 'complex'")
        RefuseValue(self.fill != "0", "Zero padding is not allowed in complex format specifier")
        RefuseValue(self.align != "=", "'=' alignment flag is not allowed in complex format specifier")

    def _number(self, at: int) -> tuple[int, int]:
        start = at
        while self.how[at:at + 1].isdecimal():
            at += 1
        if at == start:
            return -1, at
        number = int(self.how[start:at])
        RefuseValue(number <= 9223372036854775807, "Too many decimal digits in format string")
        return number, at

    def _separator(self, at: int) -> tuple[str, int]:
        group = self.how[at:at + 1]
        if group not in (",", "_"):
            return "", at
        other = "_" if group == "," else ","
        RefuseValue(self.how[at + 1:at + 2] != other, "Cannot specify both ',' and '_'.")
        return group, at + 1

    def _part(self, x: float, sign: str) -> str:
        size, digits = abs(x), 6 if self.precision < 0 else self.precision
        if self.kind in ("f", "F"):
            text = f"{size:#.{digits}f}" if self.is_open else f"{size:.{digits}f}"
        elif self.kind in ("e", "E"):
            text = f"{size:#.{digits}e}" if self.is_open else f"{size:.{digits}e}"
        elif self.kind != "" or self.precision >= 0:
            text = f"{size:#.{digits}g}" if self.is_open else f"{size:.{digits}g}"
        elif self.is_open:
            text = f"{size:#}"
            text = text[:-1] if text.endswith(".0") else text
        else:
            text = _short(size)
        if self.kind in ("E", "F", "G"):
            text = text.upper()
        is_negative = MathCopySign(1.0, x) < 0.0 and x == x
        if self.no_minus and text.lower().split("e")[0].strip("0.") == "":
            is_negative = False
        end = 0
        while text[end:end + 1].isdecimal():
            end += 1
        whole, rest = text[:end], text[end:]
        if self.group != "":
            first = len(whole) % 3
            parts = [whole[at:at + 3] for at in range(first, len(whole), 3)]
            whole = self.group.join([whole[:first]] + parts if first > 0 else parts)
        if self.group_after != "" and rest[:1] == ".":
            end = 1
            while rest[end:end + 1].isdecimal():
                end += 1
            parts = [rest[at:min(at + 3, end)] for at in range(1, end, 3)]
            rest = "." + self.group_after.join(parts) + rest[end:]
        return ("-" if is_negative else "" if sign == "-" else sign) + whole + rest

    def text(self, number: complex) -> str:
        is_plain = self.kind == ""
        if is_plain and number._real == 0.0 and MathCopySign(1.0, number._real) == 1.0:
            text = self._part(number._imag, self.sign) + "j"
        else:
            text = f"{self._part(number._real, self.sign)}{self._part(number._imag, '+')}j"
            text = f"({text})" if is_plain else text
        missing = max(self.width - len(text), 0)
        before = 0 if self.align == "<" else missing if self.align == ">" else missing // 2
        return self.fill * before + text + self.fill * (missing - before)

# `sum(numbers)`, with what rounding loses on the way. Python only begins to look at that when it
# has a complex number.
def _sum_complex(items: Iterable[complex], start: complex) -> complex:
    real, imag = start._real, start._imag
    lost_real = lost_imag = 0.0
    for item in items:
        x, y = item._real, item._imag
        total = real + x
        lost_real += real - total + x if abs(real) >= abs(x) else x - total + real
        real = total
        total = imag + y
        lost_imag += imag - total + y if abs(imag) >= abs(y) else y - total + imag
        imag = total
    if lost_real != 0.0 and lost_real - lost_real == 0.0:
        real += lost_real
    if lost_imag != 0.0 and lost_imag - lost_imag == 0.0:
        imag += lost_imag
    return complex(real, imag)

# After a start that isn't a number of C, CPython never looks at what rounding loses.
def _sum_complex(items: Iterable[complex], start: bool) -> complex:
    total = complex(start)
    for item in items:
        total += item
    return total

# On Windows such a number has only 32 bits.
def _sum_complex(items: Iterable[complex], start: int) -> complex:
    if SysPlatform() != "win32" or -(2 ** 31) <= start < 2 ** 31:
        return _sum_complex(items, float(start))
    total = complex(start)
    for item in items:
        total += item
    return total

def _sum_complex(items: Iterable[complex], start: float = 0.0) -> complex:
    all = list(items)
    if not all:
        RefuseLater(False, "`sum` of no complex numbers is not supported yet")
        raise TypeError
    return _sum_complex(all[1:], start + all[0])
