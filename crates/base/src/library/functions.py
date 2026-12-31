# Functions that Python has built in, and that need nothing from the compiler.

from typing import Any, Callable, Iterable, Iterator, Literal, Never, Protocol, Sequence, final

# As a type, `object` is whatever there is. This is what `object()` makes.
class object:
    pass

def _assert_never[T](arg: T, /) -> Never:
    value = repr(arg)
    if len(value) > 100:
        value = value[:100] + "..."
    raise AssertionError("Expected code to be unreachable, but got: " + value)

# `print` as a value, for something that calls it later.
def _print(*values: object, sep: str = " ", end: str = "\n", flush: bool = False) -> None:
    print(*values, sep=sep, end=end, flush=flush)

# The pairs of `dict.fromkeys` with a value that isn't a constant.
def _dict_fromkeys[K, V](keys: Iterator[K], value: V, /) -> Iterator[tuple[K, V]]:
    for key in keys:
        yield key, value

def divmod(x: int, y: int, /) -> tuple[int, int]:
    return x // y, x % y

def divmod(x: float, y: float, /) -> tuple[float, float]:
    return x // y, x % y

# `operator.index`, and `operator.length_hint` for what has neither a length nor a method for it.
def _index(a: int, /) -> int:
    return a

def _length_hint(obj: object, default: int, /) -> int:
    return default

def _count_of[T, V](a: Iterable[T], b: V, /) -> int:
    count = 0
    for item in a:
        if item == b:
            count += 1
    return count

def _index_of[T, V](a: Iterable[T], b: V, /) -> int:
    for at, item in enumerate(a):
        if item == b:
            return at
    raise ValueError("sequence.index(x): x not in sequence")
# Special methods of built-in types that a program calls by their names.
def _trunc(x: float, /) -> int:
    return int(x)

def _floor(x: int, /) -> int:
    return x

def _floor(x: float, /) -> int:
    whole = int(x)
    return whole - 1 if whole > x else whole

def _ceil(x: int, /) -> int:
    return x

def _ceil(x: float, /) -> int:
    whole = int(x)
    return whole + 1 if whole < x else whole

def _complex(x: complex, /) -> complex:
    return x

def _contains(items: str, item: str, /) -> bool:
    return item in items

def _contains(items: bytes, item: int, /) -> bool:
    return item in items

def _contains(items: bytes, item: bytes, /) -> bool:
    return item in items

def _contains[K, V](items: dict[K, V], item: K, /) -> bool:
    return item in items

def _contains[T](items: Iterable[T], item: T, /) -> bool:
    return item in items

def _set_item[K, V](items: dict[K, V], key: K, value: V, /) -> None:
    items[key] = value

def _set_item[T](items: list[T], key: int, value: T, /) -> None:
    items[key] = value

def _delete_item[K, V](items: dict[K, V], key: K, /) -> None:
    del items[key]

def _delete_item[T](items: list[T], key: int, /) -> None:
    del items[key]

def _add_to(right: int, left: int, /) -> int:
    return left + right

def _add_to(right: float, left: float, /) -> float:
    return left + right

def _multiply(right: int, left: int, /) -> int:
    return left * right

def _multiply(right: float, left: float, /) -> float:
    return left * right

def _multiply(right: str, left: int, /) -> str:
    return left * right

def _multiply[T](right: list[T], left: int, /) -> list[T]:
    return left * right

def _right_sub[T: (int, float)](right: T, left: T, /) -> T:
    return left - right

def _right_truediv[T: (int, float)](right: T, left: T, /) -> float:
    return left / right

def _right_floordiv[T: (int, float)](right: T, left: T, /) -> T:
    return left // right

def _right_mod[T: (int, float)](right: T, left: T, /) -> T:
    return left % right

def _right_pow[T: (int, float)](right: T, left: T, /) -> T:
    return left ** right

def _right_and(right: int, left: int, /) -> int:
    return left & right

def _right_or(right: int, left: int, /) -> int:
    return left | right

def _right_xor(right: int, left: int, /) -> int:
    return left ^ right

def _right_lshift(right: int, left: int, /) -> int:
    return left << right

def _right_rshift(right: int, left: int, /) -> int:
    return left >> right

def _right_divmod[T: (int, float)](right: T, left: T, /) -> tuple[T, T]:
    return divmod(left, right)

def _add_in_place[T](items: list[T], other: Iterable[T], /) -> list[T]:
    items += other
    return items

def _multiply_in_place[T](items: list[T], count: int, /) -> list[T]:
    items *= count
    return items

def _or_in_place[K, V](items: dict[K, V], other: dict[K, V], /) -> dict[K, V]:
    items |= other
    return items

def _or_in_place[T](items: set[T], other: set[T], /) -> set[T]:
    items |= other
    return items

def _and_in_place[T](items: set[T], other: set[T], /) -> set[T]:
    items &= other
    return items

def _subtract_in_place[T](items: set[T], other: set[T], /) -> set[T]:
    items -= other
    return items

def _xor_in_place[T](items: set[T], other: set[T], /) -> set[T]:
    items ^= other
    return items

# `object.__init_subclass__`, for the class with this name.
def _init_subclass(name: str, /, **options: object) -> None:
    if options:
        raise TypeError(f"{name}.__init_subclass__() takes no keyword arguments")

# For an enum whose values have to be computed: whether two of them turned out to be the same.
def _told_apart(is_same: bool, /) -> bool:
    RefuseLater(not is_same, "an enum with values that are only the same once they are computed is not supported yet")
    return True

# For what `_missing_` of an enum found.
def _no_member(name: str, found: object, /) -> None:
    if found is not None:
        raise TypeError(f"error in {name}._missing_: returned {found!r} instead of None or a valid member")

# What a `Flag` does with its value. `all` has every bit that a member has, and `single` those
# that are members on their own.
def _flag_start(value: int, /) -> int:
    RefuseLater(value >= 0, "a negative value of a flag that has to be computed is not supported yet")
    return value

def _flag_all(values: list[int], /) -> int:
    result = 0
    for value in values:
        result |= value
    return result

def _flag_singles(values: list[int], /) -> list[int]:
    found: list[int] = []
    for value in values:
        if value != 0 and value & (value - 1) == 0 and value not in found:
            found.append(value)
    return found

# The members that are in a value, one bit each.
def _flag_parts(value: int, singles: list[int], all: int, /) -> list[int]:
    found: list[int] = []
    for bit in singles:
        if value & bit != 0:
            found.append(bit)
        all &= ~bit
    RefuseLater(value & all == 0, "going over a flag with a bit that is no member on its own is not supported yet")
    return found

def _flag_name(value: int, names: list[str], values: list[int], /) -> str | None:
    found: list[str] = []
    rest = value
    for name, one in zip(names, values):
        if one == value:
            return name
        if one & (one - 1) == 0 and one & rest != 0:
            found.append(name)
            rest ^= one
    if rest != 0:
        # Members with several bits only count if one of these isn't a member on its own.
        before: list[int] = []
        for name, one in zip(names, values):
            if one & (one - 1) != 0 and one & value == one and one not in before:
                before.append(one)
                found.append(name)
                rest &= ~one
    if not found:
        return None
    if rest != 0:
        found.append(str(rest))
    return "|".join(found)

