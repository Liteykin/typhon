"""The traceback says how often the same line repeats."""


def down(n: int, words: list[str]) -> int:
    if n == 0:
        return int(words[n])
    return down(n - 1, words)


print(down(4, ["a"]))
