"""Many small `bytes`, one after the other."""


def chunk(number: int) -> bytes:
    try:
        return str(number).encode()
    except (IndexError, LookupError, ValueError):
        return b"?"


total = 0
for i in range(5_000_000):
    data = chunk(i)
    assert data
    total += data[-1]
print(total)
