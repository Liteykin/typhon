"""Reading a value that no object has yet."""

import sys


class Missing:
    def __get__(self, obj: object, owner: type) -> int:
        if len(sys.argv) < 9:
            raise AttributeError("nothing here")
        return 1


class Thing:
    size = Missing()


print(hasattr(Thing(), "size"), getattr(Thing(), "size", 5))
print(Thing().size)
