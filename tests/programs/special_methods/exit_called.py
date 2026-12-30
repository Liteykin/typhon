"""An `__exit__` that the program calls itself."""


class Guard:
    def __enter__(self) -> str:
        return "guard"

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> bool:
        print("exit", kind is None, error)
        return isinstance(error, ValueError)


def manual(text: str) -> str:
    guard = Guard()
    print(guard.__enter__())
    try:
        number = int(text)
    except ValueError as error:
        print(guard.__exit__(type(error), error, error.__traceback__))
        return "handled"
    print(guard.__exit__(None, None, None))
    return str(number)


print(manual("x"), manual("12"))
