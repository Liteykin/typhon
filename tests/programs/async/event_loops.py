import asyncio
import sys


async def fails(text: str) -> None:
    raise ValueError(text)


async def stays(name: str) -> None:
    try:
        await asyncio.sleep(100)
    finally:
        print("cleaned", name)


async def name() -> str:
    task = asyncio.current_task()
    return "" if task is None else task.get_name()


async def leaves_tasks() -> int:
    asyncio.create_task(stays("a"))
    asyncio.create_task(stays("b"))
    await asyncio.sleep(0)
    print("main is done")
    return 3


async def inside() -> None:
    waiting = name()
    try:
        asyncio.run(waiting)
    except RuntimeError as e:
        print(e)
    waiting.close()
    loop = asyncio.get_running_loop()
    print(loop.is_running(), loop.is_closed(), loop.time() > 0.0)


async def exits() -> None:
    sys.exit(3)


def stop_soon(loop: asyncio.AbstractEventLoop) -> None:
    print("stopping")
    loop.stop()


try:
    asyncio.get_running_loop()
except RuntimeError as e:
    print(e)
print(asyncio.run(leaves_tasks()))
print(asyncio.run(name()), asyncio.run(name()))
asyncio.run(inside())
try:
    asyncio.run(fails("bad"))
except ValueError as e:
    print("raised", e)
with asyncio.Runner() as runner:
    print(runner.run(name()), runner.run(name()))
    print(runner.get_loop().is_running())
loop = asyncio.new_event_loop()
print(loop.run_until_complete(name()))
loop.call_soon(print, "first")
loop.call_later(0.001, stop_soon, loop)
loop.run_forever()
loop.close()
print(loop.is_closed())
try:
    loop.call_soon(print, "never")
except RuntimeError as e:
    print(e)
try:
    asyncio.run(exits())
except SystemExit as e:
    print("exit", e.code)
