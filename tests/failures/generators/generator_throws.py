from collections.abc import Generator


def counter() -> Generator[int, None, str]:
    n = 0
    while True:
        try:
            yield n
        except KeyError as e:
            print("skips", e)
        n += 1


def through() -> Generator[int, None, None]:
    text = yield from counter()
    print(text)


it = through()
print(next(it), next(it))
print(it.throw(KeyError("a")))
it.throw(LookupError("b"))
