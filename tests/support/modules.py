"""One small program for each common module, by its name. The others are only imported."""

# === abc
from abc import ABC, abstractmethod


class A(ABC):
    @abstractmethod
    def f(self) -> int: ...


class B(A):
    def f(self) -> int:
        return 1


print(B().f())

# === argparse
import argparse

parser = argparse.ArgumentParser()
parser.add_argument("name")
parser.add_argument("--count", type=int, default=1)
args = parser.parse_args(["a", "--count", "3"])
print(args.name, args.count)

# === array
from array import array

numbers = array("d", [1.5, 2.5, 3.5])
numbers.append(4.5)
numbers[0] = 0.5
print(numbers, sum(numbers), numbers[1:3], len(numbers))
small = array("B", b"abc")
small.extend([100, 101])
print(small, small.tobytes(), small.tolist())
try:
    small.append(256)
except OverflowError as error:
    print(error)

# === asyncio
import asyncio


async def f(n: int) -> int:
    await asyncio.sleep(0)
    return n


async def main() -> None:
    print(await asyncio.gather(f(1), f(2)))


asyncio.run(main())

# === atexit
import atexit
import os
import sys


def clean(path: str) -> None:
    os.remove(path)
    print("removed", os.path.exists(path))


@atexit.register
def goodbye() -> None:
    print("goodbye")


with open("work.lock", "w") as file:
    file.write(str(os.getpid()))
atexit.register(clean, "work.lock")
print("work", os.path.exists("work.lock"))
print("done", len(sys.argv) > 0)

# === base64
import base64

print(base64.b64encode(b"abc"), base64.b64decode("YWJj"))

# === binascii
import binascii

print(binascii.hexlify(b"ab"), binascii.crc32(b"ab"))

# === bisect
import bisect

print(bisect.bisect_left([1, 3, 5], 3))

# === builtins
import builtins

print(builtins.len([1]))

# === bz2
import bz2
import os
import tempfile

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "log.txt.bz2")
    with bz2.open(path, "wt", encoding="utf-8") as file:
        file.write("first\nsecond\n")
    with bz2.open(path, "rt", encoding="utf-8") as file:
        print([line.strip() for line in file])
print(bz2.decompress(bz2.compress(b"abc" * 100)) == b"abc" * 100)

# === calendar
import calendar

print(calendar.month(2024, 2), calendar.isleap(2024), calendar.monthrange(2025, 1))
print(calendar.month_name[3], calendar.day_abbr[0], calendar.TextCalendar(6).formatmonth(2026, 12))

# === cmath
import cmath

print(cmath.sqrt(-4), cmath.phase(1j), cmath.isclose(1j, 1j))

# === cmd
import cmd
import io

class Shell(cmd.Cmd):
    prompt = "> "
    use_rawinput = False

    def do_add(self, arg):
        """Adds two numbers."""
        a, b = arg.split()
        self.stdout.write(f"{int(a) + int(b)}\n")

    def do_quit(self, arg):
        return True

out = io.StringIO()
shell = Shell(stdin=io.StringIO("add 1 2\nhelp add\nhelp\nwhat\nquit\n"), stdout=out)
shell.cmdloop("Welcome")
print(out.getvalue())

# === codecs
import codecs
import io

print(codecs.encode("Hello", "rot13"), codecs.decode(b"616263", "hex"), codecs.lookup("latin1").name)
decoder = codecs.getincrementaldecoder("utf-8")()
print([decoder.decode(piece) for piece in (b"caf\xc3", b"\xa9")])
target = io.BytesIO()
writer = codecs.getwriter("utf-16-le")(target)
writer.write("hi")
print(target.getvalue(), codecs.BOM_UTF8)
for line in codecs.getreader("cp1252")(io.BytesIO(b"\x80 1\nb")):
    print(repr(line))


def dots(error: UnicodeError) -> tuple[str | bytes, int]:
    return "." * (error.end - error.start), error.end


codecs.register_error("dots", dots)
print("naïve café".encode("ascii", "dots"))

# === collections
from collections import Counter, OrderedDict, defaultdict, deque, namedtuple

print(Counter("abca").most_common(1), deque([1, 2], maxlen=1), OrderedDict(a=1)["a"])
groups: defaultdict[str, list[int]] = defaultdict(list)
groups["a"].append(1)
print(groups["a"])

# === collections.abc
from collections.abc import Hashable, Iterator, Mapping, Sized


class Table(Mapping[str, int]):
    def __getitem__(self, key: str) -> int:
        return {"a": 1, "b": 2}[key]

    def __iter__(self) -> Iterator[str]:
        yield from ("a", "b")

    def __len__(self) -> int:
        return 2


table = Table()
print(list(table.items()), "a" in table, table.get("c", 0), dict(table))
print(isinstance(table, Sized), isinstance([1], Hashable))

# === colorsys
import colorsys

print(colorsys.rgb_to_hsv(0.2, 0.4, 0.4), colorsys.hls_to_rgb(0.5, 0.4, 0.3))

# === compression
from compression import bz2, gzip, zlib

data = b"some text " * 20
for module in (bz2.compress(data), gzip.compress(data), zlib.compress(data)):
    print(len(module) < len(data))
print(zlib.decompress(zlib.compress(data)) == data)

# === compression.bz2
from compression import bz2

