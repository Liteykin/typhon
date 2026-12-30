"""`except*` for everything that isn't an `Exception`."""
import asyncio
import sys


class Stop(BaseException):
    pass


class Bad(ValueError):
    pass


def run(kind: str) -> None:
    if kind == "exit":
        raise SystemExit(4)
    if kind == "stop":
        raise Stop("now")
    if kind == "bad":
        raise Bad("b")
    if kind == "group":
        raise BaseExceptionGroup("g", [Stop(1), Bad(2), BaseExceptionGroup("in", [KeyboardInterrupt(), KeyError(3)])])
    if kind == "errors":
        raise ExceptionGroup("e", [KeyError(4), Bad(5)])


for kind in ["exit", "stop", "bad", "group", "errors", "none"]:
    print("--", kind)
    try:
        try:
            run(kind)
            print("nothing")
        except* Bad as bad:
            print("bad", type(bad).__name__, repr(bad), bad.exceptions)
        except* (Stop, KeyboardInterrupt) as stop:
            print("stop", type(stop).__name__, repr(stop))
            for one in stop.exceptions:
                print(type(one).__name__)
        except* SystemExit:
            print("exit")
            if kind == "exit":
                raise
    except BaseException as rest:
        print("rest", type(rest).__name__, repr(rest), isinstance(rest, Exception))

try:
    try:
        raise KeyboardInterrupt
    except* BaseException as all:
        print(repr(all), type(all))
        raise ValueError("other")
except ExceptionGroup as group:
    print(repr(group))
except ValueError as error:
    print(repr(error))


def count(group: BaseExceptionGroup[BaseException]) -> int:
    total = 0
    for error in group.exceptions:
        total += count(error) if isinstance(error, BaseExceptionGroup) else 1
    return total


try:
    run("group")
except BaseExceptionGroup as group:
    print(count(group), len(group.exceptions), group.message, group)


async def fail(kind: str) -> None:
    await asyncio.sleep(0)
    run(kind)


async def main(kinds: list[str]) -> None:
    async with asyncio.TaskGroup() as tasks:
        for kind in kinds:
            tasks.create_task(fail(kind))


for kinds in ["bad", "none"], ["stop", "bad"], ["group"]:
    try:
        asyncio.run(main(kinds))
    except BaseExceptionGroup as group:
        print(repr(group), type(group).__name__)
print(len(sys.argv))
