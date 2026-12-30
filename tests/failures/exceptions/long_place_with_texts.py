"""A call over several lines, some of which start with other spaces or with none."""


def fail(text: str, number: int) -> int:
    if number:
        raise ValueError(text)
    return number


def first() -> int:
    return fail("""one
　two""", 1 + fail(
        """   three

	    four""",
        0,
    )) + 1


def main() -> int:
    if True:
        return first() + fail(
            "five",

            0,
        )


print(main())
