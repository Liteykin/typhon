"""Names and classes of handlers and loggers, records that a program makes, and warnings in a log."""

import logging
import sys
import warnings


class Mine(logging.Logger):
    def shout(self, text: str) -> None:
        self.info(text.upper())


class Record(logging.LogRecord):
    def getMessage(self) -> str:
        return "<" + super().getMessage() + ">"


logging.basicConfig(level=logging.INFO, stream=sys.stdout, format="%(levelname)s %(name)s %(message)s")
log = logging.getLogger("a")
log.info("x %s", 1)
log.warn("old %d", 2)
logging.warn("older")
h = logging.StreamHandler(sys.stdout)
h.name = "out"
print(logging.getHandlerByName("out") is h, logging.getHandlerNames(), logging.getHandlerByName("in"), h.get_name())
h.set_name("other")
print(logging.getHandlerNames(), h.name)
h.close()
print(logging.getHandlerNames())
print(logging.getLoggerClass() is logging.Logger, logging.getLoggerClass().__name__)
logging.setLoggerClass(Mine)
print(logging.getLoggerClass().__name__)
one = logging.getLogger("a.mine")
print(one, type(one).__name__, isinstance(one, Mine))
if isinstance(one, Mine):
    one.shout("loud")
logging.setLogRecordFactory(Record)
log.info("y %s", 1)
logging.setLogRecordFactory(logging.LogRecord)
r = logging.makeLogRecord({"msg": "m %s", "args": (3,), "name": "n", "levelname": "INFO", "levelno": 20, "zz": 4})
print(r, r.getMessage(), logging.Formatter("%(name)s %(zz)s %(message)s").format(r))
log.handle(r)
logging.captureWarnings(True)
warnings.warn("careful")
warnings.warn("careful", DeprecationWarning)
logging.captureWarnings(False)
warnings.warn("again")