def _flag_repr(kind: str, name: str | None, value: int, /) -> str:
    return f"<{kind}: {value}>" if name is None else f"<{kind}.{name}: {value}>"

def _flag_str(kind: str, name: str | None, value: int, /) -> str:
    return f"{kind}({value})" if name is None else f"{kind}.{name}"

def _flag_len(value: int, /) -> int:
    return value.bit_count()

# The first power of two above a number.
def _flag_above(value: int, /) -> int:
    result = 1
    while result <= value:
        result *= 2
    return result

# The bits of a number in the text of an error, after the one that says whether it is negative.
def _flag_bits(value: int, size: int, /) -> str:
    if value >= 0:
        return f"0b0 {value:0{size}b}"
    return "0b1 " + f"{~value:0{size}b}".replace("0", "-").replace("1", "0").replace("-", "1")

def _flag_strict(value: int, all: int, single: int, name: str, /) -> int:
    if value & ~all == 0:
        return value
    every = _flag_above(all) - 1
    if not ~every <= value <= every or value & (every ^ all) != 0:
        size = max(value.bit_length(), all.bit_length())
        raise ValueError(
            f"<flag '{name}'> invalid value {value}\n"
            f"    given {_flag_bits(value, size)}\n  allowed {_flag_bits(all, size)}"
        )
    return value & single

# The same where some bits are only members together with others.
def _flag_whole(value: int, values: list[int], name: str, /) -> int:
    known = 0
    for one in values:
        if one == value:
            return value
        if one & value == one:
            known |= one
    if known != 0 and known != value:
        raise ValueError(f"<flag '{name}'>: no members with value {value ^ known}")
    return value

# For a flag with its own `_missing_`: the values that Python knows, and what they become.
def _flag_table(values: list[int], /) -> dict[int, int]:
    return {value: value for value in values}

def _flag_known(table: dict[int, int], value: object, /) -> int:
    if isinstance(value, int):
        return table.get(int(value), -1)
    if isinstance(value, float) and value.is_integer():
        return table.get(int(value), -1)
    return -1

def _flag_noted(table: dict[int, int], value: int, found: int, /) -> int:
    table[value] = found
    return found

def _flag_number(value: object, name: str, /) -> int:
    if isinstance(value, int):
        return int(value)
    raise ValueError(f"{value!r} is not a valid {name}")

def _flag_found(table: dict[int, int], value: int, found: int, all: int, /) -> int:
    table[found] = found
    every = _flag_above(all) - 1
    if ~every <= value < 0 and value & (every ^ all) == 0:
        table[value] = found
    return found

def _flag_conform(value: int, all: int, single: int, /) -> int:
    if value >= 0:
        return value & all
    every = _flag_above(all) - 1
    if value < ~every or value & (every ^ all) != 0:
        return value & all
    return value & single

def _flag_kept(value: int, all: int, /) -> int:
    if value >= 0:
        return value
    every = _flag_above(all)
    return every + value if value >= -every else _flag_above(-value) + value

def pow(base: int, exp: int) -> int:
    return base**exp

def pow(base: float, exp: float) -> float:
    return base**exp

def pow(base: int, exp: int, mod: int) -> int:
    RefuseValue(mod != 0, "pow() 3rd argument cannot be 0")
    size = abs(mod)
    base %= size
    if exp < 0:
        exp = -exp
        base = _inverse(base, size)
    result = 1 % size
    while exp > 0:
        if exp % 2 == 1:
            result = result * base % size
        exp //= 2
        base = base * base % size
    return result + mod if result != 0 and mod < 0 else result

# The number that gives 1 with this one, if only the remainder of `size` counts.
# The variables that `locals` shows, which can have any type.
def _locals(items: dict[str, Any], /) -> dict[str, Any]:
    return items

def _inverse(number: int, size: int) -> int:
    before, rest = size, number
    old, new = 0, 1 % size
    while rest != 0:
        times = before // rest
        before, rest = rest, before - times * rest
        old, new = new, old - times * new
    RefuseValue(before == 1, "base is not invertible for the given modulus")
    return old % size

# `sum(spans, timedelta())`
def _sum_of[T, S](items: Iterable[T], start: S) -> S:
    total = start
    for item in items:
        total = total + item
    return total

# `sum(fractions)`. Python begins with 0, which `__radd__` gets.
def _sum_own[T](items: Iterable[T]) -> T:
    total: T | None = None
    for item in items:
        total = 0 + item if total is None else total + item
    if total is None:
        RefuseLater(False, "`sum` of no objects is not supported yet")
        raise TypeError
    return total

# What `**rest` in a pattern gets.
def _without[K, V](items: dict[K, V], keys: list[K]) -> dict[K, V]:
    rest = items.copy()
    for key in keys:
        del rest[key]
    return rest

# `zip(*rows)` in a loop, which stops at the end of the shortest row. The items of a list are only
# read when their turn comes. Nobody can change a tuple or a text, so those have no such order.

def _zip_rows[T](rows: Iterable[list[T]]) -> Iterator[tuple[T, ...]]:
    all = list(rows)
    place = 0
    while all:
        for row in all:
            if place >= len(row):
                return
        yield tuple([row[place] for row in all])
        place += 1

def _zip_rows[T](rows: Iterable[tuple[T, ...]]) -> Iterator[tuple[T, ...]]:
    all = list(rows)
    size = min([len(row) for row in all], default=0)
    for place in range(size):
        yield tuple([row[place] for row in all])

def _zip_rows(rows: Iterable[str]) -> Iterator[tuple[str, ...]]:
    all = list(rows)
    size = min([len(row) for row in all], default=0)
    for place in range(size):
        yield tuple([row[place] for row in all])

def _zip_rows[T](rows: Iterable[tuple[T, T]]) -> Iterator[tuple[T, ...]]:
    all = list(rows)
    if all:
        yield tuple([row[0] for row in all])
        yield tuple([row[1] for row in all])

def _zip_rows[T](rows: Iterable[tuple[T, T, T]]) -> Iterator[tuple[T, ...]]:
    all = list(rows)
    if all:
        yield tuple([row[0] for row in all])
        yield tuple([row[1] for row in all])
        yield tuple([row[2] for row in all])

def _zip_rows[T](rows: Iterable[tuple[T, T, T, T]]) -> Iterator[tuple[T, ...]]:
    all = list(rows)
    if all:
        yield tuple([row[0] for row in all])
        yield tuple([row[1] for row in all])
        yield tuple([row[2] for row in all])
        yield tuple([row[3] for row in all])

# The same for rows that aren't lists, tuples or texts.
def _zip_of[X, T](rows: Iterable[X]) -> Iterator[tuple[T, ...]]:
    all = [iter(row) for row in rows]
    while all:
        found: list[T] = []
        for row in all:
            for item in row:
                found.append(item)
                break
            else:
                return
        yield tuple(found)

# `zip(..., strict=True)`, which only finds out at the end that something is missing.

def _zip_strict[A, B](a: Iterable[A], b: Sequence[B], /) -> Iterator[tuple[A, B]]:
    place = 0
    for x in a:
        RefuseValue(place < len(b), "zip() argument 2 is shorter than argument 1")
        yield x, b[place]
        place += 1
    RefuseValue(place >= len(b), "zip() argument 2 is longer than argument 1")

