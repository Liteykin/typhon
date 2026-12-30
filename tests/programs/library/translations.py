"""Messages in the language of the user: files, plural forms, contexts, and what is broken."""

import gettext
import io
import os
import struct
import tempfile
from collections.abc import Callable
from gettext import GNUTranslations, NullTranslations


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", repr(work()))
    except Exception as error:
        print(type(error).__name__, error)


show(lambda: _("nobody has installed it"))

forms = [
    "n", "0", "n!=1", "n==1?0:1", "", "(n", "n)", "n n", "1 2", "a", "n+", "!n", "!!n", "-n", "n-1", "n?1", "n:1", "n?1:",
    "n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2", "n$", "n==1==0", "n<2<3", "n%0",
    "n/2", "n*2+1", "1 ? 2 : 3 ? 4 : 5", "n||0", "n|1", "n&&1&&2", "n=1", "00", "08", "n,1", "nn", " n ", "n\n", "n;",
    "!n==0", "!(n==0)", "n ? n ? 1 : 2 : 3", "1?2:3:4", "12n", "n12", "(n)(n)", "()", "+n", "n<=1>=2", "10%n", "n<1==0",
    "0==n<1", "!n+1", "-1", "(" * 20 + "n" + ")" * 20, "(" * 21 + "n" + ")" * 21, "n" + " " * 1000, "n?" * 21 + "n" + ":n" * 21,
    "(" * 15 + "n?" * 6 + "n" + ":n" * 6 + ")" * 15, "(" * 15 + "n?" * 7 + "n" + ":n" * 7 + ")" * 15, "2-1-1", "8/2/2", "n>=1<=n",
]
for form in forms:
    try:
        plural = gettext.c2py(form)
    except ValueError as error:
        print(repr(form)[:80], error)
        continue
    found: list[object] = []
    for n in (0, 1, 2, 3, 5, 11, 21, 100, -1):
        try:
            found.append(plural(n))
        except ZeroDivisionError as error:
            found.append(str(error))
    print(repr(form)[:80], found)


def compiled(messages: list[tuple[bytes, bytes]], sign: str = "<", magic: int = 0x950412DE, version: int = 0) -> bytes:
    ids = texts = b""
    places: list[tuple[int, int, int, int]] = []
    for name, text in messages:
        places.append((len(name), len(ids), len(text), len(texts)))
        ids += name + b"\0"
        texts += text + b"\0"
    first = 28 + 16 * len(messages)
    second = first + len(ids)
    order = "little" if sign == "<" else "big"
    head = [magic, version, len(messages), 28, 28 + 8 * len(messages), 0, 0]
    for size, start, _, _ in places:
        head += [size, first + start]
    for _, _, size, start in places:
        head += [size, second + start]
    return b"".join(number.to_bytes(4, "little" if order == "little" else "big") for number in head) + ids + texts


about = (
    "Project-Id-Version: x\nContent-Type: text/plain; charset=UTF-8\nPlural-Forms: nplurals=2; plural=n>1;\nX-A: b\n  more\n\n"
    "#-#-#-#-#  a  #-#-#-#-#\nBad\nK:v:w\n"
).encode()
data = compiled([
    (b"", about), (b"a", "ä".encode()), (b"one\0many", b"eins\0viele"), (b"c\x04a", b"ctx"),
    (b"c\x04one\0many", b"ceins\0cviele"), (b"empty", b""),
])
german = GNUTranslations(io.BytesIO(data))
print(german.info(), german.charset(), german.plural(5))
print(german.gettext("a"), german.gettext("zz"), german.gettext("one"), repr(german.gettext("empty")))
print([german.ngettext("one", "many", n) for n in (0, 1, 2)], german.ngettext("x", "y", 1), german.ngettext("x", "y", 2))
print(german.pgettext("c", "a"), german.pgettext("d", "a"), german.pgettext("c", "one"))
print([german.npgettext("c", "one", "many", n) for n in (0, 1, 2)], german.npgettext("d", "one", "many", 2))
print(GNUTranslations(io.BytesIO(compiled([(b"", about), (b"a", b"b")], ">"))).gettext("a"))

for file in [
    b"", b"abc", compiled([], magic=5), compiled([], version=2 << 16), compiled([], version=1 << 16), data[:-40], data[:20],
    data[:40], compiled([(b"a", "ä".encode())]), compiled([(b"", b"Content-Type: x"), (b"a", b"b")]),
    compiled([(b"", b"Plural-Forms: x"), (b"a", b"b")]), compiled([(b"a\0b\0c", b"x\0y")]), compiled([(b"a\0b", b"x\0y\0z")]),
    compiled([(b"", b"continued\n x\nA: 1\n 2")]), compiled([(b"", b"Plural-Forms: plural=n+; plural=n+;")]),
    compiled([(b"", b"Content-Type: text; charset=latin-1\n"), (b"\xe4", b"\xf6")]),
]:
    show(lambda: (GNUTranslations(io.BytesIO(file)).info(), GNUTranslations(io.BytesIO(file)).gettext("ä")))