data = bz2.compress(b"abc" * 100)
print(len(data) < 300, bz2.decompress(data) == b"abc" * 100)

# === compression.gzip
from compression import gzip

print(gzip.decompress(gzip.compress(b"abc" * 100)) == b"abc" * 100)

# === compression.lzma
from compression import lzma

data = lzma.compress(b"abc" * 100)
print(len(data) < 300, lzma.decompress(data) == b"abc" * 100)

# === compression.zlib
from compression import zlib

print(zlib.crc32(b"abc"), zlib.decompress(zlib.compress(b"abc" * 100)) == b"abc" * 100)

# === concurrent
import concurrent

print(concurrent.__name__)

# === configparser
import configparser
import sys

config = configparser.ConfigParser()
config.read_string("[DEFAULT]\nroot = /srv\n[server]\nport = 8080\ndata = %(root)s/data\ndebug = no\n")
server = config["server"]
print(config.sections(), server["data"], server.getint("port"), config.getboolean("server", "debug"), server.get("name", "none"))
config["client"] = {"name": "x"}
config.write(sys.stdout)

# === contextlib
from collections.abc import Iterator
from contextlib import contextmanager


@contextmanager
def f() -> Iterator[int]:
    yield 1
    print("end")


with f() as n:
    print(n)

# === contextvars
from contextvars import ContextVar, copy_context

user: ContextVar[str] = ContextVar("user", default="nobody")


def greet() -> str:
    return f"hello {user.get()}"


token = user.set("ann")
print(greet())
context = copy_context()
user.reset(token)
print(greet(), context.run(greet))

# === copy
import copy

print(copy.deepcopy([[1], [2]]), copy.copy([1]))

# === csv
import csv
import sys

csv.writer(sys.stdout).writerow(["a", 1, "b,c"])
print(list(csv.reader(["a,b"])))

# === curses.ascii
from curses import ascii

print(ascii.isalpha("a"), ascii.isdigit("a"), ascii.ctrl("c") == "\x03", ascii.unctrl("\x01"), ascii.ESC)

# === dataclasses
from dataclasses import asdict, dataclass, field


@dataclass
class P:
    x: int
    tags: list[str] = field(default_factory=list)


print(P(1), asdict(P(2)))

# === datetime
from datetime import date, datetime, timedelta

print(date(2026, 1, 31) + timedelta(days=1), datetime(2026, 1, 2, 3, 4).strftime("%d.%m.%Y %H:%M"))

# === decimal
import decimal
from decimal import Decimal

price = Decimal("19.99")
print(price * 3, (price / 7).quantize(Decimal("0.01"), rounding=decimal.ROUND_HALF_UP), Decimal("0.1") + Decimal("0.2"))
with decimal.localcontext() as context:
    context.prec = 40
    print(Decimal(2).sqrt(), f"{price:.1f}")

# === difflib
import difflib

print(difflib.get_close_matches("appel", ["apple", "ape"]))

# === doctest
"""
>>> 1 + 1
2
"""
import doctest

print(doctest.testmod())

# === encodings
import encodings

print(encodings.normalize_encoding("ISO 8859-1"))

# === encodings.aliases
from encodings.aliases import aliases

print(aliases["latin1"], aliases["u8"])

# === enum
from enum import Enum, IntEnum, auto


class Color(Enum):
    RED = auto()
    BLUE = auto()


class Size(IntEnum):
    BIG = 2


print(Color.RED, list(Color), Size.BIG > 1)

# === errno
import errno

print(errno.ENOENT)

# === faulthandler
import faulthandler

faulthandler.enable()
print(faulthandler.is_enabled())

