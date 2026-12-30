import copy
import decimal
import math
import sys
from dataclasses import dataclass
from decimal import (
    ROUND_HALF_UP, ROUND_UP, Context, Decimal, DivisionByZero, Inexact, InvalidOperation, getcontext, localcontext, setcontext
)

is_quiet = len(sys.argv) > 1


@dataclass(frozen=True)
class Item:
    name: str
    price: Decimal
    count: int = 1

    def total(self) -> Decimal:
        return self.price * self.count


CENT = Decimal("0.01")
items = [Item("pen", Decimal("1.25"), 3), Item("ink", Decimal("7.995")), Item("paper", Decimal("0.0125"), 500)]
total = sum((item.total() for item in items), Decimal(0))
tax = (total * Decimal("0.19")).quantize(CENT, rounding=ROUND_HALF_UP)
print(total, tax, (total + tax).quantize(CENT), items[0])
for item in sorted(items, key=lambda item: item.price):
    print(f"{item.name:<8}{item.total():>10.2f} {item.price!r} {item.price:e}")

# Numbers from everything that there is.
print(Decimal(), Decimal(7), Decimal(-7), Decimal(0.1), Decimal("  1_000.50 "), Decimal((1, (3, 1, 4), -2)), Decimal(True))
print(Decimal("1E+5"), Decimal("1E-9"), Decimal("0.000001"), Decimal("0E-7"), Decimal("nan"), Decimal("-inf"), Decimal("١.٥"))
print(Decimal.from_float(0.5), Decimal(str(0.1)), Decimal(Decimal("2.50")), Decimal((0, (1, 2), "F")), Decimal("sNaN5"))
print(repr(Decimal("1.10")), str(Decimal("1.10")), Decimal("123456E+3").to_eng_string(), Decimal("1.10").as_tuple())

a, b = Decimal("10.50"), Decimal("3")
print(a + b, a - b, a * b, a / b, a // b, a % b, a ** 2, -a, +a, abs(-a), divmod(a, b), 2 + a, 2 - a, 2 * a, 2 / a, 100 // a, 100 % a, 2 ** b)
print(-a // b, -a % b, a.sqrt(), b.ln(), b.exp(), b.log10(), a ** Decimal("-1.5"), a.fma(2, 3), a.remainder_near(b))
print(a == 10.5, a == Decimal("10.5"), a > b, a < 11, a >= 10.5, a != b, b == 3, {b: "three"}[Decimal("3.00")], hash(b) == hash(3))
print(int(a), float(a), bool(a), bool(Decimal(0)), round(a), round(a, 1), math.floor(a), math.ceil(a), math.trunc(-a), math.sqrt(float(b)))
print(max(a, b), min(a, b), a.max(b), a.compare(b), a.adjusted(), a.normalize(), Decimal("1200").normalize(), a.is_signed(), a.as_integer_ratio())
print(a.to_integral_value(), a.scaleb(2), a.shift(1), a.next_plus(), a.next_minus(), a.copy_sign(Decimal(-1)), a.number_class(), a.logb())
print(copy.copy(a), copy.deepcopy([a]), a.real, a.imag, a.conjugate(), isinstance(a, Decimal), type(a).__name__)

for spec in ("", ".1f", "12.3f", "<12", "^12", "*>12", "012.2f", ",", ",.2f", "_.1f", "+", " ", ".3", "e", ".2E", "%", ".1%", "g", "z.0f"):
    print(repr(spec), [format(value, spec) for value in (a, Decimal("-1234567.891"), Decimal("1E+3"), Decimal(0), Decimal("NaN"))])
print("%s %r %.3f" % (a, a, a), f"{a}|{a!r}|{a!s:>8}")

# Contexts.
print(getcontext())
with localcontext() as context:
    context.prec = 5
    context.rounding = ROUND_UP
    print(Decimal(1) / 3, context.flags[Inexact], getcontext().prec)
with localcontext(prec=3, rounding=ROUND_HALF_UP):
    print(Decimal("2.345") + 0, +Decimal("1234567"))
print(Decimal(1) / 3, getcontext().flags[Inexact])
getcontext().clear_flags()
wide = Context(prec=60, traps=[InvalidOperation])
print(wide.divide(Decimal(2), 7), wide.sqrt(2), wide.create_decimal("1.5"), wide.power(2, 100), wide.divide(1, 0), wide)
print(decimal.BasicContext, decimal.ExtendedContext, decimal.IEEEContext(64), sep="\n")
outer = getcontext().copy()
setcontext(Context(prec=4))
print(Decimal(22) / 7, Decimal("9.99999") * 1)
setcontext(outer)
getcontext().traps[Inexact] = True
try:
    print(Decimal(1) / 3)
except Inexact as error:
    print("inexact", error)
getcontext().traps[Inexact] = False
getcontext().clear_flags()
print(getcontext().flags, len(getcontext().traps), [signal.__name__ for signal in getcontext().traps])


def show(what: str) -> None:
    try:
        match what:
            case "zero":
                print(a / 0)
            case "both":
                print(Decimal(0) / 0)
            case "modulo":
                print(a % 0)
            case "text":
                print(Decimal("12,5"))
            case "infinity":
                print(Decimal("inf") - Decimal("inf"))
            case "large":
                print(Decimal("9E+999999") * 10)
            case "places":
                print(a.quantize(Decimal("1E-40")))
            case "order":
                print(Decimal("nan") < a)
            case "root":
                print((-a).sqrt())
            case "int":
                print(int(Decimal("nan")))
            case "ratio":
                print(Decimal("inf").as_integer_ratio())
            case "digits":
                print(Decimal((0, (1, 22), 0)))
            case "format":
                print(f"{a:.2x}")
            case "precision":
                getcontext().prec = 0
            case "rounding":
                print(a.quantize(CENT, "ROUND_HALF"))
    except (InvalidOperation, DivisionByZero, decimal.Overflow) as error:
        print(what, type(error).__name__, error, repr(error), isinstance(error, ArithmeticError), isinstance(error, ZeroDivisionError))
    except (ValueError, OverflowError, TypeError) as error:
        print(what, type(error).__name__, error)


for what in "zero both modulo text infinity large places order root int ratio digits format precision rounding".split():
    show(what)
print(Decimal("nan") == Decimal("nan"), Decimal("nan") != a, Decimal("nan").is_nan(), Decimal("-0") == 0, Decimal("-0"))


# Pi, with as many digits as one likes.
def pi(digits: int) -> Decimal:
    with localcontext(prec=digits + 2):
        last, term, result, n, step, d, more = Decimal(0), Decimal(3), Decimal(3), 1, 0, 0, 24
        while result != last:
            last = result
            n, step = n + step, step + 8
            d, more = d + more, more + 32
            term = term * n / d
            result += term
    with localcontext(prec=digits):
        return +result


print(pi(28), pi(100), sep="\n")
if is_quiet:
    print(Decimal(2) ** Decimal("0.5"))
