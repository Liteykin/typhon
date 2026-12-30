# Later: Event.action Event.argument Event.kwargs enter(kwargs) enterabs(kwargs)
# Calls functions at certain times.
from heapq import heappop, heappush
from time import monotonic, sleep
from typing import Callable, final

@final
class Event:
    def __init__(self, time: float, priority: int, sequence: int, action: Callable[[], None]) -> None:
        self.time = time
        self.priority = priority
        self.sequence = sequence
        self._act = action

    def __lt__(self, other: Event) -> bool:
        return (self.time, self.priority, self.sequence) < (other.time, other.priority, other.sequence)

class scheduler:
    # Python waits for 0 seconds after each call, and that isn't a `float`.
    def __init__(self, timefunc: Callable[[], float] = monotonic,
                 delayfunc: Callable[[int | float], object] = sleep) -> None:
        self.timefunc = timefunc
        self.delayfunc = delayfunc
        self._events: list[Event] = []
        self._count = 0

    def _add(self, time: float, priority: int, action: Callable[[], None]) -> Event:
        event = Event(time, priority, self._count, action)
        self._count += 1
        heappush(self._events, event)
        return event

    def enterabs(self, time: float, priority: int, action: Callable[[], object]) -> Event:
        def act() -> None:
            action()
        return self._add(time, priority, act)

    def enterabs[A](self, time: float, priority: int, action: Callable[[A], object], argument: tuple[A]) -> Event:
        def act() -> None:
            action(argument[0])
        return self._add(time, priority, act)

    def enterabs[A, B](
        self, time: float, priority: int, action: Callable[[A, B], object], argument: tuple[A, B]
    ) -> Event:
        def act() -> None:
            action(argument[0], argument[1])
        return self._add(time, priority, act)

    def enterabs[A, B, C](
        self, time: float, priority: int, action: Callable[[A, B, C], object], argument: tuple[A, B, C]
    ) -> Event:
        def act() -> None:
            action(argument[0], argument[1], argument[2])
        return self._add(time, priority, act)

    def enter(self, delay: float, priority: int, action: Callable[[], object]) -> Event:
        return self.enterabs(self.timefunc() + delay, priority, action)

    def enter[A](self, delay: float, priority: int, action: Callable[[A], object], argument: tuple[A]) -> Event:
        return self.enterabs(self.timefunc() + delay, priority, action, argument)

    def enter[A, B](self, delay: float, priority: int, action: Callable[[A, B], object], argument: tuple[A, B]) -> Event:
        return self.enterabs(self.timefunc() + delay, priority, action, argument)

    def enter[A, B, C](
        self, delay: float, priority: int, action: Callable[[A, B, C], object], argument: tuple[A, B, C]
    ) -> Event:
        return self.enterabs(self.timefunc() + delay, priority, action, argument)

    def cancel(self, event: Event) -> None:
        if event not in self._events:
            raise ValueError("list.remove(x): x not in list")
        self._events = sorted([other for other in self._events if other is not event])

    def empty(self) -> bool:
        return not self._events

    @property
    def queue(self) -> list[Event]:
        return sorted(self._events)

    def run(self, blocking: bool = True) -> float | None:
        while self._events:
            wait = self._events[0].time - self.timefunc()
            if wait > 0:
                if not blocking:
                    return wait
                self.delayfunc(wait)
                continue
            heappop(self._events)._act()
            self.delayfunc(0)
        return None
