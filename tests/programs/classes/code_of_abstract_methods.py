"""`super()` runs the code of an abstract method."""
import sys
from abc import ABC, abstractmethod
from typing import Protocol


class Plugin(ABC):
    def __init__(self) -> None:
        self.log: list[str] = []

    @abstractmethod
    def start(self, level: int = 3) -> int:
        """Starts it."""
        self.log.append(f"base {level}")
        return level * 2

    @abstractmethod
    def close(self) -> None: ...

    @abstractmethod
    def check(self) -> int:
        raise NotImplementedError("check it")

    @property
    @abstractmethod
    def title(self) -> str:
        return "plugin"

    @classmethod
    @abstractmethod
    def make(cls) -> str:
        return cls.__name__


class Loud(Plugin):
    def start(self, level: int = 5) -> int:
        self.log.append("loud")
        return super().start(level) + super().start()

    def close(self) -> None:
        super().close()
        self.log.append("closed")

    def check(self) -> int:
        try:
            return super().check()
        except NotImplementedError as error:
            self.log.append(str(error))
            return -1

    @property
    def title(self) -> str:
        return "loud " + super().title

    @classmethod
    def make(cls) -> str:
        return "made " + super().make()


class Closes(Protocol):
    def close(self) -> None: ...


class Door(Closes):
    def close(self) -> None:
        super().close()
        print("door")


loud = Loud()
print(loud.start(len(sys.argv)), loud.check(), loud.title, Loud.make(), Plugin.start(loud, 9))
loud.close()
print(loud.log)
Door().close()