def _zip_strict[A, B, C](a: Iterable[A], b: Sequence[B], c: Sequence[C], /) -> Iterator[tuple[A, B, C]]:
    place = 0
    for x in a:
        RefuseValue(place < len(b), "zip() argument 2 is shorter than argument 1")
        RefuseValue(place < len(c), "zip() argument 3 is shorter than arguments 1-2")
        yield x, b[place], c[place]
        place += 1
    RefuseValue(place >= len(b), "zip() argument 2 is longer than argument 1")
    RefuseValue(place >= len(c), "zip() argument 3 is longer than arguments 1-2")

def _zip_strict[A, B, C, D](
    a: Iterable[A], b: Sequence[B], c: Sequence[C], d: Sequence[D], /
) -> Iterator[tuple[A, B, C, D]]:
    place = 0
    for x in a:
        RefuseValue(place < len(b), "zip() argument 2 is shorter than argument 1")
        RefuseValue(place < len(c), "zip() argument 3 is shorter than arguments 1-2")
        RefuseValue(place < len(d), "zip() argument 4 is shorter than arguments 1-3")
        yield x, b[place], c[place], d[place]
        place += 1
    RefuseValue(place >= len(b), "zip() argument 2 is longer than argument 1")
    RefuseValue(place >= len(c), "zip() argument 3 is longer than arguments 1-2")
    RefuseValue(place >= len(d), "zip() argument 4 is longer than arguments 1-3")

# `a, b = zip(*pairs)`, where each part has a type of its own. The columns of anything else can
# be any number of them.

def _unzip[T](rows: Iterable[list[T]]) -> tuple[tuple[T, ...], ...]:
    return tuple([column for column in _zip_rows(rows)])

def _unzip[T](rows: Iterable[tuple[T, ...]]) -> tuple[tuple[T, ...], ...]:
    return tuple([column for column in _zip_rows(rows)])

def _unzip(rows: Iterable[str]) -> tuple[tuple[str, ...], ...]:
    return tuple([column for column in _zip_rows(rows)])

def _unzip[A, B](rows: Iterable[tuple[A, B]]) -> tuple[tuple[A, ...], tuple[B, ...]]:
    all = list(rows)
    RefuseValue(len(all) > 0, "not enough values to unpack (expected 2, got 0)")
    return tuple([row[0] for row in all]), tuple([row[1] for row in all])

def _unzip[A, B, C](rows: Iterable[tuple[A, B, C]]) -> tuple[tuple[A, ...], tuple[B, ...], tuple[C, ...]]:
    all = list(rows)
    RefuseValue(len(all) > 0, "not enough values to unpack (expected 3, got 0)")
    return tuple([row[0] for row in all]), tuple([row[1] for row in all]), tuple([row[2] for row in all])

def _unzip[A, B, C, D](
    rows: Iterable[tuple[A, B, C, D]]
) -> tuple[tuple[A, ...], tuple[B, ...], tuple[C, ...], tuple[D, ...]]:
    all = list(rows)
    RefuseValue(len(all) > 0, "not enough values to unpack (expected 4, got 0)")
    return (
        tuple([row[0] for row in all]),
        tuple([row[1] for row in all]),
        tuple([row[2] for row in all]),
        tuple([row[3] for row in all]),
    )

# `a, b = map(list, zip(*pairs))`

def _unzip_lists[T](rows: Iterable[list[T]]) -> tuple[list[T], ...]:
    return tuple([list(column) for column in _zip_rows(rows)])

def _unzip_lists[T](rows: Iterable[tuple[T, ...]]) -> tuple[list[T], ...]:
    return tuple([list(column) for column in _zip_rows(rows)])

def _unzip_lists(rows: Iterable[str]) -> tuple[list[str], ...]:
    return tuple([list(column) for column in _zip_rows(rows)])

def _unzip_lists[A, B](rows: Iterable[tuple[A, B]]) -> tuple[list[A], list[B]]:
    all = list(rows)
    RefuseValue(len(all) > 0, "not enough values to unpack (expected 2, got 0)")
    return [row[0] for row in all], [row[1] for row in all]

def _unzip_lists[A, B, C](rows: Iterable[tuple[A, B, C]]) -> tuple[list[A], list[B], list[C]]:
    all = list(rows)
    RefuseValue(len(all) > 0, "not enough values to unpack (expected 3, got 0)")
    return [row[0] for row in all], [row[1] for row in all], [row[2] for row in all]

def RefuseLater(allowed: bool, text: str) -> None: ...
def RefuseValue(allowed: bool, text: str) -> None: ...
def RefuseZero(allowed: bool, text: str) -> None: ...

# What a generator is that somebody keeps. The compiler adds places for all that its code needs to
# go on where it was.
class _Iterator[T]:
    def __init__(self) -> None:
        self._state = 0
        self._which = 0
        self._thrown: BaseException | None = None
        # Whether it stopped inside of something that wants to know how that ends.
        self._holds = False

    def __iter__(self) -> "_Iterator[T]":
        return self

    def __next__(self) -> T:
        return IteratorNext(self)

    def _go_on(self) -> bool:
        return IteratorStops(self)

    # Whether the object that waits for this one has to raise the exception itself.
    def _hand_on(self, error: BaseException) -> bool:
        if isinstance(error, GeneratorExit):
            self._end()
            return True
        self._thrown = error
        return False

    # Whether it returned something because of that.
    def _end(self) -> bool:
        if self._state == 0:
            self._state = -1
        if self._state == -1:
            return False
        self._thrown = GeneratorExit()
        try:
            if IteratorStops(self):
                return True
        except GeneratorExit:
            return False
        raise RuntimeError("generator ignored GeneratorExit")

    # The loop that had it for itself ended early.
    def _let_go(self) -> None:
        if self._holds:
            try:
                self._end()
            except BaseException as error:
                Complain("Exception ignored while closing generator:\n" + ErrorTrace(error).removesuffix("\n"))

    # Nobody needs it any more.
    def _give_up(self) -> None:
        RefuseLater(not self._holds,
            "giving up a generator that is still in a `with` or `try` is not supported yet; call its `close()` before")

def Complain(text: str) -> None: ...
def ErrorTrace(error: BaseException) -> str: ...
def IteratorNext[T](it: _Iterator[T], /) -> T: ...
def GeneratorNext[Y, S, R](it: _Generator[Y, S, R], /) -> Y: ...
def IteratorStops[T](it: _Iterator[T], /) -> bool: ...

class _Generator[Y, S, R](_Iterator[Y]):
    def __init__(self, sent: S, result: R) -> None:
        super().__init__()
        self._result: R = result
        self._sent: S | None = sent

    def __next__(self) -> Y:
        return GeneratorNext(self)

    def send(self, value: S, /) -> Y:
        if self._state == 0 and value is not None:
            raise TypeError("can't send non-None value to a just-started generator")
        self._sent = value
        return GeneratorNext(self)

    def throw(self, error: BaseException, /) -> Y:
        if self._state == 0:
            self._state = -1
        if self._state == -1:
            raise error
        self._thrown = error
        return GeneratorNext(self)

    def close(self) -> R | None:
        return self._result if self._end() else None

