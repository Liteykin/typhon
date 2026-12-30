"""Classes whose `__getattr__` answers for names that aren't there, and functions that it gives."""

from collections.abc import Callable


class Settings:
    size = 5

    def __getattr__(self, name: str) -> int:
        return len(name)


class Remote:
    def __getattr__(self, name: str) -> Callable[[int], str]:
        return lambda count: f"{name} called with {count}"


def connect() -> Remote:
    print("connecting")
    return Remote()


settings = Settings()
settings.size = 6
print(settings.size, Settings.size, settings.other)
remote = Remote()
for number in range(2):
    print(remote.start(number), remote.stop(number + 1))
print(connect().restart(3))
