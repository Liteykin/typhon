"""Groups with everything that can be in them."""
import sys

n = len(sys.argv)


class R(Exception):
    def __repr__(self) -> str:
        print("repr")
        return "R()"


errors: list[Exception] = [R()]
e = ExceptionGroup("a", errors)
print("made")
errors.append(R())
print(repr(e))


class M(ExceptionGroup):
    pass


m = M("x", (R(),))
print(repr(m), str(m))
b = BaseExceptionGroup("b", [ValueError(n)])
print(type(b), repr(b))
c = BaseExceptionGroup("b", [ValueError(1), KeyboardInterrupt()])
print(type(c), repr(c), c, c.split(ValueError), c.derive([ValueError()]))


class N(BaseExceptionGroup, ValueError):
    pass


try:
    N("b", [KeyboardInterrupt()])
except TypeError as x:
    print(x)
print(m.subgroup(R) is m, m.split(R), m.split(ValueError))


class K(ExceptionGroup):
    def derive(self, excs: list[Exception]) -> "K":
        return K(self.message, excs)


k = K("k", [ValueError(1), TypeError(2)])
print(k.split(ValueError))
part = k.split(ValueError)[0]
if part is not None:
    print(repr(part), type(part))


class P(BaseExceptionGroup):
    pass


print(repr(P("p", [ValueError()])), issubclass(P, Exception), P("p", [ValueError()]).split(ValueError))
q = P("p", [ValueError(), SystemExit(3)])
print(q.split(ValueError), q.split(SystemExit), q.split(lambda e: isinstance(e, (P, ValueError))))
print(q.split(lambda e: isinstance(e, ValueError)))
print(k.split(lambda e: isinstance(e, ValueError)))