# What an event loop knows about something that a coroutine can wait for.
class _Wait:
    # The loop comes to it.
    def _run(self) -> None: pass

    # Whether somebody has to wait at all.
    def _must_wait(self) -> bool:
        return False

    # Has this one run once there is something to go on with.
    def _add_waiter(self, waiter: "_Wait") -> None: pass

    def _drop_waiter(self, waiter: "_Wait") -> None: pass

    # What whoever waited has to raise.
    def _problem(self) -> BaseException | None:
        return None

    def _was_cancelled(self) -> bool:
        return False

    def _cancel(self, message: str | None) -> bool:
        return False

    def _is_future(self) -> bool:
        return False

    def _is_coroutine(self) -> bool:
        return False

class _Awaitable[T](_Wait):
    # What `await` gives in the end.
    def _value(self) -> T:
        raise NotImplementedError

    def __await__(self) -> "_Awaitable[T]":
        return self

# What a call of an `async def` gives.
class _Coroutine[T](_Awaitable[T]):
    def __init__(self, result: T) -> None:
        self._state = 0
        self._which = 0
        self._thrown: BaseException | None = None
        self._holds = False
        self._result: T = result

    def _value(self) -> T:
        return self._result

    def _go_on(self) -> bool:
        return CoroutineStops(self)

    def _begin(self) -> None:
        if self._state != 0:
            is_over = self._state == -1
            raise RuntimeError("cannot reuse already awaited coroutine" if is_over else
                "coroutine is being awaited already")

    def _hand_on(self, error: BaseException) -> bool:
        if isinstance(error, GeneratorExit):
            self.close()
            return True
        self._thrown = error
        return False

    # Goes on up to what it waits for next.
    def _send(self, error: BaseException | None) -> _Wait | None:
        if error is not None:
            if self._state == 0 and not CoroutineLooks(self):
                self._state = -1
                raise error
            self._thrown = error
        if self._state < 0:
            is_over = self._state == -1
            raise RuntimeError("cannot reuse already awaited coroutine") if is_over else (
                ValueError("coroutine already executing"))
        return CoroutineNext(self)

    def _is_over(self) -> bool:
        return self._state < 0

    def _is_coroutine(self) -> bool:
        return True

    def close(self) -> None:
        if self._state == 0:
            self._state = -1
        if self._state != -1:
            self._thrown = GeneratorExit()
            try:
                if not CoroutineStops(self):
                    raise RuntimeError("coroutine ignored GeneratorExit")
            except GeneratorExit:
                pass

    def _give_up(self) -> None:
        if self._state == 0:
            CoroutineUnused(self)
        RefuseLater(not self._holds,
            "giving up a coroutine that is still in a `with` or `try` is not supported yet; call its `close()` before")

# What an `async for` can go over.
class _AsyncIterable[Y]:
    def __aiter__(self) -> "_AsyncIterator[Y]":
        raise NotImplementedError

class _AsyncIterator[Y](_AsyncIterable[Y]):
    def __aiter__(self) -> "_AsyncIterator[Y]":
        return self

    def __anext__(self) -> _Awaitable[Y]:
        raise NotImplementedError

    def _let_go(self) -> None:
        pass

# What an `async with` can use.
class _AsyncContextManager[Y]:
    async def __aenter__(self) -> Y:
        raise NotImplementedError

    async def __aexit__(self, exc_type: type[BaseException] | None, exc: BaseException | None,
                        traceback: object) -> bool | None:
        return None

# What the event loop does with code that closes something later.
_closers: list[Callable[[_Coroutine[None]], None]] = []

# What a call of an `async def` with a `yield` gives. Whenever its code stops, it either has an
# item, or waits for something like a coroutine.
class _AsyncGenerator[Y, S](_AsyncIterator[Y]):
    def __init__(self, given: Y, sent: S | None) -> None:
        self._state = 0
        self._which = 0
        self._thrown: BaseException | None = None
        self._holds = False
        self._given: Y = given
        # Whether somebody waits for an item, and whether there is one.
        self._is_asked = False
        self._has_item = False
        self._sent: S | None = sent

    async def __anext__(self) -> Y:
        self._start_with(CoroutineThrown())
        async for item in self:
            return item
        raise StopAsyncIteration

    # An exception for the coroutine that asks is one for this object, even if it comes early.
    def _start_with(self, error: BaseException | None) -> None:
        if error is not None:
            self._begin()
            self._is_asked = False
            if self._state <= 0:
                self._state = -1
                raise error
            self._thrown = error

    def _begin(self) -> None:
        if self._is_asked and self._state != -1:
            raise RuntimeError("anext(): asynchronous generator is already running")
        self._is_asked = True

    def _go_on(self) -> bool:
        return AsyncStops(self)

    def _hand_on(self, error: BaseException) -> bool:
        self._thrown = error
        if not isinstance(error, GeneratorExit):
            return False
        self._is_asked = False
        try:
            if not AsyncStops(self):
                raise RuntimeError("coroutine ignored GeneratorExit")
        except (GeneratorExit, StopAsyncIteration):
            pass
        return True

    async def asend(self, value: S, /) -> Y:
        self._start_with(CoroutineThrown())
        if self._state == 0 and value is not None:
            raise TypeError("can't send non-None value to a just-started async generator")
        self._sent = value
        async for item in self:
            return item
        raise StopAsyncIteration

    async def athrow(self, error: BaseException, /) -> Y:
        thrown = CoroutineThrown()
        if thrown is not None:
            error = thrown
        if self._state == 0:
            self._state = -1
            raise error
        if self._state != -1:
            self._thrown = error
        async for item in self:
            return item
        raise StopAsyncIteration

    async def aclose(self) -> None:
        error = CoroutineThrown()
        self._start_with(error)
        if self._state == 0:
            self._state = -1
        if self._state != -1:
            self._thrown = error if error is not None else GeneratorExit()
            try:
                async for _ in self:
                    raise RuntimeError("async generator ignored GeneratorExit")
            except (GeneratorExit, StopAsyncIteration):
                pass

    # The loop that had it for itself ended early.
    def _let_go(self) -> None:
        if self._state > 0 and len(_closers) > 0:
            _closers[-1](self.aclose())

    def _give_up(self) -> None:
        RefuseLater(not self._holds, "giving up an asynchronous generator that is still in a `with` or `try` "
            "is not supported yet; `contextlib.aclosing` closes it")

# With one argument, the compiler makes these calls of `__aiter__` and `__anext__`.
def aiter[Y](async_iterable: _AsyncIterable[Y], /) -> _AsyncIterator[Y]:
    return async_iterable.__aiter__()

def anext[Y](async_iterator: _AsyncIterator[Y], /) -> _Awaitable[Y]:
    return async_iterator.__anext__()

async def _anext_or[Y](step: _Awaitable[Y], default: Literal[None]) -> Y | None:
    try:
        return await step
    except StopAsyncIteration:
        return None

async def _anext_or[Y, D](step: _Awaitable[Y], default: D) -> Y | D:
    try:
        return await step
    except StopAsyncIteration:
        return default

def anext[Y](async_iterator: _AsyncIterator[Y], default: Literal[None], /) -> _Awaitable[Y | None]:
    return _anext_or(async_iterator.__anext__(), None)

def anext[Y, D](async_iterator: _AsyncIterator[Y], default: D, /) -> _Awaitable[Y | D]:
    return _anext_or(async_iterator.__anext__(), default)

