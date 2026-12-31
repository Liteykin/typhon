import io
import logging
import os
import sys
import tempfile
from collections import Counter

out = io.StringIO()
handler = logging.StreamHandler(out)
handler.setFormatter(logging.Formatter("{levelname:<9}|{name}|{message}|{lineno}", style="{"))
log = logging.getLogger("app")
child = logging.getLogger("app.db.sql")
middle = logging.getLogger("app.db")
print(child.parent, middle.parent, log.parent, child.getEffectiveLevel(), middle.getChild("x"))
log.addHandler(handler)
log.setLevel("DEBUG")
log.propagate = False
child.info("from %s to %s", 1, "b")
middle.debug({"a": 1})
log.warning("%(a)s and %(b)d", {"a": 1, "b": 2})
log.warning("ages %s", {1: 2})
log.warning("counts %s and %s", Counter("a"), {"b": 1})
log.warning("counts %s", Counter("a"))
print(out.getvalue())
print(handler, logging.getLogger(), logging.NullHandler(), log, log.handlers == [handler])


class Only(logging.Filter):
    def filter(self, record: logging.LogRecord) -> bool:
        return record.levelno != logging.INFO and "secret" not in record.getMessage()


log.addFilter(Only())
log.info("gone")
handler.addFilter(lambda record: "x" in record.getMessage())
log.warning("secret x")
log.warning("other")
log.error("xx", extra={"user": "me"})


class Collect(logging.Handler):
    def __init__(self) -> None:
        super().__init__(logging.ERROR)
        self.lines: list[str] = []

    def emit(self, record: logging.LogRecord) -> None:
        self.lines.append(self.format(record))


collect = Collect()
collect.setFormatter(logging.Formatter("%(user)s %(name)s %(message)s %(filename)s %(module)s", defaults={"user": "nobody"}))
log.addHandler(collect)
log.error("one")
log.error("two", extra={"user": "me"})
log.warning("three")
print(collect.lines, out.getvalue())
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "a.log")
    logging.basicConfig(filename=path, level=logging.DEBUG, format="%(asctime)s %(levelname)s %(message)s", datefmt="%Y", force=True)
    logging.debug("in a file")
    logging.shutdown()
    with open(path) as file:
        print(file.read()[4:])
for bad in ("no fields", "%(message)", "%(a)s"):
    try:
        print(logging.Formatter(bad).usesTime())
    except ValueError as error:
        print(error)
for style in ("{", "$", "x"):
    try:
        print(logging.Formatter("none", style=style).usesTime())
    except ValueError as error:
        print(error)
try:
    log.setLevel("LOUD")
except ValueError as error:
    print(error)
logging.addLevelName(5, "TRACE")
print(logging.getLevelName(5), logging.getLevelName(7), logging.getLevelName("TRACE"), logging.getLevelName("X"))
log.setLevel(5)
print(log.isEnabledFor(5), log.isEnabledFor(4))
logging.disable(logging.ERROR)
print(log.isEnabledFor(40), log.isEnabledFor(50))
logging.disable(logging.NOTSET)
adapter = logging.LoggerAdapter(log, {"user": "ada"})
adapter.error("adapted %d", 3)
print(collect.lines[-1])
record = logging.LogRecord("n", 20, "/a/b.c.py", 3, "msg %s", ("x",), None)
print(record, record.getMessage(), record.module, record.filename, record.threadName, record.levelname)
try:
    print([1][len(record.name)])
except IndexError as error:
    log.exception("with a trace")
    log.error("the error %s", "itself", exc_info=error)
    print("\n".join(collect.lines[-2:]))
say = log.error
say("through a variable")
print(collect.lines[-1])
