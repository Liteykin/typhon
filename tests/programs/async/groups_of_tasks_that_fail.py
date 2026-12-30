"""A `TaskGroup` cancels the other tasks if one of them fails, and raises all exceptions as a group."""

import asyncio


class Broken(Exception):
    def __init__(self, part: int) -> None:
        super().__init__(f"part {part} is broken")
        self.part = part


async def work(name: str, rounds: int, fails: bool = False) -> int:
    try:
        for _ in range(rounds):
            await asyncio.sleep(0)
        if fails:
            raise Broken(rounds)
        return rounds
    except asyncio.CancelledError:
        print(f"  {name} was cancelled")
        raise
    finally:
        print(f"  {name} ends")


async def one_fails() -> None:
    try:
        async with asyncio.TaskGroup() as group:
            first = group.create_task(work("first", 2))
            group.create_task(work("second", 4, fails=True))
            group.create_task(work("third", 9))
    except* Broken as problems:
        print("one fails:", problems, [repr(problem) for problem in problems.exceptions])
    print(first.result(), first.cancelled())


async def all_fail() -> None:
    try:
        async with asyncio.TaskGroup() as group:
            for rounds in (1, 1, 1):
                group.create_task(work(f"task {rounds}", rounds, fails=True))
    except ExceptionGroup as problems:
        print("all fail:", problems.message, len(problems.exceptions))
        print([problem.part for problem in problems.exceptions if isinstance(problem, Broken)])


async def block_fails(value: str) -> None:
    try:
        async with asyncio.TaskGroup() as group:
            group.create_task(work("waiting", 5))
            await asyncio.sleep(0)
            print(int(value))
    except* ValueError as problems:
        print("the block fails:", problems.exceptions)
    except* Broken:
        print("not this one")


async def both_fail() -> None:
    try:
        async with asyncio.TaskGroup() as group:
            group.create_task(work("failing", 0, fails=True))
            try:
                await asyncio.sleep(1)
            except asyncio.CancelledError:
                raise LookupError("while it was cancelled")
    except* LookupError as problems:
        print("both fail, first:", problems.exceptions)
    except* Broken as problems:
        print("both fail, second:", [str(problem) for problem in problems.exceptions])


async def inside(depth: int) -> None:
    async with asyncio.TaskGroup() as group:
        if depth == 0:
            group.create_task(work("innermost", 1, fails=True))
        else:
            group.create_task(inside(depth - 1))
            group.create_task(work(f"beside {depth}", 20))


def shown(problem: Exception, depth: int = 0) -> None:
    print("  " * depth + type(problem).__name__, problem)
    if isinstance(problem, ExceptionGroup):
        for part in problem.exceptions:
            shown(part, depth + 1)


async def cancelled_from_outside() -> None:
    async def whole() -> None:
        async with asyncio.TaskGroup() as group:
            group.create_task(work("long", 50))

    task = asyncio.create_task(whole())
    await asyncio.sleep(0)
    await asyncio.sleep(0)
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        print("cancelled from outside", task.cancelled())


async def goes_on_afterwards() -> int:
    total = 0
    for rounds in range(4):
        try:
            async with asyncio.TaskGroup() as group:
                tasks = [group.create_task(work(f"round {rounds}", n, fails=rounds == 2)) for n in range(rounds)]
            total += sum(task.result() for task in tasks)
        except* Broken as problems:
            total += 100 * len(problems.exceptions)
    return total


async def main() -> None:
    await one_fails()
    await all_fail()
    await block_fails("12")
    await block_fails("twelve")
    await both_fail()
    try:
        await inside(2)
    except ExceptionGroup as problems:
        shown(problems)
    await cancelled_from_outside()
    print(await goes_on_afterwards())


asyncio.run(main())
