"""A name or `_` fits everything, so no other pattern can come after it."""


def last(x: int) -> str:
    match x:
        case 1 | 2 | y:
            return "all of them"


def first(x: int) -> str:
    match x:
        case y | 1:
            return "never the second"


def nothing(x: int) -> str:
    match x:
        case _ | 1:
            return "never the second"
