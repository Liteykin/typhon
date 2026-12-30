"""Functions and variables where only a class can be."""


def make() -> None: ...


size = 1


class One(size): ...


class Two(make): ...


class Three(len): ...
