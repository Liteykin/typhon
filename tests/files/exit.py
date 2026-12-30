"""`sys.exit` with a number that is too large for a status, past an open file."""

import sys


def stop() -> None:
    try:
        print("stopping")
        sys.exit(300)
    except ValueError:
        print("never")
    finally:
        print("cleaning")


f = open("left.txt", "w")
f.write("not closed")
stop()
