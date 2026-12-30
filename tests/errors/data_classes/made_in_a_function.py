from dataclasses import make_dataclass


def make() -> None:
    print(make_dataclass("Point", ["x"]))


make()
