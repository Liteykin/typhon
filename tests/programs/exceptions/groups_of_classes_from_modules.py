"""`except*` with classes that are attributes of a module."""

import asyncio

try:
    raise ExceptionGroup("several", [ValueError("wrong")])
except* asyncio.TimeoutError:
    print("late")
except* (ValueError, asyncio.CancelledError) as group:
    print(group.exceptions)
