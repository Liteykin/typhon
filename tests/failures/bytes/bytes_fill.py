"""`center` wants a single byte to fill up with."""


def add(items: list[bytes], sep: bytes) -> bytes:
    return sep.join(
        part.center(9, sep) for part in items
    )


print(add([b"a"], b"--"))
