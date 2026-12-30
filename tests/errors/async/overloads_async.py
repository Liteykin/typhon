from collections.abc import Coroutine
from typing import Any, overload


@overload
def answer(x: int) -> Coroutine[Any, Any, int]: ...
@overload
async def answer(x: str) -> str: ...
async def answer(x: int | str) -> int | str:
    return x
