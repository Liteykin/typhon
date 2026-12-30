"""A class based on `SystemExit` ends the program without a traceback too."""

import sys


class Leave(SystemExit):
    """With more to say."""

    usage = "nothing"

    def __init__(self, message: str = "") -> None:
        SystemExit.__init__(self, (message + "\n" + self.usage).strip())


class Quiet(SystemExit):
    pass


class Quieter(Quiet):
    def __init__(self, status: int) -> None:
        super().__init__(status)
        self.status = status


def main(way: str) -> None:
    try:
        raise Leave("caught")
    except SystemExit as error:
        print(error, error.code, isinstance(error, Leave), repr(error))
    try:
        raise Quiet
    except Leave:
        print("no")
    except Quiet as error:
        print(repr(error), error.code)
    try:
        raise Quieter(7)
    except Quiet as error:
        print(repr(error), error.code)
    Leave.usage = "usage: exit1 WAY"
    if way == "message":
        raise Leave("wrong")
    if way == "number":
        raise Quieter(4)
    if way == "none":
        raise Quiet
    if way == "text":
        raise Quiet("bye")
    raise ValueError(way)


main(sys.argv[1] if len(sys.argv) > 1 else "")
