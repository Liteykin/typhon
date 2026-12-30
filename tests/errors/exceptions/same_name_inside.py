"""An `except` in another one with the same name for its exception, which Python then forgets."""


def after(text: str) -> None:
    try:
        print(int(text))
    except ValueError as error:
        try:
            print(open(text).read())
        except OSError as error:
            print(error)
        print(error)


def next_round(text: str) -> None:
    try:
        print(int(text))
    except ValueError as error:
        for name in ["a", "b"]:
            print(name, error)
            try:
                print(open(name).read())
            except OSError as error:
                print(error)


def later(text: str) -> None:
    try:
        print(int(text))
    except ValueError as error:
        show = lambda: str(error)
        try:
            print(open(text).read())
        except* OSError as error:
            print(error)
        print(show())


def right(text: str) -> None:
    try:
        print(int(text))
    except ValueError as error:
        print(error)
        try:
            print(open(text).read())
        except OSError as error:
            print(error)
    except KeyError as error:
        print(error)


after("one")
next_round("two")
later("three")
right("four")
