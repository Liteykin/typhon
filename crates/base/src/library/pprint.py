# Later: PrettyPrinter.format
# The runtime walks through the value, and the compiler says which classes there are.
from io import TextIOBase

def PrettyWrite[T](x: list[T], indent: int, width: int, depth: int, how: int, classes: str) -> str: ...
def RefuseValue(allowed: bool, text: str) -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

def pformat[T](object: T, indent: int = 1, width: int = 80, depth: int | None = None, *, compact: bool = False,
               expand: bool = False, sort_dicts: bool = True, underscore_numbers: bool = False) -> str:
    RefuseValue(indent >= 0, "indent must be >= 0")
    RefuseValue(depth is None or depth > 0, "depth must be > 0")
    RefuseValue(width != 0, "width must be != 0")
    RefuseValue(not (compact and expand), "compact and expand are incompatible")
    RefuseLater(not expand, "`expand=True` is not supported yet")
    return PrettyWrite([object], indent, width, depth or -1, compact + 2 * sort_dicts + 8 * underscore_numbers, "")

# Wide enough for every value to be in one line.
_WIDEST = 1 << 62

def saferepr[T](object: T) -> str:
    return PrettyWrite([object], 1, _WIDEST, -1, 2, "")

def isreadable[T](object: T) -> bool:
    return PrettyWrite([object], 1, _WIDEST, -1, 6, "") == "r"

def isrecursive[T](object: T) -> bool:
    return PrettyWrite([object], 1, _WIDEST, -1, 6, "") == "c"

def pprint[T](object: T, stream: TextIOBase | None = None, indent: int = 1, width: int = 80, depth: int | None = None,
              *, compact: bool = False, expand: bool = False, sort_dicts: bool = True,
              underscore_numbers: bool = False) -> None:
    text = pformat(object, indent, width, depth, compact=compact, expand=expand, sort_dicts=sort_dicts,
                   underscore_numbers=underscore_numbers)
    if stream is None:
        print(text)
    else:
        stream.write(text + "\n")

def pp[T](object: T, stream: TextIOBase | None = None, indent: int = 1, width: int = 80, depth: int | None = None,
          *, compact: bool = False, expand: bool = False, sort_dicts: bool = False,
          underscore_numbers: bool = False) -> None:
    pprint(object, stream, indent, width, depth, compact=compact, expand=expand, sort_dicts=sort_dicts,
           underscore_numbers=underscore_numbers)

class PrettyPrinter:
    def __init__(self, indent: int = 1, width: int = 80, depth: int | None = None, stream: TextIOBase | None = None,
                 *, compact: bool = False, expand: bool = False, sort_dicts: bool = True,
                 underscore_numbers: bool = False) -> None:
        RefuseValue(indent >= 0, "indent must be >= 0")
        RefuseValue(depth is None or depth > 0, "depth must be > 0")
        RefuseValue(width != 0, "width must be != 0")
        RefuseValue(not (compact and expand), "compact and expand are incompatible")
        self._indent = indent
        self._width = width
        self._depth = depth
        self._stream = stream
        self._how = (compact, expand, sort_dicts, underscore_numbers)

    def isreadable[T](self, object: T) -> bool:
        return isreadable(object)

    def isrecursive[T](self, object: T) -> bool:
        return isrecursive(object)

    def pformat[T](self, object: T) -> str:
        compact, expand, sort_dicts, underscore_numbers = self._how
        return pformat(object, self._indent, self._width, self._depth, compact=compact, expand=expand,
                       sort_dicts=sort_dicts, underscore_numbers=underscore_numbers)

    def pprint[T](self, object: T) -> None:
        text = self.pformat(object)
        if self._stream is None:
            print(text)
        else:
            self._stream.write(text + "\n")
