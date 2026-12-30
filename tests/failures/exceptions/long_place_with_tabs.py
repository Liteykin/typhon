"""A call over several lines, which start with the same spaces, and one of them with a tab as well."""


def fail(text: str, number: int) -> int:
    if number:
        raise ValueError(text)
    return number


def main() -> int:
    if True:
        return 1 + fail(
    	    "one",
    	    1,
        ) + 1


print(main())
