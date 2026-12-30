"""Types of empty and mixed lists and dictionaries, from the function that they are given to."""

import doctest


def total(costs: dict[str, dict[str, int | float]], first: str) -> int | float:
    """
    >>> graph = {"a": {"b": 1}, "b": {}}
    >>> total(graph, "a")
    1
    >>> mixed = [[float("inf"), 0], [1, 2]]
    >>> longest(mixed)
    [inf, 1]
    >>> [1, 2.5]
    [1, 2.5]
    >>> parts = [1, "a", None]
    >>> parts
    [1, 'a', None]
    >>> table = {"x": 1, "y": 2.5}
    >>> table["x"]
    1
    >>> longest([[1, 2], [2.5]])
    [1, 2.5]
    """
    return sum(costs[first].values())


def longest(rows: list[list[int | float]]) -> list[int | float]:
    return [row[0] for row in rows]


def names(values: list[str | None]) -> int:
    return len([value for value in values if value])


def main() -> None:
    graph = {"a": {"b": 1, "c": 2}, "b": {}}
    print(total(graph, "a"), graph)
    words = ["a", "b"]
    words.append("c")
    print(names(words), words)
    rows = [[i, i + 1] for i in range(3)]
    print(longest(rows), rows)
    rows[0][0] = 7
    print(rows)


main()
squares = [[1], [4]]
print(longest(squares), squares)
print(doctest.testmod())
