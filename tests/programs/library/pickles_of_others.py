"""Pickles that another program wrote, with objects of classes that nothing here makes."""
import pickle
from dataclasses import dataclass


class Base:
    def name(self) -> str:
        return "base"


@dataclass
class Point(Base):
    x: int
    tags: frozenset[str]

    def name(self) -> str:
        return "point " + str(self.x)


def show(thing: Base) -> None:
    print(thing.name(), isinstance(thing, Point), type(thing).__name__)


ONE = (
    b"\x80\x04\x951\x00\x00\x00\x00\x00\x00\x00\x8c\x08__main__\x94\x8c\x05"
    b"Point\x94\x93\x94)\x81\x94}\x94(\x8c\x01x\x94K\x03\x8c\x04ta"
    b"gs\x94(\x8c\x01a\x94\x91\x94ub."
)
SEVERAL = (
    b"\x80\x04\x950\x00\x00\x00\x00\x00\x00\x00]\x94\x8c\x08__main__\x94"
    b"\x8c\x05Point\x94\x93\x94)\x81\x94}\x94(\x8c\x01x\x94K\x04\x8c\x04"
    b"tags\x94(\x91\x94uba."
)
one: Point = pickle.loads(ONE)
print(one, one.name(), one.x, one.tags)
show(one)
several: list[Point] = pickle.loads(SEVERAL)
print(several)
show(several[0])
