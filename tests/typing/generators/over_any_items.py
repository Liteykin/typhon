"""Generators and functions that go over anything, whatever its items are."""


def chunks(items, size):
    chunk = []
    for item in items:
        chunk.append(item)
        if len(chunk) == size:
            yield chunk
            chunk = []
    if chunk:
        yield chunk


def flatten(rows):
    for row in rows:
        yield from row


def numbered(items, start=1):
    for number, item in enumerate(items, start):
        yield f"{number}. {item}"


def apply(function, items):
    for item in items:
        yield function(item)


def keep(items, test):
    return [item for item in items if test(item)]


def take(items, n):
    out = []
    for item in items:
        if len(out) >= n:
            break
        out.append(item)
    return out


print(list(chunks(range(7), 3)))
print(list(chunks("abcde", 2)))
print(list(flatten([[1], [2, 3]])))
print(list(flatten(chunks(range(4), 3))))
print("\n".join(numbered(w.upper() for w in ["a", "b"])))
print(list(apply(str, range(3))), list(apply(lambda x: x * 2, (n for n in [1, 2]))))
print(keep((n for n in range(9)), lambda n: n % 2 == 0), keep(["a", ""], lambda s: s != ""))
print(take([1, 2, 3], 2), take("abcdef", 2), take({"x": 1.5}, 1))
