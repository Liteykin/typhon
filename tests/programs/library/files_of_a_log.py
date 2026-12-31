# Only on Unix: Windows doesn't rename open files.
import logging
import logging.handlers
import os
import sys
import tempfile

log = logging.getLogger("rotating")
log.setLevel(logging.DEBUG)
log.propagate = False
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "a.log")
    turning = logging.handlers.RotatingFileHandler(path, maxBytes=40, backupCount=2, encoding="utf-8")
    log.addHandler(turning)
    for number in range(9):
        log.info("message number %d", number)
    turning.close()
    log.removeHandler(turning)
    for name in sorted(os.listdir(folder)):
        with open(os.path.join(folder, name)) as file:
            print(name, file.read().splitlines())
    path = os.path.join(folder, "b.log")
    daily = logging.handlers.TimedRotatingFileHandler(path, when="midnight", backupCount=3)
    log.addHandler(daily)
    log.info("today")
    daily.close()
    log.removeHandler(daily)
    print(sorted(os.listdir(folder)), daily.when, daily.interval, daily.suffix)
    watched = logging.handlers.WatchedFileHandler(path)
    log.addHandler(watched)
    log.info("more")
    os.rename(path, path + ".old")
    log.info("new file")
    watched.close()
    log.removeHandler(watched)
    with open(path) as file:
        print(file.read())


class Printer(logging.Handler):
    def emit(self, record: logging.LogRecord) -> None:
        print("printed", self.format(record))


memory = logging.handlers.MemoryHandler(3, flushLevel=logging.ERROR, target=Printer())
log.addHandler(memory)
log.info("one")
log.info("two")
print(len(memory.buffer))
log.info("three")
log.info("four")
log.error("five")
log.info("six")
memory.close()

for when in ("S", "m", "H", "D", "midnight", "W0", "W6"):
    for utc in (True, False):
        turner = logging.handlers.TimedRotatingFileHandler("none", when, 2, delay=True, utc=utc)
        starts = (0, 1_000_000_000, 1_711_843_200, 1_729_983_600, 1_754_006_399)
        print(turner.when, turner.interval, [turner.computeRollover(start) for start in starts])
for when in ("W9", "x", "W"):
    try:
        logging.handlers.TimedRotatingFileHandler("none", when, delay=True)
    except ValueError as error:
        print(error)
