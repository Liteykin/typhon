# What of `typing` a program can have as a value.
import sys

# What a type parameter without a default has.
class NoDefaultType:
    def __repr__(self) -> str:
        return "typing.NoDefault"

NoDefault = NoDefaultType()

# What a typed dictionary has that says nothing about other keys.
class _NoExtraItemsType:
    def __repr__(self) -> str:
        return "NoExtraItems"

NoExtraItems = _NoExtraItemsType()

def reveal_type[T](obj: T, /) -> T:
    print(f"Runtime type is {type(obj).__name__!r}", file=sys.stderr)
    return obj
