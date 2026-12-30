"""An `except*` can't be left early, and it needs classes of single exceptions."""


def leaves(texts: list[str]) -> int:
    for text in texts:
        try:
            print(int(text))
        except* ValueError:
            continue
    return 0


def returns() -> int:
    try:
        return int("1")
    except* ValueError:
        return 0


def catches_all() -> None:
    try:
        print(1)
    except*:
        print(2)


def catches_groups() -> None:
    try:
        print(1)
    except* (ValueError, ExceptionGroup):
        print(2)


def mixes() -> None:
    try:
        print(1)
    except* ValueError:
        print(2)
    except TypeError:
        print(3)


def mixes_too() -> None:
    try:
        print(1)
    except ValueError:
        print(2)
    except* TypeError:
        print(3)
