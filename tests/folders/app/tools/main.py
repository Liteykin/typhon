"""With `tests/folders` and two folders in it in `PYTHONPATH`, all of these are there. `maths` is in
two of them, and neither has an `__init__.py`.
"""

import maths.more
import kinds.one
from extra import size
from maths.primes import is_prime

print(is_prime(7), maths.more.twice(4), kinds.one.NAME, size())
