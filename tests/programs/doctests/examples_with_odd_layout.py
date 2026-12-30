"""Examples with tabs, comments, empty lines, continued texts and options that are switched off again."""

import doctest


def spread(words: list[str]) -> None:
    """Prints each word.

	>>> spread(["a"])
	a
    >>> # nothing but a comment
    >>> spread(["b",
    ...
    ...         "c"])
    b
    c
    >>> text = "one \
    ...    two"
    >>> print('''first
    ...   second''')
    first
      second
    >>> print("1   2")  # doctest: +NORMALIZE_WHITESPACE, -ELLIPSIS
    1 2
    >>> print("\\t|")
    	|
    """
    for word in words:
        print(word)


class Named:
    @property
    def name(self) -> str:
        """
        >>> Named().name
        'a'
        """
        return "a"

    @name.setter
    def name(self, value: str) -> None:
        """This one isn't looked at: 1 >>> 2"""


async def later() -> int:
    """
    >>> later.__name__
    'later'
    """
    return 1


print(doctest.testmod())
