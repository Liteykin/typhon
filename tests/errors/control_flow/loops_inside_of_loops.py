"""What is known in loops that are inside of many others, and after loops without an end."""


def deep(value: int | None, words: dict[str, int | None]) -> int:
    if value is None:
        value = 1
    for a in range(2):
        for b in range(2):
            for c in range(2):
                for d in range(2):
                    for e in range(2):
                        for f in range(2):
                            for g in range(2):
                                for h in range(2):
                                    value = value + 1 if a + b + c + d + e + f + g + h else None
    print(value + 1)
    for key in words.keys():
        print(words[key] + 1)
    for number in words.values():
        print(number + 1)
    for name, number in words.items():
        print(name + number)
    if (found := words.get("a")) is not None:
        print(found + 1)
    print(max(words.values()) + 1, max(1, 2) + 1, min(3, value) + 1, abs(5) + 1, round(1.5) + 1, sum([1]) + 1)
    while True:
        print("again")


def tested(value: int | str | None) -> int:
    if isinstance(value, int):
        return 1
    if isinstance(value, str):
        return 2
    if isinstance(value, bytes):
        return 3
    print(value + 1)
