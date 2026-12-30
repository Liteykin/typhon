"""Several objects compared with `is` in one line."""


class Room: ...


first = Room()
second = first
third = Room()
print(first is second is first, first is not third is not second, first is second is not None)
print(first is third is None, first is second is third)
