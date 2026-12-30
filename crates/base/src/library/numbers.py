# Which types are numbers, from the most general one to whole numbers.
from builtins.values import complex
from decimal import Decimal
from fractions import Fraction

Integral = int | bool
Rational = int | Fraction
Real = int | float | Fraction
Complex = int | float | Fraction | complex
Number = int | float | Fraction | complex | Decimal
