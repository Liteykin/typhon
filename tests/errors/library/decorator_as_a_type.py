from contextlib import ContextDecorator


def use(what: ContextDecorator) -> None:
    print("used")


print(isinstance(3, ContextDecorator))