# === fcntl
import fcntl
import os
import tempfile

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "program.lock")
    with open(path, "w") as first, open(path, "w") as second:
        fcntl.flock(first, fcntl.LOCK_EX | fcntl.LOCK_NB)
        try:
            fcntl.flock(second, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            print("somebody else has it")
        fcntl.flock(first, fcntl.LOCK_UN)
        fcntl.lockf(second, fcntl.LOCK_EX)
reader, writer = os.pipe()
fcntl.fcntl(reader, fcntl.F_SETFL, fcntl.fcntl(reader, fcntl.F_GETFL) | os.O_NONBLOCK)
try:
    os.read(reader, 1)
except BlockingIOError:
    print("nothing there")

# === filecmp
import filecmp
import os

for folder, text in (("one", "a"), ("two", "b")):
    os.makedirs(folder, exist_ok=True)
    for name in ("same.txt", f"{folder}.txt", "changed.txt"):
        with open(os.path.join(folder, name), "w") as file:
            file.write("same" if name == "same.txt" else text * 3 if name != "changed.txt" else text)
print(filecmp.cmp("one/same.txt", "two/same.txt", shallow=False), filecmp.cmp("one/changed.txt", "two/changed.txt", False))
both = filecmp.dircmp("one", "two")
print(both.left_only, both.right_only, both.common)

# === fileinput
import fileinput
import os
import tempfile

path = os.path.join(tempfile.mkdtemp(), "notes")
with open(path, "w") as file:
    file.write("one\ntwo\n")
with fileinput.input([path], inplace=True) as lines:
    for line in lines:
        print(fileinput.lineno(), line.upper(), end="")
for line in fileinput.input([path]):
    print(line, end="")
os.remove(path)
os.rmdir(os.path.dirname(path))

# === fnmatch
import fnmatch

print(fnmatch.fnmatch("a.py", "*.py"))

# === fractions
from fractions import Fraction

print(Fraction(1, 3) + Fraction(1, 6))

# === functools
from functools import cache, partial, reduce


@cache
def fib(n: int) -> int:
    return n if n < 2 else fib(n - 1) + fib(n - 2)


print(fib(50), reduce(lambda a, b: a * b, [1, 2, 3]), partial(pow, 2)(5))

# === gc
import gc

gc.disable()
numbers = [[n] for n in range(1000)]
gc.enable()
gc.collect()
print(gc.isenabled(), len(numbers))

# === genericpath
import genericpath

print(genericpath.exists("/"), genericpath.commonprefix(["/usr/lib", "/usr/local"]))

# === getopt
import getopt

options, rest = getopt.getopt(["-o", "x", "--verbose", "in"], "o:v", ["output=", "verbose"])
print(options, rest)
try:
    getopt.getopt(["-q"], "v")
except getopt.GetoptError as error:
    print(error, error.opt)

# === getpass
import getpass
import os

os.environ["LOGNAME"] = "somebody"
print(getpass.getuser())


def log_in(user: str, ask: bool) -> str:
    password = getpass.getpass(f"Password of {user}: ") if ask else "none"
    return f"{user}: {len(password)}"


print(log_in(getpass.getuser(), False))

# === gettext
import gettext

_ = gettext.gettext
print(_("Hello"), gettext.ngettext("file", "files", 3))
words = gettext.translation("nowhere", "/nowhere", ["de"], fallback=True)
print(words.gettext("Good bye"), gettext.find("nowhere", "/nowhere", ["de"]))

# === glob
import glob

print(glob.glob("*.nothing"))

# === graphlib
from graphlib import CycleError, TopologicalSorter

print(list(TopologicalSorter({"d": {"b", "c"}, "b": {"a"}, "c": {"a"}}).static_order())[0])
try:
    TopologicalSorter({1: [2], 2: [1]}).prepare()
except CycleError as error:
    print(error)

# === grp
import grp
import os

group = grp.getgrgid(os.getgid())
print(group.gr_gid == os.getgid(), grp.getgrnam(group.gr_name).gr_gid == group.gr_gid, isinstance(group.gr_mem, list))
try:
    grp.getgrnam("no such group")
except KeyError as error:
    print(error)
print(any(group.gr_gid == 0 for group in grp.getgrall()))

# === gzip
import gzip
import os
import tempfile

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "log.txt.gz")
    with gzip.open(path, "wt", encoding="utf-8") as file:
        file.write("first\nsecond\n")
    with gzip.open(path, "rt", encoding="utf-8") as file:
        print([line.strip() for line in file])
    with gzip.open(path) as file:
        print(file.read())
print(gzip.decompress(gzip.compress(b"abc" * 100)) == b"abc" * 100)

# === hashlib
import hashlib

print(hashlib.sha256(b"abc").hexdigest())

# === heapq
import heapq

heap = [3, 1, 2]
heapq.heapify(heap)
heapq.heappush(heap, 0)
print(heapq.heappop(heap), heapq.nsmallest(2, heap))

# === hmac
import hashlib
import hmac

made = hmac.new(b"key", b"message", hashlib.sha256)
made.update(b"more")
print(made.hexdigest(), hmac.compare_digest("a", "b"), hmac.new(b"k", b"m", "sha1").hexdigest())

# === html
import html
from html.parser import HTMLParser


class Text(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.parts: list[str] = []
        self.depth = 0

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        self.depth += 1
        for name, value in attrs:
            if name == "href" and value:
                self.parts.append(f"[{value}]")

    def handle_endtag(self, tag: str) -> None:
        self.depth -= 1

    def handle_data(self, data: str) -> None:
        if data.strip():
            self.parts.append(data.strip())


reader = Text()
reader.feed('<h1>Fish &amp; chips</h1><p class="x">See <a href="/menu?a=1&amp;b=2">the menu</a></p>')
reader.close()
print(reader.parts, reader.depth)
print(html.escape('<a href="x">'), html.unescape("&lt;p&gt; caf&eacute; &#8364;"))

# === html.entities
from html.entities import codepoint2name, html5, name2codepoint

print(name2codepoint["amp"], codepoint2name[62], html5["euro;"])

# === html.parser
from html.parser import HTMLParser


class Links(HTMLParser):
    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        print("start", tag, attrs)

    def handle_endtag(self, tag: str) -> None:
        print("end", tag)

    def handle_data(self, data: str) -> None:
        print("data", repr(data))


parser = Links()
parser.feed('<p>One &amp; <a href="two">two</a><br/></p>')
parser.close()

# === http
from http import HTTPMethod, HTTPStatus

status = HTTPStatus(404)
print(status, status.phrase, status.is_client_error, HTTPStatus.OK.value, HTTPMethod.GET)

# === idlelib
import idlelib

print(idlelib.__name__)

# === io
import io

file = io.StringIO("a\nb\n")
print(file.readlines(), io.BytesIO(b"ab").read())

# === ipaddress
import ipaddress

network = ipaddress.IPv4Network("192.168.0.0/29")
print([str(host) for host in network.hosts()], network.netmask, network.broadcast_address, network.num_addresses)
print(ipaddress.ip_address("192.168.0.5") in network, ipaddress.ip_address("::1").is_loopback, ipaddress.ip_network("10.0.0.0/8").prefixlen)
try:
    ipaddress.ip_address("300.1.1.1")
except ValueError as error:
    print(error)

# === itertools
import itertools

print(list(itertools.combinations([1, 2, 3], 2)), list(itertools.chain([1], [2])))
print([(key, len(list(group))) for key, group in itertools.groupby("aab")])

# === json
import json

print(json.dumps({"a": [1, None]}), json.loads('{"a": 1.5}'))

# === keyword
import keyword

print(keyword.iskeyword("for"), keyword.kwlist)

# === linecache
import linecache

print(linecache.getline(__file__, 1), repr(linecache.getline("missing", 1)))

# === locale
import locale

print(locale.setlocale(locale.LC_ALL, "C"))
print(locale.format_string("%.2f of %d", (1234.5, 7), grouping=True), locale.str(0.5), locale.atof("2.5"))
print(locale.normalize("de_DE.utf8"), locale.getlocale(locale.LC_TIME))

# === logging
import logging
import sys

logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s", stream=sys.stdout)
log = logging.getLogger(__name__)
log.info("started with %d files", 3)
log.debug("hidden")
logging.warning("careful")
try:
    print(int("x" * len(log.name)))
except ValueError:
    log.exception("failed")

# === lzma
import lzma
import os
import tempfile

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "log.txt.xz")
    with lzma.open(path, "wb") as file:
        file.write(b"first\nsecond\n")
    with lzma.open(path) as file:
        print(file.read())