def CoroutineNext[T](it: _Coroutine[T], /) -> _Wait | None: ...
def CoroutineStops[T](it: _Coroutine[T], /) -> bool: ...
# Whether its code wants to know of an exception that comes before it starts, and that exception.
def CoroutineLooks[T](it: _Coroutine[T], /) -> bool: ...
def CoroutineThrown() -> BaseException | None: ...
def CoroutineUnused[T](it: _Coroutine[T], /) -> None: ...
def AsyncStops[Y, S](it: _AsyncGenerator[Y, S], /) -> bool: ...

def _iter[T](items: list[T], /) -> Iterator[T]:
    for item in items:
        yield item

def _iter[T](items: set[T], /) -> Iterator[T]:
    return _each_item(items, len(items))

def _iter[K, V](items: dict[K, V], /) -> Iterator[K]:
    return _each_key(items, len(items))

def _iter[T](items: tuple[T, ...], /) -> Iterator[T]:
    for item in items:
        yield item

def _iter(items: str, /) -> Iterator[str]:
    for character in items:
        yield character

def _reversed[T](items: list[T], /) -> Iterator[T]:
    at = len(items) - 1
    while 0 <= at < len(items):
        yield items[at]
        at -= 1

def _reversed[T](items: tuple[T, ...], /) -> Iterator[T]:
    for at in range(len(items) - 1, -1, -1):
        yield items[at]

def _reversed(items: str, /) -> Iterator[str]:
    for character in reversed(items):
        yield character

def _reversed[K, V](items: dict[K, V], /) -> Iterator[K]:
    return _each_key_back(items, len(items))

# These notice what changes between the call and the first item.
def _each_item[T](items: set[T], size: int, /) -> Iterator[T]:
    if len(items) != size:
        raise RuntimeError("Set changed size during iteration")
    yield from items

def _check_size[K, V](items: dict[K, V], size: int, /) -> None:
    if len(items) != size:
        raise RuntimeError("dictionary changed size during iteration")

def _each_key[K, V](items: dict[K, V], size: int, /) -> Iterator[K]:
    _check_size(items, size)
    yield from items

def _each_key_back[K, V](items: dict[K, V], size: int, /) -> Iterator[K]:
    _check_size(items, size)
    yield from reversed(items)

def _each_value[K, V](items: dict[K, V], size: int, /) -> Iterator[V]:
    _check_size(items, size)
    yield from items.values()

def _each_value_back[K, V](items: dict[K, V], size: int, /) -> Iterator[V]:
    _check_size(items, size)
    yield from reversed(items.values())

def _each_entry[K, V](items: dict[K, V], size: int, /) -> Iterator[tuple[K, V]]:
    _check_size(items, size)
    yield from items.items()

def _each_entry_back[K, V](items: dict[K, V], size: int, /) -> Iterator[tuple[K, V]]:
    _check_size(items, size)
    yield from reversed(items.items())

# What `iter(x)`, `x.keys()` and the like are where a program keeps them, for an `x` around a
# dictionary, which its `_kept` returns.
def _iter_of[X, T](x: X, /) -> Iterator[T]:
    return iter(x._kept())

def _reversed_of[X, T](x: X, /) -> Iterator[T]:
    return reversed(x._kept())

def _keys_of[X, K, V](x: X, /) -> _dict_keys[K, V]:
    return _dict_keys(x._kept())

def _values_of[X, K, V](x: X, /) -> _dict_values[K, V]:
    return _dict_values(x._kept())

def _items_of[X, K, V](x: X, /) -> _dict_items[K, V]:
    return _dict_items(x._kept())

# A loop over an object without an `__iter__`, `in` without a `__contains__`, and the dictionary of
# an object with `keys`.
def _each_by_place[X, T](items: X, /) -> Iterator[T]:
    at = 0
    while True:
        try:
            item = items[at]
        except (IndexError, StopIteration):
            return
        yield item
        at += 1

def _each_back[X, T](items: X, /) -> Iterator[T]:
    for at in range(len(items) - 1, -1, -1):
        try:
            item = items[at]
        except (IndexError, StopIteration):
            return
        yield item

def _is_among[V, X](value: V, items: X, /) -> bool:
    for item in items:
        if item == value:
            return True
    return False

def _is_not_among[V, X](value: V, items: X, /) -> bool:
    return not _is_among(value, items)

def _dict_of[X, K, V](items: X, /) -> dict[K, V]:
    return {key: items[key] for key in items.keys()}

def _update_by_keys[X, K, V](whole: dict[K, V], items: X, /) -> None:
    for key in items.keys():
        whole[key] = items[key]

# `max` and `min` of several values, if they can have different types or there is a `key`.
def _largest[T](first: T, /, *others: T) -> T:
    for other in others:
        if other > first:
            first = other
    return first

def _smallest[T](first: T, /, *others: T) -> T:
    for other in others:
        if other < first:
            first = other
    return first

def _largest_by[T, K](*items: T, key: Callable[[T], K]) -> T:
    return max(items, key=key)

def _smallest_by[T, K](*items: T, key: Callable[[T], K]) -> T:
    return min(items, key=key)

# Looking for something that isn't of the type of the items, but can be equal to one of them.
def _is_in[T, V](value: V, items: Sequence[T], /) -> bool:
    for item in items:
        if item == value:
            return True
    return False

def _is_not_in[T, V](value: V, items: Sequence[T], /) -> bool:
    return not _is_in(value, items)

def _find_equal[T, V](items: list[T], value: V, /) -> int:
    for at, item in enumerate(items):
        if item == value:
            return at
    raise ValueError("list.index(x): x not in list")

def _count_equal[T, V](items: list[T], value: V, /) -> int:
    count = 0
    for item in items:
        if item == value:
            count += 1
    return count

def _remove_equal[T, V](items: list[T], value: V, /) -> None:
    for at, item in enumerate(items):
        if item == value:
            del items[at]
            return
    raise ValueError("list.remove(x): x not in list")

# `getattr(f(), "name", value)`, if what `f` returns has no such attribute.
def _second[A, B](first: A, second: B) -> B:
    return second

