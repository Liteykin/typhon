# Python in Typhon

The [design](spec.md) says which rules a program follows. This page has the details, one part of the language after the
other: what works as in CPython 3.15, and the few places where a program is refused or stops.

Two words come up again and again. **Refused** means an error before the program starts, usually E0901. **Stops** means
that the program says why it can't go on, and exits with 3.

## Functions

- **Functions are values.** They compare and can be keys as in Python. Each run of a `def` makes another function, and
  `a.method == a.method` is true.
- **Wrappers keep what they wrap.** With `ParamSpec` and `Concatenate`, the names, the defaults and the keyword-only
  parameters of the wrapped function survive.
- **`TypeIs` and `TypeGuard` are checked.** What such a function says about a value is tested when it runs, and a wrong
  answer stops the program. A function that only returns `isinstance(value, T)` costs nothing extra.
- **`eval`, `exec` and `compile`** take texts that are written in the program. Typhon compiles those with the rest.

## Iterators and generators

- **Everything that gives its items one by one can be kept:** generator expressions, `zip`, `map`, `filter`,
  `enumerate`, `reversed`, all of `itertools`, and the views of dictionaries. In a place for an `Iterator[T]`, the items
  have to be a `T` exactly, and `count`, `cycle`, `repeat`, `tee` and `groupby` are refused there.
- **The order of effects is Python's.** `iter` is called on the first iterable right away, and everything else is read
  late. `product`, `permutations` and `combinations` copy their arguments at once.
- **A loop that is done on the spot has no object at all.** Its code becomes part of the loop around it.
- An iterator that raised "changed size during iteration" ends after that. Python raises the same error again.
- An unfinished generator inside of a `with` or a `try` is closed if only a loop had it. If a variable, an attribute or
  `islice` had it, giving it up stops the program. Its `close()` helps.
- Printing an iterator is refused, because Python would print an address. So is asking for the name of its class.

## Classes

- **Several bases.** A class can have several bases with code. Python's order of classes decides what `super()` means,
  and each class gets its own version of the mixins above it.
- **Bases from Python.** A class can be based on `list`, `dict`, `set`, `frozenset`, `tuple`, `str`, `bytes`, `int`,
  `float`, `complex`, and on the classes of `collections`. Built-in methods don't call overridden ones where CPython's
  don't.
- **Classes are values.** They can be compared, called, and kept in lists and dictionaries, as a `type[Base]`.
- **Read-only types.** A `list[Dog]` fits a parameter of type `Iterable[Animal]` or `Sequence[Animal]`. For `Mapping`,
  `Iterator`, `frozenset` and generic classes of your own, the types inside have to be the same. Other checkers allow
  more there.
- **Special methods** all work, also when they are called by their names: operators, items, `__new__`, `__del__`,
  `__getattr__`, `__buffer__` and descriptors among them.
- **Attributes that come and go.** An object can lack an attribute that a `del` takes away or that not every path sets.
  Reading it raises `AttributeError`, and strict mode wants that handled. If a name from run time can reach a class with
  `setattr` or `__dict__`, its objects can have attributes with any name.
- **Hashes.** A class with `__hash__ = None`, or with `__eq__` and no `__hash__`, has no hash.
- **Protocols** also fit built-in values: a `list[int]` is a `Sized`. Generic ones find their types from methods and
  attributes.
- `copy.copy` of objects with attributes by any name is refused, and so are `__dict__` and `__class__` of a class with
  `__getattribute__`.

### When `__del__` runs

An object ends as soon as nobody has it, in CPython's order:

1. At the end of a function, its variables are cleared from the last to the first. An argument belongs to the called
   function.
2. The operands of an operator stay until the operation is done. Then the right one goes first.
3. Lists and tuples free their items from the back, dictionaries and attributes from the front.
4. An exception keeps the variables of the functions that it left until its `except` ends.
5. An exception in `__del__` is printed and ignored.

Two things can differ. CPython decides by itself when it searches for objects that own each other in a circle, and in a
comprehension over a temporary list, the last item goes one step earlier or later.

## Enums

- Members can be numbers and texts, have attributes from an `__init__`, and their own operators.
- An enum without members can be a base and a type. Its methods are compiled for each enum below it.
- `Color = Enum("Color", "RED GREEN")` at the top of a file is the same as a `class` statement. The members have to be
  written out in the call.
- After `isinstance(x, int)`, a member of an `IntEnum` stands for its number, unless its class has its own method for the
  operator.

## Exceptions

- **`except*` and groups** work, with classes of your own below them.
- **Exceptions have all of their attributes:** `args`, notes, causes, contexts and tracebacks. `args` is a
  `tuple[str, ...]` if a program only gives texts to its exceptions, and a `tuple[Any, ...]` otherwise.
- **The end of the stack.** A program that names `RecursionError` in an `except` counts its calls with Python's limit, or
  that of `sys.setrecursionlimit`, which makes every call slower. In others, functions can call each other some million
  times whatever the limit is, and then the program ends with a `RecursionError`. No `except Exception` catches that one.
  A program whose functions set other limits than a single number of at least 1000 counts its calls as well, because
  Python refuses a limit that they have reached. `max(sys.getrecursionlimit(), 5000)` is never too low and costs nothing.
  If an `import`, the body of a class, a special method or a function that the library calls can set one too, only Python
  knows how many calls there are. A limit below 1000 stops the program then, and so does any that is below the last one
  if the program names `RecursionError`. In others, one of at least 1000 is set even if more calls than that are running,
  where Python has a `RecursionError`.
- **The end of the memory.** A `MemoryError` can be caught for a list, a text or bytes of a size that no computer has.

## Async

- **A coroutine is one object with a state,** and `await` of a known function is a plain call.
- **The event loop runs in one thread and in CPython's order.** `asyncio` can't start threads, connections or processes
  yet. The modules `socket`, `select` and `subprocess` work without it.
- A coroutine that certainly nobody awaits is an error (E0306).
- Strict mode reports an exception of a task where it is raised.

## Matching

- A mapping pattern matches every class that Python registers as a mapping. A sequence pattern matches lists and tuples,
  and is refused for anything else.
- `isinstance` and class patterns take abstract collections, protocols, and generic classes of any kind.

## The library

- **`random`** gives the same numbers as CPython for the same seed, for all distributions.
- **`dataclasses.fields`** of something that can't be a data class is refused, and otherwise raises a `TypeError`.
- **`warnings`** know their caller for a `stacklevel` of 1 or 2.
- **Doctests** and `unittest` run as they are, with CPython's reports.
