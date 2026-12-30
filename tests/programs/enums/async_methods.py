"""An enum with an `async` method in its base."""

import asyncio
from enum import Enum


class Base(Enum):
    async def wait(self) -> int:
        await asyncio.sleep(0)
        return len(self.name)


class Color(Base):
    RED = 1
    BLUE = 2


class Other(Base):
    X = "x"


async def main() -> None:
    print(await Color.RED.wait(), await Other.X.wait())


asyncio.run(main())