# A set that nobody can change, so that it can be a key. Its items have the order of a set.
@final
class frozenset[T]:
    def __init__(self, iterable: Iterable[T] = (), /) -> None:
        self._items: set[T] = set(iterable)
        self._hash = 0

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, item: T) -> bool:
        return item in self._items

    def __iter__(self) -> Iterator[T]:
        yield from self._items

    def __repr__(self) -> str:
        return f"frozenset({self._items})" if self._items else "frozenset()"

    def __hash__(self) -> int:
        if self._hash == 0:
            found = 0
            for item in self._items:
                found ^= _mixed_hash(hash(item))
            self._hash = _whole_hash(found, len(self._items))
        return self._hash

    def _plain(self) -> set[T]:
        return self._items

    def __eq__(self, other: frozenset[T]) -> bool:
        return self._items == other._items

    def __eq__(self, other: set[T]) -> bool:
        return self._items == other

    def __le__(self, other: frozenset[T]) -> bool:
        return self._items <= other._items

    def __le__(self, other: set[T]) -> bool:
        return self._items <= other

    def __lt__(self, other: frozenset[T]) -> bool:
        return self._items < other._items

    def __lt__(self, other: set[T]) -> bool:
        return self._items < other

    def __ge__(self, other: frozenset[T]) -> bool:
        return self._items >= other._items

    def __ge__(self, other: set[T]) -> bool:
        return self._items >= other

    def __gt__(self, other: frozenset[T]) -> bool:
        return self._items > other._items

    def __gt__(self, other: set[T]) -> bool:
        return self._items > other

    def __or__(self, other: frozenset[T]) -> frozenset[T]:
        return _frozen(self._items | other._items)

    def __or__(self, other: set[T]) -> frozenset[T]:
        return _frozen(self._items | other)

    def __ror__(self, other: set[T]) -> set[T]:
        return other | self._items

    def __and__(self, other: frozenset[T]) -> frozenset[T]:
        return _frozen(self._items & other._items)

    def __and__(self, other: set[T]) -> frozenset[T]:
        return _frozen(self._items & other)

    def __rand__(self, other: set[T]) -> set[T]:
        return other & self._items

    def __sub__(self, other: frozenset[T]) -> frozenset[T]:
        return _frozen(self._items - other._items)

    def __sub__(self, other: set[T]) -> frozenset[T]:
        return _frozen(self._items - other)

    def __rsub__(self, other: set[T]) -> set[T]:
        return other - self._items

    def __xor__(self, other: frozenset[T]) -> frozenset[T]:
        return _frozen(self._items ^ other._items)

    def __xor__(self, other: set[T]) -> frozenset[T]:
        return _frozen(self._items ^ other)

    def __rxor__(self, other: set[T]) -> set[T]:
        return other ^ self._items

    def copy(self) -> frozenset[T]:
        return self

    def union(self, *others: Iterable[T]) -> frozenset[T]:
        items = self._items.copy()
        for other in others:
            items.update(other)
        return _frozen(items)

    def intersection(self, *others: Iterable[T]) -> frozenset[T]:
        items = self._items.copy()
        for other in others:
            items = items.intersection(other)
        return _frozen(items)

    def difference(self, *others: Iterable[T]) -> frozenset[T]:
        items = self._items.copy()
        for other in others:
            items.difference_update(other)
        return _frozen(items)

    def symmetric_difference(self, other: Iterable[T], /) -> frozenset[T]:
        return _frozen(self._items.symmetric_difference(other))

    def issubset(self, other: Iterable[T], /) -> bool:
        return self._items.issubset(other)

    def issuperset(self, other: Iterable[T], /) -> bool:
        return self._items.issuperset(other)

    def isdisjoint(self, other: Iterable[T], /) -> bool:
        return self._items.isdisjoint(other)

def frozenset[T](items: frozenset[T], /) -> frozenset[T]:
    return items

def frozenset[T](items: set[T], /) -> frozenset[T]:
    return _frozen(set(items))

def _frozen[T](items: set[T]) -> frozenset[T]:
    new: frozenset[T] = frozenset()
    new._items = items
    return new

# What Python computes, bit by bit: dictionaries and sets are in the order of this.
def _mixed_hash(item: int) -> int:
    most = 0xFFFF_FFFF_FFFF_FFFF
    bits = item & most
    return (bits ^ 89869747 ^ bits << 16 & most) * 3644798167 & most

def _whole_hash(found: int, count: int) -> int:
    most = 0xFFFF_FFFF_FFFF_FFFF
    found ^= (count + 1) * 1927868237 & most
    found ^= found >> 11 ^ found >> 25
    found = found * 69069 + 907133923 & most
    if found == most:
        return 590923713
    return found - most - 1 if found > most >> 1 else found

@final
class frozendict[K, V]:
    def __init__(self, items: Iterable[tuple[K, V]] = (), /) -> None:
        self._items: dict[K, V] = dict(items)
        self._hash = 0

    def __getitem__(self, key: K) -> V:
        return self._items[key]

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, key: K) -> bool:
        return key in self._items

    def __iter__(self) -> Iterator[K]:
        yield from self._items

    def __reversed__(self) -> Iterator[K]:
        yield from reversed(self._items)

    def __repr__(self) -> str:
        return f"frozendict({self._items})" if self._items else "frozendict()"

    def __hash__(self) -> int:
        if self._hash == 0:
            found = 0
            for key, value in self._items.items():
                found ^= _mixed_hash(hash((key, value)))
            self._hash = _whole_hash(found, len(self._items))
        return self._hash

    def __eq__(self, other: frozendict[K, V]) -> bool:
        return self._items == other._items

    def __eq__(self, other: dict[K, V]) -> bool:
        return self._items == other

    def __or__(self, other: frozendict[K, V]) -> frozendict[K, V]:
        return _frozen_dict(self._items | other._items)

    def __or__(self, other: dict[K, V]) -> frozendict[K, V]:
        return _frozen_dict(self._items | other)

    def __ror__(self, other: dict[K, V]) -> dict[K, V]:
        return other | self._items

    def _dict(self) -> dict[K, V]:
        return self._items

    def copy(self) -> frozendict[K, V]:
        return self

    def get(self, key: K, default: V, /) -> V:
        return self._items.get(key, default)

    def get(self, key: K, default: V | None = None, /) -> V | None:
        return self._items.get(key, default)

    def keys(self) -> _dict_keys[K, V]:
        return _dict_keys(self._items)

    def values(self) -> _dict_values[K, V]:
        return _dict_values(self._items)

    def items(self) -> _dict_items[K, V]:
        return _dict_items(self._items)

def frozendict[K, V](items: frozendict[K, V], /) -> frozendict[K, V]:
    return items

def frozendict[K, V](items: dict[K, V], /) -> frozendict[K, V]:
    return _frozen_dict(items.copy())

def frozendict[V](**items: V) -> frozendict[str, V]:
    return _frozen_dict(items)

def frozendict[V](items: dict[str, V], /, **more: V) -> frozendict[str, V]:
    return _frozen_dict(items | more)

def frozendict[V](items: Iterable[tuple[str, V]], /, **more: V) -> frozendict[str, V]:
    return _frozen_dict(dict(items) | more)

def _frozen_dict[K, V](items: dict[K, V]) -> frozendict[K, V]:
    new: frozendict[K, V] = frozendict()
    new._items = items
    return new

# What `keys`, `values` and `items` return, where a program keeps it. They see every change.

