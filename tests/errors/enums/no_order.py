"""An enum whose bases have no consistent method resolution order."""

from enum import Enum


class A(Enum):
    pass


class B(A):
    pass


class C(A, B):
    X = 1
