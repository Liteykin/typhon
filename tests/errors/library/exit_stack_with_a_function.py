from contextlib import ExitStack


def leave(kind: type[BaseException] | None, error: BaseException | None, trace: object) -> bool:
    return True


with ExitStack() as stack:
    stack.push(leave)