@final
class _dict_keys[K, V]:
    def __init__(self, items: dict[K, V], /) -> None:
        self._items = items

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, key: K) -> bool:
        return key in self._items

    def __iter__(self) -> Iterator[K]:
        yield from self._items

    def _kept_iter(self) -> Iterator[K]:
        return iter(self._items)

    def __reversed__(self) -> Iterator[K]:
        yield from reversed(self._items)

    def _kept_reversed(self) -> Iterator[K]:
        return reversed(self._items)

    def __repr__(self) -> str:
        return f"dict_keys({list(self._items)})"

    def __eq__(self, other: set[K]) -> bool:
        return set(self._items) == other

    def __eq__(self, other: _dict_keys[K, V]) -> bool:
        return set(self._items) == set(other._items)

    def __and__(self, other: set[K]) -> set[K]:
        return set(self._items) & other

    def __and__(self, other: _dict_keys[K, V]) -> set[K]:
        return set(self._items) & set(other._items)

    def __rand__(self, other: set[K]) -> set[K]:
        return other & set(self._items)

    def __or__(self, other: set[K]) -> set[K]:
        return set(self._items) | other

    def __or__(self, other: _dict_keys[K, V]) -> set[K]:
        return set(self._items) | set(other._items)

    def __ror__(self, other: set[K]) -> set[K]:
        return other | set(self._items)

    def __sub__(self, other: set[K]) -> set[K]:
        return set(self._items) - other

    def __sub__(self, other: _dict_keys[K, V]) -> set[K]:
        return set(self._items) - set(other._items)

    def __rsub__(self, other: set[K]) -> set[K]:
        return other - set(self._items)

    def __xor__(self, other: set[K]) -> set[K]:
        return set(self._items) ^ other

    def __xor__(self, other: _dict_keys[K, V]) -> set[K]:
        return set(self._items) ^ set(other._items)

    def __rxor__(self, other: set[K]) -> set[K]:
        return other ^ set(self._items)

    def isdisjoint(self, other: Iterable[K], /) -> bool:
        return set(self._items).isdisjoint(other)

@final
class _dict_values[K, V]:
    def __init__(self, items: dict[K, V], /) -> None:
        self._items = items

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, value: V) -> bool:
        return value in self._items.values()

    def __iter__(self) -> Iterator[V]:
        yield from self._items.values()

    def _kept_iter(self) -> Iterator[V]:
        return _each_value(self._items, len(self._items))

    def __reversed__(self) -> Iterator[V]:
        yield from reversed(self._items.values())

    def _kept_reversed(self) -> Iterator[V]:
        return _each_value_back(self._items, len(self._items))

    def __repr__(self) -> str:
        return f"dict_values({list(self._items.values())})"

@final
class _dict_items[K, V]:
    def __init__(self, items: dict[K, V], /) -> None:
        self._items = items

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, item: tuple[K, V]) -> bool:
        return item[0] in self._items and self._items[item[0]] == item[1]

    def __iter__(self) -> Iterator[tuple[K, V]]:
        yield from self._items.items()

    def _kept_iter(self) -> Iterator[tuple[K, V]]:
        return _each_entry(self._items, len(self._items))

    def __reversed__(self) -> Iterator[tuple[K, V]]:
        yield from reversed(self._items.items())

    def _kept_reversed(self) -> Iterator[tuple[K, V]]:
        return _each_entry_back(self._items, len(self._items))

    def __repr__(self) -> str:
        return f"dict_items({list(self._items.items())})"

    def __eq__(self, other: _dict_items[K, V]) -> bool:
        return self._items == other._items

class sentinel:
    def __init__(self, name: str, /, *, repr: str | None = None) -> None:
        self.__name__ = name
        self._text = repr or name

    def __repr__(self) -> str:
        return self._text

# `type(x)` as a text, for everything whose class is no value.

def _text_of_type[T](x: T) -> str:
    module = type(x).__module__
    if module == "builtins":
        return f"<class '{type(x).__qualname__}'>"
    return f"<class '{module}.{type(x).__qualname__}'>"

# Gives a new group the places, the cause and the context of the one that it is a part of.
def ErrorFollows(new: BaseException, old: BaseException) -> None: ...
def ErrorIsPart(new: BaseException, old: BaseException) -> bool: ...
def SetErrorText(error: BaseException, text: str) -> None: ...
def Same[A, B](value: A) -> B: ...

# `raise _again(error)` goes on with an exception as it is, and `raise _anew(error)` only adds the
# place where that happens.
def _again[E: BaseException](error: E, /) -> E: ...
def _anew[E: BaseException](error: E, /) -> E: ...

# The exceptions of a group in the order in which a traceback shows them, each before those inside
# of it. A mark takes one of them with all that it has inside.
@final
class _Nodes:
    def __init__(self, first: BaseException) -> None:
        self.all: list[BaseException] = []
        self._sizes: list[int] = []
        self._marks: list[bool] = []
        self._next = 0
        self.at = 0
        self._add(first)

    def _add(self, error: BaseException) -> None:
        at = len(self.all)
        self.all.append(error)
        self._sizes.append(0)
        self._marks.append(False)
        if isinstance(error, BaseExceptionGroup):
            for inner in error.exceptions:
                self._add(inner)
        self._sizes[at] = len(self.all) - at

    def goes_on(self) -> bool:
        self.at = self._next
        self._next += 1
        return self.at < len(self.all)

    def mark(self) -> None:
        self._marks[self.at] = True
        self._next = self.at + self._sizes[self.at]

    def is_marked(self) -> bool:
        return self._marks[0]

    # What is marked in a group, or everything else, as a group of the same form.
    def pick(self, wanted: bool, at: int = 0) -> BaseExceptionGroup | None:
        group = self.all[at]
        if not isinstance(group, BaseExceptionGroup):
            return None
        if self._marks[at]:
            return group if wanted else None
        picked: list[BaseException] = []
        at += 1
        for error in group.exceptions:
            if self._marks[at]:
                if wanted:
                    picked.append(error)
            elif isinstance(error, BaseExceptionGroup):
                part = self.pick(wanted, at)
                if part is not None:
                    picked.append(part)
            elif not wanted:
                picked.append(error)
            at += self._sizes[at]
        return group._with(picked) if picked else None