plain = NullTranslations()
print(plain.info(), plain.charset(), plain.gettext("a"), plain.ngettext("a", "b", 1), plain.ngettext("a", "b", 2))
print(plain.pgettext("c", "a"), plain.npgettext("c", "a", "b", 7))
plain.add_fallback(german)
print(plain.gettext("a"), plain.ngettext("one", "many", 1), plain.pgettext("c", "a"), plain.npgettext("c", "one", "many", 7))

for name in ("LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"):
    os.environ.pop(name, None)
with tempfile.TemporaryDirectory() as folder:
    texts = {"de": data, "de_AT": compiled([(b"", about), (b"a", b"at")]), "fr": b"broken file"}
    for language, content in texts.items():
        os.makedirs(os.path.join(folder, language, "LC_MESSAGES"))
        with open(os.path.join(folder, language, "LC_MESSAGES", "app.mo"), "wb") as target:
            target.write(content)
    for wanted in (["de"], ["de_AT"], ["de_DE.UTF-8"], ["de_AT.UTF-8@euro"], ["it", "de_AT"], ["C", "de"], ["it"], []):
        path = gettext.find("app", folder, wanted)
        paths = gettext.find("app", folder, wanted, all=True)
        print(wanted, path and os.path.relpath(path, folder), [os.path.relpath(path, folder) for path in paths])
    austrian = gettext.translation("app", folder, ["de_AT"])
    print(austrian.gettext("a"), austrian.gettext("one"), austrian.ngettext("one", "many", 5))
    print(gettext.translation("app", folder, ["it"], fallback=True).gettext("a"))
    show(lambda: gettext.translation("app", folder, ["it"]))
    print(gettext.translation("app", folder, ["de"], class_=GNUTranslations).gettext("a"))
    try:
        gettext.translation("app", folder, ["fr"])
    except OSError as error:
        print(error.errno, error.strerror)
    show(lambda: gettext.find("app", folder) is None)
    os.environ["LANGUAGE"] = "it:de"
    print(gettext.translation("app", folder).gettext("a"))
    print(gettext.gettext("a"), gettext.ngettext("a", "b", 2), gettext.pgettext("c", "a"), gettext.npgettext("c", "a", "b", 2))
    print(gettext.textdomain(), gettext.textdomain("app"), gettext.textdomain(), gettext.bindtextdomain("app", folder) == folder)
    print(gettext.gettext("a"), gettext.ngettext("one", "many", 2), gettext.pgettext("c", "a"))
    print(gettext.npgettext("c", "one", "many", 2), gettext.dgettext("app", "a"), gettext.dgettext("other", "a"))
    print(gettext.dngettext("app", "one", "many", 2), gettext.dpgettext("app", "c", "a"))
    print(gettext.dnpgettext("app", "c", "one", "many", 1), gettext.bindtextdomain("app") == folder)
    gettext.install("app", folder)


def greet() -> str:
    return _("a") + _("other")


print(greet(), [_(word) for word in ("a", "b")])
german.install()
print(_("c\x04a"))
print(struct.calcsize("<I"))


def nothing_to_find() -> None:
    try:
        gettext.NullTranslations(io.BytesIO(b"nothing")).add_fallback(gettext.NullTranslations())
        print("fine")
    except Exception as error:
        print(error)
    first = gettext.NullTranslations()
    first.add_fallback(gettext.NullTranslations())
    first.add_fallback(gettext.NullTranslations())
    print(first.gettext("text"), first.ngettext("one", "many", 2))
    print(
        gettext.find("nothing", "/nowhere", ["de"], all=True), gettext.find("nothing", "/nowhere", ["de"], True),
        gettext.find("nothing", "/nowhere", ["de"]),
    )
    try:
        gettext.Catalog("nothing", "/nowhere", ["de"])
    except FileNotFoundError as error:
        print(error)
    print(gettext.Catalog("nothing", "/nowhere", ["de"], None, True).gettext("same"))


nothing_to_find()


def before_and_after_install() -> None:
    first, second, third = NullTranslations(io.BytesIO(b"left alone")), NullTranslations(), NullTranslations()
    first.add_fallback(second)
    first.add_fallback(third)
    print(first.info(), first.charset(), first.gettext("a"), first.ngettext("a", "b", 2), first.pgettext("c", "a"))
    try:
        print(_("before"))
    except NameError as error:
        print(error)
    first.install()
    print(_("after"))


before_and_after_install()