print(lzma.decompress(lzma.compress(b"abc" * 100)) == b"abc" * 100)

# === math
import math

print(math.sqrt(2), math.gcd(12, 18), math.isclose(0.1 + 0.2, 0.3), math.factorial(20))

# === mimetypes
import mimetypes


def header(path: str) -> str:
    kind, encoding = mimetypes.guess_type(path)
    if kind is None or encoding is not None:
        kind = "application/octet-stream"
    return f"Content-Type: {kind}"


for path in ("index.html", "photo.jpeg", "archive.tar.gz", "notes", "data.json"):
    print(path, header(path))
print(mimetypes.guess_extension("image/png"))

# === netrc
import netrc
from pathlib import Path

Path("netrc").write_text("machine example.com login ada password secret\ndefault login guest password none\n")
found = netrc.netrc("netrc")
print(found.authenticators("example.com"), found.authenticators("other"), list(found.hosts))

# === ntpath
import ntpath

path = ntpath.join("C:\\Users", "ann", "notes.txt")
print(path, ntpath.basename(path), ntpath.splitext(path), ntpath.splitdrive(path), ntpath.normpath("a/../b//c"))

# === numbers
from fractions import Fraction
from numbers import Number, Rational


def as_fraction(value: object) -> object:
    return Fraction(value) if isinstance(value, Rational) else value


print(as_fraction(3), as_fraction(0.5), as_fraction("x"))
print([isinstance(value, Number) for value in (1, 2.5, "3", None)])

# === operator
import operator

print(operator.add(1, 2), sorted([(2, "a"), (1, "b")], key=operator.itemgetter(0)))

# === os
import os

print(os.path.join("a", "b"), os.environ.get("NOTHING", "none"), os.path.exists("/nothing"))

# === os.path
import os.path

print(os.path.join("a", "b"), os.path.splitext("a/b.txt"), os.path.basename("a/b.txt"))
print(os.path.normpath("a/../b//c"), os.path.commonpath(["/a/b", "/a/c"]), os.path.exists("/"))

# === pathlib
from pathlib import Path

print(Path("a") / "b.txt", Path("a/b.txt").suffix, Path("/nothing").exists())

# === pickle
import os
import pickle
import tempfile

state = {"level": 3, "name": "ann", "items": ["key", "map"]}
data = pickle.dumps(state)
print(len(data) > 20, pickle.loads(data) == state)
print(pickle.loads(pickle.dumps(state, protocol=pickle.HIGHEST_PROTOCOL)))

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "state.pickle")
    with open(path, "wb") as f:
        pickle.dump(state, f, protocol=4)
    with open(path, "rb") as f:
        print(pickle.load(f))

try:
    pickle.loads(b"hello")
except pickle.UnpicklingError as error:
    print("broken:", error)

# === platform
import platform

print(platform.system(), platform.release(), platform.machine())
print(platform.python_version(), platform.python_implementation())
if platform.system() == "Windows":
    print("cls")
elif platform.system() in ("Linux", "Darwin"):
    print("clear", platform.architecture()[0])
print(platform.uname().node == platform.node())

# === plistlib
import plistlib

settings = {"Name": "Editor", "Version": 3, "Recent": ["a.txt", "b.txt"]}
data = plistlib.dumps(settings)
print(data.decode())
print(plistlib.loads(data)["Recent"])

# === posix
import posix

print(posix.getpid() > 0, posix.stat(".").st_size > 0, posix.strerror(2), posix.uname().sysname != "")

# === posixpath
import posixpath

print(posixpath.join("a", "b"), posixpath.splitext("a/b.txt"))

# === pprint
import pprint

pprint.pprint({"a": list(range(40))})

# === pwd
import os
import pwd

me = pwd.getpwuid(os.getuid())
print(me.pw_uid == os.getuid(), pwd.getpwnam(me.pw_name) == me, os.path.isdir(pwd.getpwuid(0).pw_dir))
try:
    pwd.getpwnam("no such user")
