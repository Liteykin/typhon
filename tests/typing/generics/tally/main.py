"""Types that need an import get one, from the library and from another file."""

import collections
from words import by_length, stacked


# The names of these types have to come from somewhere.
def show(groups, stack):
    for size, words in groups.items():
        print(size, words)
    print(stack.items)


def count(words):
    seen = collections.Counter()
    for word in words:
        seen[word] += 1
    return seen


words = ["a", "bb", "a"]
show(by_length(words), stacked(words))
print(count(words).most_common(1))
