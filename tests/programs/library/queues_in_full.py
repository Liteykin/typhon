"""All kinds of queues: limits, waiting for a moment, closing them with and without what is left in them."""

import queue
import sys
from collections.abc import Callable


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (queue.Empty, queue.Full, queue.ShutDown, ValueError) as error:
        return f"{type(error).__name__}({error})"


wrong = -1.0 if len(sys.argv) < 9 else 1.0
first: queue.Queue[int] = queue.Queue(2)
last: queue.LifoQueue[int] = queue.LifoQueue(2)
smallest: queue.PriorityQueue[int] = queue.PriorityQueue(2)
for kind, some in (("first", first), ("last", last), ("smallest", smallest)):
    print("==", kind, some.maxsize, some.empty(), some.full(), some.qsize())
    some.put(5)
    some.put_nowait(3)
    print(some.full(), said(lambda: some.put(1, False)), said(lambda: some.put_nowait(1)), said(lambda: some.put(1, timeout=0.001)), said(lambda: some.put(1, timeout=wrong)), said(lambda: some.put(1, False, wrong)))
    print(some.get(), some.get_nowait(), said(lambda: some.get(False)), said(some.get_nowait), said(lambda: some.get(timeout=0.001)), said(lambda: some.get(timeout=wrong)))
    some.put(9, timeout=1.0)
    print(said(lambda: some.put(1, timeout=wrong)), said(lambda: some.get(timeout=wrong)), some.get(timeout=1.0))
    for _ in range(3):
        some.task_done()
    some.join()
    print(said(some.task_done))
    some.put(1)
    some.put(2)
    some.shutdown()
    print(said(lambda: some.put(3)), some.get(), some.get(), said(some.get), said(some.get_nowait), some.is_shutdown)
again: queue.Queue[str] = queue.Queue()
for word in ("a", "b", "c"):
    again.put(word)
again.task_done()
again.shutdown(immediate=True)
print(said(again.get), again.qsize(), again.unfinished_tasks, said(lambda: again.put("d")))
again.join()

print("== simple")
simple: queue.SimpleQueue[int] = queue.SimpleQueue()
simple.put(1)
simple.put(2, True, 0.5)
simple.put_nowait(3)
print(simple.qsize(), simple.empty(), simple.get(), simple.get_nowait(), simple.get(timeout=0.5), simple.empty())
print(said(lambda: simple.get(False)), said(simple.get_nowait), said(lambda: simple.get(timeout=0.001)), said(lambda: simple.get(timeout=wrong)))
unlimited: queue.Queue[int] = queue.Queue(-1)
unlimited.put(1, timeout=wrong)
print(unlimited.full(), unlimited.qsize(), unlimited.get())
