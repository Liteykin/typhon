"""`except*` with a class of another class and with one of a module."""

import json


class Reader:
    class Broken(Exception):
        pass


def read(kind: int) -> None:
    try:
        if kind == 0:
            raise ExceptionGroup("a", [Reader.Broken("b")])
        json.loads("{")
    except* Reader.Broken as group:
        print(group.exceptions)
    except* json.JSONDecodeError as group:
        print(len(group.exceptions))


read(0)
read(1)
