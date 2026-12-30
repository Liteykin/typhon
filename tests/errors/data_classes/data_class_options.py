"""Wrong orders of fields, and wrong arguments for `field`, `replace` and `__init__`."""

from dataclasses import dataclass, field, replace


@dataclass
class A:
    x: int = field(init=False)
    y: int = 0


@dataclass(kw_only=True)
class B:
    a: int
    b: str = "b"


@dataclass
class C:
    x: int = 1
    y: int = 1
    z: int = field(default=1, init=False)


@dataclass(order=True)
class D:
    key: int
    note: str = field(compare=False)


@dataclass
class E:
    a: int = field(init=False, default=2)
    b: int = field(default=1)


B(1)
B(b="x")
B(a="x")
D(1, "a") < D("b", "c")
D(1)
replace(D(1, "a"), kee=2)
print(D(1, "a") < 3)
{D(1, "a"): 2}
