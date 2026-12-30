"""A generator inside of a function, which uses what is around it."""


def search(words, least):
    def long():
        if skip is not None:
            yield 0, skip
        for word in words:
            if len(word) >= least:
                yield len(word), word

    skip = words[0] if words else None
    best = None
    for size, word in long():
        if best is None or size > len(best):
            best = word
    return best


print(search(["a", "bcd", "efghi", "jk"], 2))
