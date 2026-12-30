"""An empty literal for a parameter that takes anything."""


def second[A, B](first: A, last: B) -> B:
    return last


def shown[A](first: A) -> str:
    return repr(first)


print(second({}, 3), second([], 4), second(set(), 4), second(((), []), 5), second([[]], 1))
print(shown({}), shown([]), shown([[]]), shown({1: []}), shown(None))
