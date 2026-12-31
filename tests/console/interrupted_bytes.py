"""Ctrl+C also stops what waits for bytes from the console."""

import signal
import sys

out = open(sys.argv[1], "w", encoding="utf-8")
print(signal.getsignal(signal.SIGINT) is signal.default_int_handler, file=out)
for _ in range(4):
    print("ready", file=out, flush=True)
    try:
        print(sys.stdin.buffer.readline(), file=out)
    except KeyboardInterrupt:
        print("interrupted", file=out)
