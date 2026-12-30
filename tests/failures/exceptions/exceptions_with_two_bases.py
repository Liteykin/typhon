"""Exceptions with two classes above them, and which `except` catches them."""


class AppError(Exception):
    def __init__(self, message: str, code: int) -> None:
        super().__init__(message)
        self.code = code


class ConfigError(AppError, ValueError):
    pass


class MissingError(KeyError, AppError):
    pass


class Third(ConfigError):
    pass


class Quiet(ValueError, KeyError):
    pass


def go(n: int) -> None:
    if n == 0:
        raise ConfigError("config", 4)
    if n == 1:
        raise Third("third", 5)
    if n == 2:
        raise Quiet("quiet")
    if n == 3:
        raise MissingError("missing", 7)
    raise ValueError("plain")


for n in range(5):
    try:
        go(n)
    except KeyError as e:
        print("key", type(e).__name__, e, repr(e))
    except ValueError as e:
        print("value", type(e).__name__, e, isinstance(e, AppError))
        if isinstance(e, AppError):
            print(e.code)
    except AppError as e:
        print("app", e, e.code)
for n in range(5):
    try:
        go(n)
    except AppError as e:
        print("app", e, e.code)
    except (KeyError, ValueError) as e:
        print("other", e)
go(1)
