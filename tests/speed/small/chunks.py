"""Many small `bytes`, one after the other."""


def chunk(number: int) -> bytes:
    return str(number).encode()


total = 0
for i in range(5_000_000):
    total += chunk(i)[-1]
print(total)
