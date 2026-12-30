"""What nobody can annotate: names in examples.

>>> numbers = []
>>> fill(numbers, 3)
>>> numbers
[0, 1, 2]
>>> numbers = {}
>>> numbers["a"] = 1
>>> numbers
{'a': 1}
"""
from collections.abc import Callable, Iterator


class Stack[T]:
    """
    >>> stack = Stack()
    >>> stack.is_empty()
    True
    >>> stack.push(5)
    >>> stack.push(9)
    >>> stack.push('python')
    >>> len(stack.items)
    3
    >>> stack.pop()
    'python'
    >>> stack.pop()
    9
    >>> stack.pop()
    Traceback (most recent call last):
        ...
    IndexError: pop from empty stack
    """

    def __init__(self) -> None:
        self.items: list[T] = []

    def is_empty(self) -> bool:
        return not self.items

    def push(self, item: T) -> None:
        self.items.append(item)

    def pop(self) -> T:
        """
        >>> stack = Stack()
        >>> stack.push("c")
        >>> stack.push("b")
        >>> [stack.pop(), stack.pop(), len(stack.items)]
        ['b', 'c', 1]
        >>> stack.pop()
        Traceback (most recent call last):
            ...
        IndexError: pop from empty stack
        """
        if not self.items:
            raise IndexError("pop from empty stack")
        return self.items.pop()


def fill(numbers: list[int], count: int) -> None:
    """
    >>> def three():
    ...     return 3
    >>> result = []
    >>> fill(result, three())
    >>> result
    [0, 1, 2]
    >>> fill(result, -1); result=[]; fill(result, 1); result
    [0]
    """
    numbers.extend(range(count))


def area(f: Callable[[float], float], start: float, end: float) -> float:
    """
    >>> def f(x):
    ...    return 5.0
    >>> area(f, 12.0, 14.0)
    10.0
    >>> def f(x):
    ...    return 9*x**2
    >>> area(f, 0.0, 2.0)
    18.0
    >>> area(lambda x: x, 0.0, 2.0)
    2.0
    """
    return (f(start) + f(end)) / 2 * (end - start)


def pairs(first: int) -> Iterator[tuple[int, str]]:
    """
    >>> found = {}
    >>> for number, text in pairs(2):
    ...     found.setdefault(number, []).append(text)
    >>> found
    {2: ['a'], 3: ['b']}
    >>> 1 / 0
    """
    yield first, "a"
    yield first + 1, "b"


if __name__ == "__main__":
    from doctest import testmod

    print(testmod())
