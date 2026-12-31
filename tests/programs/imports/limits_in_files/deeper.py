import sys

sys.setrecursionlimit(2000)


def put(limit: int) -> None:
    try:
        sys.setrecursionlimit(limit)
        print(limit, "is set")
    except RecursionError as error:
        print(error)
