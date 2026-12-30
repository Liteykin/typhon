"""`raise` with something that can be an exception or a class of one."""


def fail(kind: type[ValueError] | ValueError) -> None:
    raise kind
