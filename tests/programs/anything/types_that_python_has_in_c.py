"""What messages call the types that Python has in C, if they are an `Any`."""

import re
import time
from array import array
from collections import Counter, OrderedDict, defaultdict, deque
from datetime import datetime, timedelta, timezone
from hashlib import sha256
from io import BytesIO, StringIO
from queue import SimpleQueue
from struct import Struct
from typing import Any


class Own:
    missing = 1


def tell(x: Any) -> None:
    try:
        print(x.missing)
    except AttributeError as error:
        print(error)
    try:
        print("%d" % (x,))
    except TypeError as error:
        print(" ", error)


tell(Own())
tell(datetime(2026, 12, 31))
tell(timedelta(1))
tell(timezone.utc)
tell(deque([1]))
tell(OrderedDict([("a", 1)]))
tell(defaultdict(int, {"a": 1}))
tell(Counter("a"))
tell(StringIO("a"))
tell(BytesIO(b"a"))
tell(array("i", [1]))
tell(Struct("i"))
tell(sha256(b"a"))
tell(SimpleQueue[int]())
tell(re.compile("a"))
tell(re.match("a", "a"))
tell(time.gmtime(0))
