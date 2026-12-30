import decimal
import sys
from collections.abc import Callable
from decimal import Context, Decimal
from random import Random

numbers = Random(int(sys.argv[1]))
ROUNDINGS = [
    decimal.ROUND_UP, decimal.ROUND_DOWN, decimal.ROUND_CEILING, decimal.ROUND_FLOOR, decimal.ROUND_HALF_UP,
    decimal.ROUND_HALF_DOWN, decimal.ROUND_HALF_EVEN, decimal.ROUND_05UP,
]
SPECIAL = ["NaN", "-NaN12", "sNaN", "sNaN345", "Infinity", "-Infinity", "0", "-0", "0E+3", "-0.000", "1", "-1", "10", "1.00"]

type Two = Callable[[Context, Decimal, Decimal], Decimal]
TWO: list[tuple[str, Two]] = [
    ("add", lambda c, a, b: c.add(a, b)), ("subtract", lambda c, a, b: c.subtract(a, b)),
    ("multiply", lambda c, a, b: c.multiply(a, b)), ("divide", lambda c, a, b: c.divide(a, b)),
    ("divide_int", lambda c, a, b: c.divide_int(a, b)), ("remainder", lambda c, a, b: c.remainder(a, b)),
    ("remainder_near", lambda c, a, b: c.remainder_near(a, b)), ("compare", lambda c, a, b: c.compare(a, b)),
    ("compare_signal", lambda c, a, b: c.compare_signal(a, b)), ("compare_total", lambda c, a, b: c.compare_total(a, b)),
    ("compare_total_mag", lambda c, a, b: c.compare_total_mag(a, b)), ("copy_sign", lambda c, a, b: c.copy_sign(a, b)),
    ("max", lambda c, a, b: c.max(a, b)), ("min", lambda c, a, b: c.min(a, b)),
    ("max_mag", lambda c, a, b: c.max_mag(a, b)), ("min_mag", lambda c, a, b: c.min_mag(a, b)),
    ("next_toward", lambda c, a, b: c.next_toward(a, b)), ("quantize", lambda c, a, b: c.quantize(a, b)),
    ("logical_and", lambda c, a, b: c.logical_and(a, b)), ("logical_or", lambda c, a, b: c.logical_or(a, b)),
    ("logical_xor", lambda c, a, b: c.logical_xor(a, b)), ("divmod", lambda c, a, b: c.divmod(a, b)[1]),
    ("fma", lambda c, a, b: c.fma(a, b, a)), ("power", lambda c, a, b: c.power(a, b)),
]
type One = Callable[[Context, Decimal], Decimal]
ONE: list[tuple[str, One]] = [
    ("abs", lambda c, a: c.abs(a)), ("minus", lambda c, a: c.minus(a)), ("plus", lambda c, a: c.plus(a)),
    ("create", lambda c, a: c.create_decimal(a)), ("normalize", lambda c, a: c.normalize(a)),
    ("next_minus", lambda c, a: c.next_minus(a)), ("next_plus", lambda c, a: c.next_plus(a)),
    ("to_integral_exact", lambda c, a: c.to_integral_exact(a)), ("to_integral_value", lambda c, a: c.to_integral_value(a)),
    ("logb", lambda c, a: c.logb(a)), ("sqrt", lambda c, a: c.sqrt(a)), ("exp", lambda c, a: c.exp(a)),
    ("ln", lambda c, a: c.ln(a)), ("log10", lambda c, a: c.log10(a)), ("invert", lambda c, a: c.logical_invert(a)),
    ("scaleb", lambda c, a: c.scaleb(a, numbers.randrange(-5, 6))), ("shift", lambda c, a: c.shift(a, numbers.randrange(-5, 6))),
    ("rotate", lambda c, a: c.rotate(a, numbers.randrange(-5, 6))),
]


def number() -> str:
    if numbers.random() < 0.12:
        return numbers.choice(SPECIAL)
    size = numbers.choice([1, 2, 3, 5, 9, 12, 28, 40])
    digits = "".join([numbers.choice("0123456789" if numbers.random() < 0.7 else "0509") for _ in range(size)])
    if numbers.random() < 0.05:
        digits = "".join([numbers.choice("01") for _ in range(size)])
    place = numbers.randrange(size + 1)
    text = digits[:place] + "." + digits[place:] if numbers.random() < 0.6 else digits
    if numbers.random() < 0.4:
        text += f"{numbers.choice('eE')}{numbers.randrange(-30, 30)}"
    return numbers.choice(["", "", "-", "+"]) + text


for _ in range(250):
    limit = numbers.choice([6, 12, 40, 999])
    context = Context(
        numbers.choice([1, 2, 3, 5, 9, 16, 28, 50]), numbers.choice(ROUNDINGS), -limit, limit,
        numbers.randrange(2), numbers.randrange(2), [], [],
    )
    a, b = Decimal(number()), Decimal(number())
    if numbers.random() < 0.1:
        a, b = [Decimal("".join([numbers.choice("01") for _ in range(numbers.randrange(1, 12))])) for _ in range(2)]
    for name, two in TWO:
        # The other library's powers with such numbers take very long, or need more memory than there is.
        if name == "power" and (b.adjusted() > 4 or abs(a.adjusted()) > 60):
            continue
        context.clear_flags()
        print(name, a, b, two(context, a, b), context)
    for name, one in ONE:
        context.clear_flags()
        print(name, a, one(context, a), context)
    print(a.as_tuple(), a.adjusted(), a.number_class(context), a.is_normal(context), a.same_quantum(b), a.to_eng_string(context))
    if a.is_finite() and b.is_finite():
        print(a < b, a <= b, a > b, a >= b, a == b, hash(a), int(a), a.as_integer_ratio(), round(a), float(a))
        try:
            print(round(a, 2))
        except decimal.InvalidOperation as error:
            print("round", a, error)
    for _ in range(4):
        spec = numbers.choice(["", "<", "*>", "x^", "0="]) + numbers.choice(["", "+", " ", "-"])
        spec += numbers.choice(["", "0"]) + numbers.choice(["", "7", "14"]) + numbers.choice(["", ",", "_"])
        spec += numbers.choice(["", ".0", ".1", ".3", ".9"]) + numbers.choice(["", "e", "E", "f", "F", "g", "G", "%"])
        with decimal.localcontext(context):
            try:
                print(repr(spec), a, repr(format(a, spec)))
            except ValueError as error:
                print(repr(spec), a, error)
