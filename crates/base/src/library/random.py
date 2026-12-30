# The numbers that Python gives for the same seed: the Mersenne Twister of Matsumoto and
# Nishimura, with 53 bits for each float.
from math import acos, exp, floor, inf, lgamma, log, log2, pi, sqrt
from typing import Iterable, Sequence, final

def DigestSha512(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestStart(kind: int, to: bytearray, parameters: bytes) -> None: ...
def FloatRoot(x: float) -> float: ...
def IntBits(x: int) -> int: ...
def MathCos(x: float) -> float: ...
def MathLog(x: float) -> float: ...
def MathSin(x: float) -> float: ...
def OsRandom() -> int: ...
def RefuseValue(allowed: bool, text: str) -> None: ...
def RefuseZero(allowed: bool, text: str) -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

def _sums[N: (int, float)](numbers: Iterable[N]) -> list[N]:
    sums: list[N] = []
    for number in numbers:
        sums.append(sums[-1] + number if sums else number)
    return sums

# The first place with something larger, where the numbers go up.
def _after[N: (int, float), M: (int, float)](sums: list[N], number: M) -> int:
    low = 0
    high = len(sums)
    while low < high:
        middle = (low + high) // 2
        if number < sums[middle]:
            high = middle
        else:
            low = middle + 1
    return low

# The number that stands for something else as the seed.
def _seed_number(a: int, version: int) -> int:
    return a

def _seed_number(a: float, version: int) -> int:
    return hash(a) & 0xFFFF_FFFF_FFFF_FFFF

def _seed_number(a: str, version: int) -> int:
    return _seed_of_bytes(a.encode(), [ord(c) for c in a] if version == 1 else [], version)

def _seed_number(a: bytes, version: int) -> int:
    return _seed_of_bytes(a, list(a) if version == 1 else [], version)

def _seed_number(a: bytearray, version: int) -> int:
    if version != 2:
        raise TypeError("unhashable type: 'bytearray'")
    return _seed_of_bytes(bytes(a), [], version)

# Version 1 is that of old programs.
def _seed_of_bytes(a: bytes, codes: list[int], version: int) -> int:
    RefuseLater(1 <= version <= 2, "a text as the seed with another `version` is not supported yet")
    if version == 1:
        x = codes[0] << 7 if codes else 0
        for code in codes:
            x = ((1000003 * x) ^ code) & 0xFFFF_FFFF_FFFF_FFFF
        return x ^ len(codes)
    state = bytearray(208)
    # The 5 is SHA-512.
    DigestStart(5, state, b"")
    digest = bytearray(64)
    DigestSha512(5, state, a, digest)
    return int.from_bytes(a + digest)

def _any_seed() -> int:
    return OsRandom() & 0xFFFF_FFFF_FFFF_FFFF

def _first_words(seed: int) -> list[int]:
    # The seed in pieces of 32 bits, of which the lowest is the first.
    rest = abs(seed)
    key = [rest & 0xFFFF_FFFF]
    rest >>= 32
    while rest > 0:
        key.append(rest & 0xFFFF_FFFF)
        rest >>= 32
    words = [0] * 624
    word = 19650218
    words[0] = word
    for i in range(1, 624):
        word = (1812433253 * (word ^ (word >> 30)) + i) & 0xFFFF_FFFF
        words[i] = word
    at = 1
    word = words[0]
    for step in range(max(624, len(key))):
        place = step % len(key)
        word = ((words[at] ^ ((word ^ (word >> 30)) * 1664525)) + key[place] + place) & 0xFFFF_FFFF
        words[at] = word
        at += 1
        if at == 624:
            words[0] = word
            at = 1
    for _ in range(623):
        word = ((words[at] ^ ((word ^ (word >> 30)) * 1566083941)) - at) & 0xFFFF_FFFF
        words[at] = word
        at += 1
        if at == 624:
            words[0] = word
            at = 1
    words[0] = 0x8000_0000
    return words

class Random:
    def __init__(self, x: int | None = None) -> None:
        self._start(_any_seed() if x is None else x)

    def __init__(self, x: float) -> None:
        self._start(_seed_number(x, 2))

    def __init__(self, x: str) -> None:
        self._start(_seed_number(x, 2))

    def __init__(self, x: bytes) -> None:
        self._start(_seed_number(x, 2))

    def __init__(self, x: bytearray) -> None:
        self._start(_seed_number(x, 2))

    def _copy(self) -> "Random":
        new = Random(0)
        new._words = self._words[:]
        new._next = self._next
        new._gauss = self._gauss
        return new

    def seed[A: (int, bool, float, str, bytes, bytearray) = int](self, a: A | None = None, version: int = 2) -> None:
        self._start(_any_seed() if a is None else _seed_number(a, version))

    def _start(self, seed: int) -> None:
        self._words = _first_words(seed)
        self._next = 624
        self._gauss: float | None = None

    def getstate(self) -> tuple[int, tuple[int, ...], float | None]:
        return (3, (*self._words, self._next), self._gauss)

    def setstate(self, state: tuple[int, tuple[int, ...], float | None]) -> None:
        version, words, gauss = state
        if version not in (2, 3):
            raise ValueError(f"state with version {version} passed to Random.setstate() of version 3")
        self._gauss = gauss
        if version == 2:
            words = tuple([word % 0x1_0000_0000 for word in words])
        if len(words) != 625:
            raise ValueError("state vector is the wrong size")
        if min(words) < 0:
            raise OverflowError("can't convert negative value to unsigned int")
        if words[-1] > 624:
            raise ValueError("invalid state")
        self._words = [word & 0xFFFF_FFFF for word in words[:-1]]
        self._next = words[-1]

    def _renew(self) -> None:
        words = self._words
        for i in range(624):
            both = (words[i] & 0x8000_0000) | (words[(i + 1) % 624] & 0x7FFF_FFFF)
            words[i] = words[(i + 397) % 624] ^ (both >> 1) ^ (0x9908_B0DF if both & 1 else 0)
        self._next = 0

    def _word(self) -> int:
        if self._next == 624:
            self._renew()
        word = self._words[self._next]
        self._next += 1
        word ^= word >> 11
        word ^= (word << 7) & 0x9D2C_5680
        word ^= (word << 15) & 0xEFC6_0000
        return word ^ (word >> 18)

    # Without it, Python takes another way to the whole numbers.
    @final
    def random(self) -> float:
        high = self._word() >> 5
        return (high * 67108864 + (self._word() >> 6)) * (1.0 / 9007199254740992.0)

    def getrandbits(self, k: int) -> int:
        RefuseValue(k >= 0, "Cannot convert negative int")
        return self._bits(k)

    def _bits(self, k: int) -> int:
        bits = 0
        for done in range(0, k, 32):
            word = self._word()
            if k - done < 32:
                word >>= 32 - (k - done)
            bits |= word << done
        return bits

    def randbytes(self, n: int) -> bytes:
        RefuseValue(n >= 0, "Cannot convert negative int")
        result = bytearray()
        for done in range(0, n, 4):
            word = self._word()
            left = n - done
            if left < 4:
                word >>= 32 - 8 * left
            for _ in range(min(left, 4)):
                result.append(word & 255)
                word >>= 8
        return bytes(result)

    def _below(self, n: int) -> int:
        size = IntBits(n)
        found = self._bits(size)
        while found >= n:
            found = self._bits(size)
        return found

    def randrange(self, start: int, stop: int | None = None, step: int = 1) -> int:
        if stop is None:
            if step != 1:
                raise TypeError("Missing a non-None stop argument")
            RefuseValue(start > 0, "empty range for randrange()")
            return self._below(start)
        if step == 1:
            if stop <= start:
                raise ValueError(f"empty range in randrange({start}, {stop})")
            return start + self._below(stop - start)
        RefuseValue(step != 0, "zero step for randrange()")
        count = -((start - stop) // step)
        if count <= 0:
            raise ValueError(f"empty range in randrange({start}, {stop}, {step})")
        return start + step * self._below(count)

    def randint(self, a: int, b: int) -> int:
        if b < a:
            raise ValueError(f"empty range in randint({a}, {b})")
        return a + self._below(b - a + 1)

    def choice[T](self, seq: Sequence[T]) -> T:
        if len(seq) == 0:
            raise IndexError("Cannot choose from an empty sequence")
        return seq[self._below(len(seq))]

    def shuffle[T](self, x: list[T]) -> None:
        for i in range(len(x) - 1, 0, -1):
            j = self._below(i + 1)
            x[i], x[j] = x[j], x[i]

    def sample[T](self, population: Sequence[T], k: int, *, counts: Iterable[int] | None = None) -> list[T]:
        if counts is None:
            return [population[place] for place in self._places(len(population), k)]
        ends = _sums(counts)
        if len(ends) != len(population):
            raise ValueError("The number of counts does not match the population")
        total = ends[-1] if ends else 0
        if total < 0:
            raise ValueError("Counts must be non-negative")
        return [population[_after(ends, place)] for place in self._places(total, k)]

    def _places(self, n: int, k: int) -> list[int]:
        if not 0 <= k <= n:
            raise ValueError("Sample larger than population or is negative")
        # Python takes the way that needs less memory there, and each has numbers of its own.
        room = 1
        while k > 5 and room < k * 3:
            room *= 4
        if n <= 21 + (room if k > 5 else 0):
            free = list(range(n))
            places: list[int] = []
            for end in range(n - 1, n - 1 - k, -1):
                place = self._below(end + 1)
                places.append(free[place])
                free[place] = free[end]
            return places
        seen: set[int] = set()
        places = []
        while len(places) < k:
            place = self._below(n)
            if place not in seen:
                seen.add(place)
                places.append(place)
        return places

    def choices[T, W: (int, float) = int](
        self,
        population: Sequence[T],
        weights: Iterable[W] | None = None,
        *,
        cum_weights: Iterable[W] | None = None,
        k: int = 1,
    ) -> list[T]:
        n = len(population)
        if weights is None and cum_weights is None:
            if n == 0 and k > 0:
                self.random()
                raise IndexError("list index out of range")
            return [population[int(self.random() * n)] for _ in range(k)]
        if weights is not None and cum_weights is not None:
            raise TypeError("Cannot specify both weights and cumulative weights")
        ends = _sums(weights) if weights is not None else list(cum_weights or [])
        if len(ends) != n:
            raise ValueError("The number of weights does not match the population")
        total = ends[-1] + 0.0
        if total <= 0.0:
            raise ValueError("Total of weights must be greater than zero")
        if not total < inf:
            raise ValueError("Total of weights must be finite")
        return [population[min(_after(ends, self.random() * total), n - 1)] for _ in range(k)]

    def uniform(self, a: float, b: float) -> float:
        return a + (b - a) * self.random()

    def triangular(self, low: float = 0.0, high: float = 1.0, mode: float | None = None) -> float:
        place = self.random()
        middle = 0.5
        if mode is not None:
            # Python gives back `low` as it is, which can be an int.
            RefuseLater(high != low, "`random.triangular` with two equal limits is not supported yet")
            middle = (mode - low) / (high - low)
        if place > middle:
            return high + (low - high) * sqrt((1.0 - place) * (1.0 - middle))
        return low + (high - low) * sqrt(place * middle)

    def normalvariate(self, mu: float = 0.0, sigma: float = 1.0) -> float:
        while True:
            u = self.random()
            v = 1.0 - self.random()
            z = 1.7155277699214135 * (u - 0.5) / v
            if z * z / 4.0 <= -MathLog(v):
                return mu + z * sigma

    def gauss(self, mu: float = 0.0, sigma: float = 1.0) -> float:
        # They come in pairs.
        z = self._gauss
        self._gauss = None
        if z is None:
            angle = self.random() * (2.0 * pi)
            length = FloatRoot(-2.0 * MathLog(1.0 - self.random()))
            z = MathCos(angle) * length
            self._gauss = MathSin(angle) * length
        return mu + z * sigma

    def lognormvariate(self, mu: float, sigma: float) -> float:
        return exp(self.normalvariate(mu, sigma))

    def expovariate(self, lambd: float = 1.0) -> float:
        size = -MathLog(1.0 - self.random())
        RefuseZero(lambd != 0.0, "division by zero")
        return size / lambd

    def paretovariate(self, alpha: float) -> float:
        size = 1.0 - self.random()
        RefuseZero(alpha != 0.0, "division by zero")
        return size ** (-1.0 / alpha)

    def weibullvariate(self, alpha: float, beta: float) -> float:
        size = -MathLog(1.0 - self.random())
        RefuseZero(beta != 0.0, "division by zero")
        return alpha * size ** (1.0 / beta)

    def vonmisesvariate(self, mu: float, kappa: float) -> float:
        if kappa <= 1e-6:
            return 2.0 * pi * self.random()
        s = 0.5 / kappa
        r = s + sqrt(1.0 + s * s)
        while True:
            z = MathCos(pi * self.random())
            d = z / (r + z)
            place = self.random()
            if place < 1.0 - d * d or place <= (1.0 - d) * exp(d):
                break
        q = 1.0 / r
        f = (q + z) / (1.0 + q * z)
        if self.random() > 0.5:
            return (mu + acos(f)) % (2.0 * pi)
        return (mu - acos(f)) % (2.0 * pi)

    # Cheng's way for an `alpha` above 1, and that of Kennedy and Gentle below it.
    def gammavariate(self, alpha: float, beta: float) -> float:
        if alpha <= 0.0 or beta <= 0.0:
            raise ValueError("gammavariate: alpha and beta must be > 0.0")
        if alpha > 1.0:
            root = sqrt(2.0 * alpha - 1.0)
            low = alpha - 1.3862943611198906
            high = alpha + root
            while True:
                place = self.random()
                if not 1e-7 < place < 0.9999999:
                    continue
                other = 1.0 - self.random()
                v = log(place / (1.0 - place)) / root
                x = alpha * exp(v)
                z = place * place * other
                r = low + high * v - x
                if r + 2.504077396776274 - 4.5 * z >= 0.0 or r >= log(z):
                    return x * beta
        if alpha == 1.0:
            return -MathLog(1.0 - self.random()) * beta
        while True:
            b = (2.718281828459045 + alpha) / 2.718281828459045
            p = b * self.random()
            x = p ** (1.0 / alpha) if p <= 1.0 else -log((b - p) / alpha)
            place = self.random()
            if place <= (x ** (alpha - 1.0) if p > 1.0 else exp(-x)):
                return x * beta

    def betavariate(self, alpha: float, beta: float) -> float:
        y = self.gammavariate(alpha, 1.0)
        if y:
            return y / (y + self.gammavariate(beta, 1.0))
        return 0.0

    def binomialvariate(self, n: int = 1, p: float = 0.5) -> int:
        RefuseValue(n >= 0, "n must be non-negative")
        if p <= 0.0 or p >= 1.0:
            if p == 0.0:
                return 0
            if p == 1.0:
                return n
            raise ValueError("p must be in the range 0.0 <= p <= 1.0")
        if n == 1:
            return int(self.random() < p)
        if p > 0.5:
            return n - self.binomialvariate(n, 1.0 - p)
        return self._few_of(n, p) if n * p < 10.0 else self._many_of(n, p)

    # Devroye's way: how many tries there are between two that work.
    def _few_of(self, n: int, p: float) -> int:
        found = 0
        tries = 0
        c = log2(1.0 - p)
        if not c:
            return 0
        while True:
            place = self.random()
            if place == 0.0:
                continue
            tries += floor(log2(place) / c) + 1
            if tries > n:
                return found
            found += 1

    # Hörmann's way, which rejects some numbers.
    def _many_of(self, n: int, p: float) -> int:
        spread = sqrt(n * p * (1.0 - p))
        b = 1.15 + 2.53 * spread
        a = -0.0873 + 0.0248 * b + 0.01 * p
        c = n * p + 0.5
        while True:
            u = self.random() - 0.5
            us = 0.5 - abs(u)
            if us == 0.0:
                continue
            k = floor((2.0 * a / us + b) * u + c)
            if k < 0 or k > n:
                continue
            v = self.random()
            if us >= 0.07 and v <= 0.92 - 4.2 / b:
                return k
            m = floor((n + 1) * p)
            h = lgamma(m + 1) + lgamma(n - m + 1)
            v *= (2.83 + 5.1 / b) * spread / (a / (us * us) + b)
            if log(v) <= h - lgamma(k + 1) - lgamma(n - k + 1) + (k - m) * log(p / (1.0 - p)):
                return k

class SystemRandom(Random):
    def _start(self, seed: int) -> None:
        self._words = []
        self._next = 0
        self._gauss = None

    def getstate(self) -> tuple[int, tuple[int, ...], float | None]:
        raise NotImplementedError("System entropy source does not have state.")

    def setstate(self, state: tuple[int, tuple[int, ...], float | None]) -> None:
        raise NotImplementedError("System entropy source does not have state.")

    def _word(self) -> int:
        return OsRandom() & 0xFFFF_FFFF

_shared = Random()

def seed[A: (int, bool, float, str, bytes, bytearray) = int](a: A | None = None, version: int = 2) -> None:
    _shared.seed(a, version)

def getstate() -> tuple[int, tuple[int, ...], float | None]:
    return _shared.getstate()

def setstate(state: tuple[int, tuple[int, ...], float | None]) -> None:
    _shared.setstate(state)

def random() -> float:
    return _shared.random()

def getrandbits(k: int) -> int:
    return _shared.getrandbits(k)

def randbytes(n: int) -> bytes:
    return _shared.randbytes(n)

def randrange(start: int, stop: int | None = None, step: int = 1) -> int:
    return _shared.randrange(start, stop, step)

def randint(a: int, b: int) -> int:
    return _shared.randint(a, b)

def choice[T](seq: Sequence[T]) -> T:
    return _shared.choice(seq)

def shuffle[T](x: list[T]) -> None:
    _shared.shuffle(x)

def sample[T](population: Sequence[T], k: int, *, counts: Iterable[int] | None = None) -> list[T]:
    return _shared.sample(population, k, counts=counts)

def choices[T, W: (int, float) = int](
    population: Sequence[T],
    weights: Iterable[W] | None = None,
    *,
    cum_weights: Iterable[W] | None = None,
    k: int = 1,
) -> list[T]:
    return _shared.choices(population, weights, cum_weights=cum_weights, k=k)

def uniform(a: float, b: float) -> float:
    return _shared.uniform(a, b)

def triangular(low: float = 0.0, high: float = 1.0, mode: float | None = None) -> float:
    return _shared.triangular(low, high, mode)

def normalvariate(mu: float = 0.0, sigma: float = 1.0) -> float:
    return _shared.normalvariate(mu, sigma)

def gauss(mu: float = 0.0, sigma: float = 1.0) -> float:
    return _shared.gauss(mu, sigma)

def lognormvariate(mu: float, sigma: float) -> float:
    return _shared.lognormvariate(mu, sigma)

def expovariate(lambd: float = 1.0) -> float:
    return _shared.expovariate(lambd)

def paretovariate(alpha: float) -> float:
    return _shared.paretovariate(alpha)

def weibullvariate(alpha: float, beta: float) -> float:
    return _shared.weibullvariate(alpha, beta)

def vonmisesvariate(mu: float, kappa: float) -> float:
    return _shared.vonmisesvariate(mu, kappa)

def gammavariate(alpha: float, beta: float) -> float:
    return _shared.gammavariate(alpha, beta)

def betavariate(alpha: float, beta: float) -> float:
    return _shared.betavariate(alpha, beta)

def binomialvariate(n: int = 1, p: float = 0.5) -> int:
    return _shared.binomialvariate(n, p)