# `_form` says what Python shows as the exceptions of a group: 1 for a list, 2 for a tuple, and 3
# if nobody knows which of them it was. The compiler finds that out.
class BaseExceptionGroup(BaseException):
    def __init__(self, message: str, exceptions: Sequence[BaseException], _form: int = 1, /) -> None:
        self._refuse_others(exceptions)
        self._make(message, exceptions, _form)

    # Python only has a group below `Exception` for errors below it.
    def _refuse_others(self, exceptions: Sequence[BaseException], /) -> None:
        if isinstance(self, Exception) and len(exceptions) > 0:
            for error in exceptions:
                if not isinstance(error, Exception):
                    name = type(self).__name__
                    where = "an ExceptionGroup" if name == "ExceptionGroup" else repr(name)
                    raise TypeError(f"Cannot nest BaseExceptions in {where}")

    def _make(self, message: str, exceptions: Sequence[BaseException], _form: int, /) -> None:
        count = len(exceptions)
        RefuseValue(count > 0, "second argument (exceptions) must be a non-empty sequence")
        self._errors: tuple[BaseException, ...] = tuple(exceptions)
        self._message = message
        self._kind = _form
        SetErrorText(self, f"{message} ({count} sub-exception{'' if count == 1 else 's'})")

    @property
    def args(self) -> tuple[Any, ...]:
        values = self._arguments
        if values is None or len(values) == 0:
            RefuseLater(self._kind < 3, "the `args` of a group that is made of something else than a list or a tuple are not supported yet")
            errors = list(self._errors)
            values = (self._message, errors) if self._kind == 1 else (self._message, tuple(errors))
            self._arguments = values
        return values

    @args.setter
    def args(self, value: tuple[Any, ...]) -> None:
        RefuseLater(len(value) > 0, "taking the `args` of a group away is not supported yet")
        self._arguments = value

    # Comes first in the `__init__` of a class in the program, because in Python, the arguments of
    # the call make the group, whatever that does.
    def _start_group(self, message: str, exceptions: Sequence[BaseException], _form: int = 1, /) -> None:
        if self._kind == 0:
            self._refuse_others(exceptions)
            self._make(message, exceptions, _form)

    @property
    def message(self) -> str:
        return self._message

    @property
    def exceptions(self) -> tuple[BaseException, ...]:
        return self._errors

    def __repr__(self) -> str:
        RefuseLater(self._kind < 3, "the `repr` of a group that a function made of either a list or a tuple")
        all = ", ".join([repr(error) for error in self._errors])
        comma = "," if len(self._errors) == 1 else ""
        return f"{type(self).__name__}({self.message!r}, " + (f"({all}{comma}))" if self._kind == 2 else f"[{all}])")

    def derive(self, excs: list[BaseException], /) -> BaseExceptionGroup:
        return BaseExceptionGroup(self.message, excs)

    def _with(self, errors: list[BaseException]) -> BaseExceptionGroup:
        group = self.derive(errors)
        ErrorFollows(group, self)
        return group

    def _marked[E: BaseException](self, condition: type[E]) -> _Nodes:
        nodes = _Nodes(self)
        while nodes.goes_on():
            if isinstance(nodes.all[nodes.at], condition):
                nodes.mark()
        return nodes

    def _marked(self, condition: Callable[[BaseException], bool]) -> _Nodes:
        nodes = _Nodes(self)
        while nodes.goes_on():
            if condition(nodes.all[nodes.at]):
                nodes.mark()
        return nodes

    def split[E: BaseException](
        self, condition: type[E], /
    ) -> tuple[BaseExceptionGroup | None, BaseExceptionGroup | None]:
        nodes = self._marked(condition)
        return nodes.pick(True), nodes.pick(False)

    def split(
        self, condition: Callable[[BaseException], bool], /
    ) -> tuple[BaseExceptionGroup | None, BaseExceptionGroup | None]:
        nodes = self._marked(condition)
        return nodes.pick(True), nodes.pick(False)

    def subgroup[E: BaseException](self, condition: type[E], /) -> BaseExceptionGroup | None:
        return self._marked(condition).pick(True)

    def subgroup(self, condition: Callable[[BaseException], bool], /) -> BaseExceptionGroup | None:
        return self._marked(condition).pick(True)

def BaseExceptionGroup(message: str, exceptions: Sequence[Exception], _form: int = 1, /) -> ExceptionGroup:
    return ExceptionGroup(message, exceptions, _form)

def BaseExceptionGroup(message: str, exceptions: Sequence[BaseException], _form: int = 1, /) -> BaseExceptionGroup:
    errors: list[Exception] = []
    for error in exceptions:
        if isinstance(error, Exception):
            errors.append(error)
    if len(errors) == len(exceptions):
        return ExceptionGroup(message, errors, _form)
    return BaseExceptionGroup(message, exceptions, _form)

class ExceptionGroup(BaseExceptionGroup, Exception):
    def __init__(self, message: str, exceptions: Sequence[Exception], _form: int = 1, /) -> None:
        self._make(message, exceptions, _form)

    @property
    def exceptions(self) -> tuple[Exception, ...]:
        return Same(self._errors)

    def derive(self, excs: list[Exception], /) -> ExceptionGroup:
        return ExceptionGroup(self.message, excs)

    def _with(self, errors: list[BaseException]) -> ExceptionGroup:
        group = self.derive([error for error in errors if isinstance(error, Exception)])
        ErrorFollows(group, self)
        return group

    def split[E: BaseException](self, condition: type[E], /) -> tuple[ExceptionGroup | None, ExceptionGroup | None]:
        nodes = self._marked(condition)
        return _of_errors(nodes.pick(True)), _of_errors(nodes.pick(False))

    def split(self, condition: Callable[[Exception], bool], /) -> tuple[ExceptionGroup | None, ExceptionGroup | None]:
        nodes = self._marked(lambda error: isinstance(error, Exception) and condition(error))
        return _of_errors(nodes.pick(True)), _of_errors(nodes.pick(False))

    def subgroup[E: BaseException](self, condition: type[E], /) -> ExceptionGroup | None:
        return _of_errors(self._marked(condition).pick(True))

    def subgroup(self, condition: Callable[[Exception], bool], /) -> ExceptionGroup | None:
        nodes = self._marked(lambda error: isinstance(error, Exception) and condition(error))
        return _of_errors(nodes.pick(True))

def _of_errors(group: BaseExceptionGroup | None) -> ExceptionGroup | None:
    if group is None or isinstance(group, ExceptionGroup):
        return group
    RefuseLater(False, "a part of an `ExceptionGroup` that has another class")
    return None

# An exception on its way through the parts of an `except*`. Each takes what it handles out of the
# rest, and what is raised there waits until all of them are done.
@final
class _Star:
    def __init__(self, error: BaseException) -> None:
        self._first = error
        self.is_alone = not isinstance(error, BaseExceptionGroup)
        self._rest: BaseException | None = error
        self._nodes = _Nodes(error)
        self._taken: list[BaseExceptionGroup] = []
        self._raised: list[BaseException] = []
        self.result = error

    def goes_on(self) -> bool:
        return self._rest is not None and self._nodes.goes_on()

    def error(self) -> BaseException:
        return self._nodes.all[self._nodes.at]

    def takes(self) -> None:
        self._nodes.mark()

    def splits(self) -> bool:
        rest = self._rest
        if rest is None:
            return False
        nodes = self._nodes
        part = nodes.pick(True)
        if self.is_alone:
            if nodes.is_marked():
                part = BaseExceptionGroup("", (rest,))
                self._rest = None
        else:
            self._rest = nodes.pick(False)
        if self._rest is not None:
            self._nodes = _Nodes(self._rest)
        if part is None:
            return False
        self._taken.append(part)
        return True

    def part(self) -> BaseExceptionGroup:
        return self._taken[-1]

    # The same for an `except*` that only handles what is an `Exception`.
    def errors(self) -> ExceptionGroup:
        part = _of_errors(self._taken[-1])
        assert part is not None
        return part

    def adds(self, error: BaseException) -> None:
        self._raised.append(error)

    # Whether something is left to be raised. What was raised again as it is goes back to its place
    # in the group.
    def ends(self) -> bool:
        first = self._first
        rest = self._rest
        raised = self._raised
        if not isinstance(first, BaseExceptionGroup):
            if raised:
                self.result = raised[0]
            return len(raised) > 0 or rest is not None
        same: set[int] = set()
        new: list[BaseException] = []
        for error in raised:
            if isinstance(error, BaseExceptionGroup) and ErrorIsPart(error, first):
                same.update([id(inner) for inner in _Nodes(error).all])
            else:
                new.append(error)
        if rest is not None:
            same.update([id(inner) for inner in _Nodes(rest).all])
        nodes = _Nodes(first)
        while nodes.goes_on():
            error = nodes.all[nodes.at]
            if id(error) in same and not isinstance(error, BaseExceptionGroup):
                nodes.mark()
        left = nodes.pick(True)
        if left is not None:
            new.append(left)
        if len(new) == 1:
            self.result = new[0]
        elif new:
            self.result = BaseExceptionGroup("", new)
        return len(new) > 0
