"""A `memoryview` after its `release`."""


def first(view: memoryview) -> int:
    return view[0]


view = memoryview(b"abc")
for _ in range(2):
    print(first(view))
    view.release()
