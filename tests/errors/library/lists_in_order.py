"""Wrong arguments for `bisect` and `heapq`, and items without an order."""

import bisect
import heapq
print(bisect.bisect([1, 2], "a"))
print(bisect.bisect([1, 2], "a", key=str))
print(bisect.bisect([1, 2], 1, key=str))
print(bisect.bisect({1, 2}, 1))
bisect.insort((1, 2), 3)
bisect.insort([1, 2])
print(bisect.bisect([1, 2], 1, -1))
heapq.heappush([1.5], "a")
heapq.heapify({1, 2})
heapq.heappop([])
print(heapq.nsmallest([1, 2], 2))
print(heapq.nsmallest(2, 5))


class A:
    pass


print(bisect.bisect([A()], A()))
heapq.heappush([A()], A())
