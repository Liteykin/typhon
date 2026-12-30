"""`Queue`, `LifoQueue`, `PriorityQueue` and `SimpleQueue`, with `Empty` and `Full`."""

import queue
import sys
from dataclasses import dataclass, field
from queue import Empty, LifoQueue, PriorityQueue, Queue, SimpleQueue

one = len(sys.argv)
q: Queue[int] = Queue()
for i in range(5):
    q.put(i * one)
print(q.qsize(), q.empty(), q.full(), q.queue, q.maxsize)
while not q.empty():
    print(q.get(), end=" ")
print()
try:
    q.get_nowait()
except Empty as e:
    print(type(e), repr(e), e.args)
try:
    q.get(timeout=0.01)
except queue.Empty:
    print("nothing came")
small: Queue[str] = Queue(maxsize=2)
small.put("a")
small.put_nowait("b")
print(small.full(), small.queue[0], small.qsize())
for wait in (False, True):
    try:
        small.put("c", block=wait, timeout=0.01)
    except queue.Full as e:
        print(type(e), wait)
try:
    small.put("d", timeout=-1)
except ValueError as e:
    print(e)
last: LifoQueue[int] = LifoQueue()
for i in range(3):
    last.put(i)
print(last.queue, [last.get() for _ in range(3)], last.empty())


@dataclass(order=True)
class Job:
    priority: int
    name: str = field(compare=False)


jobs: PriorityQueue[Job] = PriorityQueue()
for priority, name in [(3, "low"), (1, "high"), (2, "middle")]:
    jobs.put(Job(priority, name))
while not jobs.empty():
    job = jobs.get()
    print(job.priority, job.name, jobs.unfinished_tasks)
    jobs.task_done()
jobs.join()
try:
    jobs.task_done()
except ValueError as e:
    print(e)
pairs: PriorityQueue[tuple[float, str]] = queue.PriorityQueue()
pairs.put((2.5, "b"))
pairs.put((0.5, "z"))
pairs.put((0.5, "a"))
print(pairs.queue[0], pairs.get(), pairs.get(), pairs.get())
simple: SimpleQueue[int] = SimpleQueue()
simple.put(1)
print(simple.qsize(), simple.get(), simple.empty())
closing: Queue[int] = Queue()
closing.put(1)
closing.shutdown()
print(closing.get(), closing.is_shutdown)
for step in (closing.get_nowait, closing.get):
    try:
        print(step())
    except queue.ShutDown as e:
        print(type(e))
try:
    closing.put(2)
except queue.ShutDown:
    print("closed")