except KeyError as error:
    print(error)
print(any(user.pw_name == "root" for user in pwd.getpwall()))

# === pydoc_data
import pydoc_data

print(pydoc_data.__name__)

# === pyexpat
import pyexpat

parser = pyexpat.ParserCreate()
parser.StartElementHandler = lambda name, attributes: print("start", name, attributes)
parser.EndElementHandler = lambda name: print("end", name)
parser.Parse("<list><item id='1'/></list>", True)

# === queue
import queue

q: queue.Queue[int] = queue.Queue()
q.put(1)
print(q.get(), q.empty())

# === quopri
import quopri

data = "Grüße aus Köln".encode()
print(quopri.encodestring(data), quopri.decodestring(quopri.encodestring(data)).decode())

# === random
import random

random.seed(5)
print(random.random(), random.randint(1, 6), random.choice("abc"), random.sample(range(9), 2))

# === re
import re

print(re.findall(r"\d+", "a1b22"), re.sub("a", "b", "aa"))
if found := re.match(r"(?P<key>\w+)=(\d+)", "a=5"):
    print(found["key"], found.group(2))

# === resource
import resource

soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
resource.setrlimit(resource.RLIMIT_NOFILE, (min(soft, 200), hard))
print(resource.getrlimit(resource.RLIMIT_NOFILE)[0])
usage = resource.getrusage(resource.RUSAGE_SELF)
print(usage.ru_utime >= 0, usage.ru_maxrss > 0, usage.ru_utime + usage.ru_stime < 60)

# === sched
import sched
import time

events = sched.scheduler(time.time, time.sleep)
events.enter(0.02, 1, print, argument=("second",))
events.enter(0.01, 1, print, argument=("first",))
events.run()

# === secrets
import secrets

print(len(secrets.token_hex(8)))

# === select
import os
import select

reader, writer = os.pipe()
print(select.select([reader], [writer], [], 0)[0])
os.write(writer, b"ready")
readable, writable, _ = select.select([reader], [writer], [], 1)
print(readable == [reader], writable == [writer], os.read(reader, 10))
poll = select.poll()
poll.register(reader, select.POLLIN)
print(poll.poll(1))

# === selectors
import selectors
import socket

left, right = socket.socketpair()
with selectors.DefaultSelector() as selector:
    selector.register(left, selectors.EVENT_READ, data="left")
    right.sendall(b"hello")
    for key, events in selector.select(timeout=1):
        print(key.data, events == selectors.EVENT_READ, left.recv(10))
    selector.unregister(left)

# === shlex
import shlex

print(shlex.split("ls -l 'my file' # x", comments=True), shlex.quote("a b"), shlex.join(["a", "b c"]))
print(list(shlex.shlex("a = 'b c';", posix=True)))

# === shutil
import shutil

print(shutil.which("nothing-has-this-name"))

# === signal
import os
import signal
import sys
import time
from types import FrameType


class Server:
    def __init__(self) -> None:
        self.is_running = True
        signal.signal(signal.SIGTERM, self.stop)
        signal.signal(signal.SIGINT, self.stop)

    def stop(self, number: int, frame: FrameType | None) -> None:
        print("stopping after", signal.Signals(number).name)
        self.is_running = False

    def serve(self) -> int:
        rounds = 0
        while self.is_running:
            rounds += 1
            if rounds == 3:
                os.kill(os.getpid(), signal.SIGTERM)
            time.sleep(0.001)
        return rounds


def timed_out(number: int, frame: FrameType | None) -> None:
    raise TimeoutError("took too long")


print(Server().serve())
signal.signal(signal.SIGALRM, timed_out)
signal.setitimer(signal.ITIMER_REAL, 0.02)
try:
    time.sleep(10)
except TimeoutError as error:
    print(error)
finally:
    signal.alarm(0)
signal.signal(signal.SIGINT, signal.default_int_handler)
try:
    os.kill(os.getpid(), signal.SIGINT)
except KeyboardInterrupt:
    print("bye", signal.getsignal(signal.SIGHUP) is signal.SIG_DFL)
    sys.exit(0)

# === socket
import socket

server = socket.create_server(("127.0.0.1", 0))
with socket.create_connection(server.getsockname()) as client:
    connection, address = server.accept()
    with connection:
        client.sendall(b"GET / HTTP/1.0\r\n\r\n")
        print(connection.recv(1024).decode().splitlines()[0], address[0])
        connection.sendall(b"HTTP/1.0 200 OK\r\n\r\nhello")
    answer = b""
    while part := client.recv(1024):
        answer += part
print(answer.partition(b"\r\n\r\n")[2])
server.close()

# === stat
import os
import stat

mode = os.stat("/").st_mode
print(stat.S_ISDIR(mode), stat.filemode(0o100644), stat.S_IMODE(0o100644))

# === statistics
import statistics

print(statistics.mean([1, 2, 3, 4]), statistics.stdev([1.0, 2.0, 4.0]))

# === string
import string

print(string.ascii_lowercase, string.digits)

# === string.templatelib
from string.templatelib import Interpolation, Template

name = "Ann"
found: Template = t"Hi {name!r:>5}"
for part in found:
    if isinstance(part, Interpolation):
        print(part.value, part.expression, part.conversion, part.format_spec)
    else:
        print(repr(part))

