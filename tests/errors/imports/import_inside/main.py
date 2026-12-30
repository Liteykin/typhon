"""Files whose statements would run too early, and one name for two imports."""

import time

from first import f


def g() -> str:
    return f()


def now() -> float:
    return time.time()


def loud() -> None:
    import loud


from second import f
from time import time

if __name__ == "__main__":
    import second as time

print(g(), f(), now())
