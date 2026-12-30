"""`:=` in tests, loops and comprehensions."""


def read(chunks):
    at = 0

    def next_chunk():
        nonlocal at
        at += 1
        return chunks[at - 1] if at <= len(chunks) else ""

    while chunk := next_chunk():
        yield chunk


def first_long(words, least):
    if any(len(found := word) >= least for word in words):
        return found
    return None


def squares(numbers):
    return [square for n in numbers if (square := n * n) % 2 == 0]


def running(numbers):
    total = 0
    return [total := total + n for n in numbers]


def lookup(table, key):
    if (value := table.get(key)) is not None:
        return value * 2
    return -1


def halve(n):
    steps = []
    while (n := n // 2) > 0:
        steps.append(n)
    return steps


print(list(read(["ab", "c", "def"])))
print(first_long(["a", "abc", "abcd"], 3), first_long(["a"], 3))
print(squares([1, 2, 3, 4]), running(range(5)))
print(lookup({"x": 4}, "x"), lookup({"x": 4}, "y"), halve(20))
if (count := len("hello")) > 3:
    print(count, "letters")