# === struct
import struct

print(struct.pack("<hB", 1, 2), struct.unpack(">I", b"\x00\x00\x01\x00"))

# === subprocess
import subprocess

result = subprocess.run(["ls", "/"], capture_output=True, text=True, check=True, timeout=60)
print(result.returncode, "usr" in result.stdout.split(), result.args)
out = subprocess.check_output(["echo", "hello"]).decode()
print(out.strip())
with subprocess.Popen(["cat"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as process:
    output, _ = process.communicate("some text\n", timeout=30)
print(output, process.returncode)
try:
    subprocess.run(["false"], check=True)
except subprocess.CalledProcessError as error:
    print("failed with", error.returncode)

# === sys
import sys

print(len(sys.argv), sys.maxsize)
print("error", file=sys.stderr)

# === syslog
import syslog

syslog.setlogmask(syslog.LOG_UPTO(syslog.LOG_ERR))
syslog.openlog("typhon", syslog.LOG_PID, syslog.LOG_USER)
syslog.syslog(syslog.LOG_DEBUG, "not written")
syslog.closelog()
print("done")

# === tarfile
import io
import os
import tarfile
import tempfile

with tempfile.TemporaryDirectory() as folder:
    source = os.path.join(folder, "source")
    os.mkdir(source)
    with open(os.path.join(source, "note.txt"), "w") as file:
        file.write("some text\n" * 20)
    path = os.path.join(folder, "a.tar.gz")
    with tarfile.open(path, "w:gz") as tar:
        tar.add(source, arcname="data")
        info = tarfile.TarInfo("made.bin")
        info.size = 3
        tar.addfile(info, io.BytesIO(b"abc"))
    with tarfile.open(path) as tar:
        for member in tar.getmembers():
            print(member.name, member.size, member.isdir())
        made = tar.extractfile("made.bin")
        print(made.read() if made else None)
        tar.extractall(os.path.join(folder, "out"), filter="data")
    print(sorted(os.listdir(os.path.join(folder, "out"))), tarfile.is_tarfile(path))

# === tempfile
import tempfile

with tempfile.NamedTemporaryFile("w") as file:
    file.write("text")
with tempfile.TemporaryDirectory() as folder:
    print(len(folder) > 0)

# === termios
import os
import termios

master, slave = os.openpty()
old = termios.tcgetattr(slave)
new = termios.tcgetattr(slave)
new[3] = new[3] & ~termios.ECHO
termios.tcsetattr(slave, termios.TCSADRAIN, new)
print(termios.tcgetattr(slave)[3] & termios.ECHO, old[3] & termios.ECHO != 0, len(old))
termios.tcflush(slave, termios.TCIFLUSH)
termios.tcsetattr(slave, termios.TCSADRAIN, old)
print(termios.tcgetattr(slave) == old)
try:
    termios.tcgetattr(99)
except termios.error as error:
    print(error)

# === textwrap
import textwrap

print(textwrap.fill("some words in a line", 10), textwrap.dedent("  a\n  b"))

# === this
import this

# === time
import time

start = time.perf_counter()
time.sleep(0.001)
print(time.perf_counter() > start)

# === timeit
import timeit

print(timeit.timeit(lambda: 1 + 1, number=10) >= 0)

# === token
import token

print(token.tok_name[token.NAME], token.ISTERMINAL(3))

# === tomllib
import tomllib

data = tomllib.loads('[project]\nname = "demo"\nsizes = [1, 2.5]\nday = 2024-05-01\n[project.urls]\nhome = "x"\n')
print(data["project"]["name"], data["project"]["sizes"][1], data["project"]["day"], data["project"]["urls"])
try:
    tomllib.loads("a = ")
except tomllib.TOMLDecodeError as error:
    print(error)

# === traceback
import traceback

try:
    print(int("x" * len(__name__)))
except ValueError as error:
    print(traceback.format_exc())
    print(traceback.format_exception_only(error))

# === tty
import os
import termios
import tty

master, slave = os.openpty()
old = tty.setcbreak(slave)
print(termios.tcgetattr(slave)[tty.LFLAG] & termios.ICANON, len(old))
tty.setraw(slave)
os.write(master, b"q")
print(os.read(slave, 1), termios.tcgetattr(slave)[tty.CC][termios.VMIN])

# === turtledemo
import turtledemo

print(turtledemo.__name__)

# === types
from types import TracebackType

trace: TracebackType | None = None
print(trace)

# === typing
from typing import Any, Final, Literal, NamedTuple, Protocol, Self


class Sized(Protocol):
    def size(self) -> int: ...


class P(NamedTuple):
    x: int
    mode: Literal["r", "w"] = "r"


LIMIT: Final = 3
value: Any = P(1)
print(value, LIMIT)

# === unicodedata
import unicodedata

for word in ["Ångström", "naïve", "ﬁne", "x² + ½"]:
    plain = "".join(c for c in unicodedata.normalize("NFKD", word) if not unicodedata.combining(c))
    print(plain, [unicodedata.category(c) for c in word])
print(unicodedata.name("€"), unicodedata.lookup("GREEK SMALL LETTER ALPHA"), unicodedata.numeric("⅔"))
print(unicodedata.name("\n", "no name"), unicodedata.is_normalized("NFC", "e\u0301"))
try:
    unicodedata.lookup("NOTHING LIKE THIS")
except KeyError as error:
    print(error)

# === unittest
import unittest


class Test(unittest.TestCase):
    def test_sum(self) -> None:
        self.assertEqual(1 + 1, 2)


if __name__ == "__main__":
    unittest.main()

# === urllib
from urllib.parse import parse_qs, quote, unquote, urlencode, urljoin, urlparse

url = urlparse("https://example.com:8080/search?q=a+b&page=2#top")
print(url.netloc, url.hostname, url.port, url.path, parse_qs(url.query), url.fragment)
print(urljoin("https://example.com/a/b", "../c"), quote("a b/ü"), unquote("a%20b"), urlencode({"q": "a b", "page": 2}))

# === uuid
import uuid


class Order:
    def __init__(self, item: str) -> None:
        self.key = uuid.uuid4()
        self.item = item


orders = {order.key: order for order in (Order("pen"), Order("ink"))}
print(len(orders), sorted(order.item for order in orders.values()))
for key in orders:
    print(len(str(key)), key.version, uuid.UUID(str(key)) == key, len(key.hex), len(key.bytes))
print(uuid.uuid5(uuid.NAMESPACE_DNS, "example.org"), uuid.uuid3(uuid.NAMESPACE_URL, "http://example.org/"))
print(uuid.uuid1().version, uuid.uuid7().version)
try:
    uuid.UUID("not one")
except ValueError as error:
    print(error)

# === warnings
import warnings

warnings.warn("careful")

# === wave
import io
import math
import struct
import wave

rate = 8000
tone = [int(10000 * math.sin(2 * math.pi * 440 * at / rate)) for at in range(200)]
file = io.BytesIO()
with wave.open(file, "wb") as sound:
    sound.setnchannels(1)
    sound.setsampwidth(2)
    sound.setframerate(rate)
    sound.writeframes(b"".join(struct.pack("<h", value) for value in tone))
file.seek(0)
with wave.open(file, "rb") as sound:
    print(sound.getnchannels(), sound.getsampwidth(), sound.getframerate(), sound.getnframes())
    data = sound.readframes(sound.getnframes())
print(len(data), struct.unpack("<h", data[2:4]))

# === weakref
import weakref


class Node:
    def __init__(self, name: str, parent: "Node | None" = None) -> None:
        self.name = name
        self.parent = None if parent is None else weakref.ref(parent)
        self.children: list[Node] = []

    def __repr__(self) -> str:
        return f"Node({self.name})"


root = Node("root")
root.children.append(Node("leaf", root))
leaf = root.children[0]
if leaf.parent is not None:
    print(leaf.parent())
images: weakref.WeakValueDictionary[str, Node] = weakref.WeakValueDictionary()
images["root"] = root
seen = weakref.WeakSet([root, leaf])
view = weakref.proxy(root)
print(view.name, len(images), len(seen))
end = weakref.finalize(root, print, "root is gone")
del root
print(len(images), len(seen), end.alive, leaf.parent is not None and leaf.parent() is None)

# === webbrowser
import os
import webbrowser

os.environ["BROWSER"] = "echo %s"
if webbrowser.open("https://example.org/"):
    print("shown", flush=True)

# === wsgiref
import wsgiref

print(wsgiref.__name__)

# === xml
from xml.parsers import expat

try:
    expat.ParserCreate().Parse("<a></b>", True)
except expat.ExpatError as error:
    print(error, error.lineno, error.offset)

# === xml.dom
import xml.dom
from xml.dom import Node

try:
    raise xml.dom.NotFoundErr("nothing there")
except xml.dom.DOMException as error:
    print(error, error.code == xml.dom.NOT_FOUND_ERR, Node.ELEMENT_NODE)
print(xml.dom.getDOMImplementation().hasFeature("core", "2.0"))

# === xml.dom.NodeFilter
from xml.dom.NodeFilter import NodeFilter

print(NodeFilter.FILTER_ACCEPT, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT)

# === xml.dom.domreg
from xml.dom import domreg

maker = domreg.getDOMImplementation("minidom")
print(maker.createDocument(None, "note", None).toxml())

# === xml.dom.expatbuilder
from xml.dom import expatbuilder

document = expatbuilder.parseString("<a><!-- why --><b/></a>")
print(document.documentElement.toxml(), expatbuilder.FILTER_SKIP)

# === xml.dom.minicompat
from xml.dom import minicompat, minidom

items = minidom.parseString("<a><b/><c/></a>").documentElement.childNodes
print(isinstance(items, minicompat.NodeList), items.length, items.item(1) is items[1], items.item(2) is None)

# === xml.dom.minidom
from xml.dom import minidom

document = minidom.parseString('<shop><item price="3">Tea</item><item price="4">Milk</item></shop>')
for item in document.getElementsByTagName("item"):
    print(item.getAttribute("price"), item.firstChild.data if item.firstChild else "")
new = document.createElement("item")
new.setAttribute("price", "5")
new.appendChild(document.createTextNode("Salt & pepper"))
document.documentElement.appendChild(new)
print(document.toprettyxml(indent="  "))
root = minidom.Document()
root.appendChild(root.createElement("empty"))
print(root.toxml("utf-8"))

# === xml.dom.pulldom
from xml.dom import pulldom

events = pulldom.parseString('<shop><item price="3">Tea</item><item price="8">Milk</item></shop>')
for event, node in events:
    if event == pulldom.START_ELEMENT and node.tagName == "item" and int(node.getAttribute("price")) > 5:
        events.expandNode(node)
        print(node.toxml())

# === xml.dom.xmlbuilder
from xml.dom import minidom, xmlbuilder

builder = minidom.getDOMImplementation().createDOMBuilder(xmlbuilder.DOMImplementationLS.MODE_SYNCHRONOUS, None)
source = xmlbuilder.DOMInputSource()
source.stringData = "<a><b/></a>"
print(builder.canSetFeature("comments", 1), bool(builder.getFeature("namespaces")), source.stringData)

# === xml.etree
import io
import xml.etree.ElementTree
from xml.etree import ElementTree

tree = ElementTree.parse(io.StringIO("<notes><note day='1'>Tea</note></notes>"))
print([note.text for note in tree.findall("note")], xml.etree.ElementTree.iselement(tree.getroot()))

# === xml.etree.ElementInclude
import xml.etree.ElementTree as ET
from xml.etree import ElementInclude


def load(href: str, parse: str, encoding: str | None = None) -> ET.Element | str | None:
    return f"[{href}]"


tree = ET.fromstring(f'<a><i:include xmlns:i="{ElementInclude.XINCLUDE[1:-1]}" href="x" parse="text"/></a>')
ElementInclude.include(tree, load)
print(ET.tostring(tree))

# === xml.etree.ElementTree
import xml.etree.ElementTree as ET

root = ET.fromstring("<notes><note day='1'>Tea</note><note day='2'>Milk</note></notes>")
for note in root.iter("note"):
    print(note.get("day"), note.text)
found = root.find("note[@day='2']")
if found is not None:
    found.text = "Milk & honey"
    ET.SubElement(root, "note", day="3").text = "Bread"
ET.indent(root)
print(ET.tostring(root, encoding="unicode"))

# === xml.sax
import xml.sax


class Counts(xml.sax.ContentHandler):
    def __init__(self) -> None:
        super().__init__()
        self.names: list[str] = []

    def startElement(self, name: str, attrs: xml.sax.xmlreader.AttributesImpl) -> None:
        self.names.append(name)


counts = Counts()
xml.sax.parseString("<a><b/><b/></a>", counts)
print(counts.names)

# === xml.sax.expatreader
from xml.sax import ContentHandler
from xml.sax.expatreader import create_parser

parser = create_parser()
parser.setContentHandler(ContentHandler())
parser.feed("<a>")
parser.feed("</a>")
parser.close()
print(type(parser).__name__)

# === xml.sax.handler
import io
import xml.sax
from xml.sax.handler import ContentHandler, feature_namespaces


class Texts(ContentHandler):
    def characters(self, content: str) -> None:
        print(repr(content))


parser = xml.sax.make_parser()
parser.setFeature(feature_namespaces, False)
parser.setContentHandler(Texts())
parser.parse(io.StringIO("<a>one<b>two</b></a>"))

# === xml.sax.saxutils
import io
from xml.sax.saxutils import XMLGenerator, escape, quoteattr, unescape

print(escape("a < b & c"), unescape("a &lt; b &amp; c"), quoteattr('say "hi"'))
out = io.StringIO()
writer = XMLGenerator(out, "utf-8")
writer.startDocument()
writer.startElement("a", {"x": "1"})
writer.characters("<b>")
writer.endElement("a")
print(out.getvalue())

# === xml.sax.xmlreader
import io
import xml.sax
from xml.sax.xmlreader import AttributesImpl, InputSource

source = InputSource("some.xml")
source.setByteStream(io.BytesIO(b"<a>"))
try:
    xml.sax.parse(source, xml.sax.ContentHandler())
except xml.sax.SAXParseException as error:
    print(error, error.getLineNumber(), error.getColumnNumber())
print(AttributesImpl({"x": "1"}).getNames())

# === xmlrpc
import xmlrpc

print(xmlrpc.__name__)

# === zipfile
import io
import os
import tempfile
import zipfile

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "a.zip")
    with open(os.path.join(folder, "note.txt"), "w") as file:
        file.write("some text " * 20)
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.write(os.path.join(folder, "note.txt"), arcname="note.txt")
        archive.writestr("data/b.txt", "b")
    with zipfile.ZipFile(path) as archive:
        for info in archive.infolist():
            print(info.filename, info.file_size, info.compress_size)
        with archive.open("note.txt") as file:
            print(file.readline()[:9])
        archive.extractall(os.path.join(folder, "out"))
    print(sorted(os.listdir(os.path.join(folder, "out"))), zipfile.is_zipfile(path))

# === zlib
import zlib

print(zlib.crc32(b"abc"), zlib.decompress(zlib.compress(b"abc")))

# === zoneinfo
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError, available_timezones

start = datetime(2024, 3, 30, 12, 0, tzinfo=ZoneInfo("Europe/Berlin"))
print(start, start + timedelta(days=1), (start + timedelta(days=1)).astimezone(timezone.utc))
for name in ("America/New_York", "Asia/Tokyo", "UTC"):
    print(name, start.astimezone(ZoneInfo(name)).isoformat())
try:
    ZoneInfo("Mars/Base")
except ZoneInfoNotFoundError as error:
    print(error)
print("Asia/Tokyo" in available_timezones(), ZoneInfo("UTC").key)
