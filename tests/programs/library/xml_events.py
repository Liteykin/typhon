"""`xml.parsers.expat`: which functions are called for a document, where, and what is wrong with it."""

import io
import pyexpat
import xml
from typing import Callable
from xml.parsers import expat


class Watcher:
    """Notes everything that a parser finds, and where."""

    def __init__(self, separator: str | None = None, encoding: str | None = None) -> None:
        self.parser = expat.ParserCreate(encoding, separator)
        parser = self.parser
        parser.XmlDeclHandler = lambda version, encoding, alone: self.note("xml", version, encoding, alone)
        parser.StartElementHandler = lambda name, given: self.note("start", name, sorted(given.items()))
        parser.EndElementHandler = lambda name: self.note("end", name)
        parser.CharacterDataHandler = lambda text: self.note("text", text)
        parser.CommentHandler = lambda text: self.note("comment", text)
        parser.ProcessingInstructionHandler = lambda target, text: self.note("instruction", target, text)
        parser.StartCdataSectionHandler = lambda: self.note("cdata")
        parser.EndCdataSectionHandler = lambda: self.note("end of cdata")
        parser.StartNamespaceDeclHandler = lambda prefix, uri: self.note("space", prefix, uri)
        parser.EndNamespaceDeclHandler = lambda prefix: self.note("end of space", prefix)
        parser.StartDoctypeDeclHandler = lambda name, system, public, more: self.note(
            "doctype", name, system, public, more
        )
        parser.EndDoctypeDeclHandler = lambda: self.note("end of doctype")
        parser.EntityDeclHandler = lambda name, kind, value, base, system, public, notation: self.note(
            "entity", name, kind, value, base, system, public, notation
        )
        parser.NotationDeclHandler = lambda name, base, system, public: self.note(
            "notation", name, base, system, public
        )
        parser.AttlistDeclHandler = lambda element, name, kind, default, required: self.note(
            "attribute", element, name, kind, default, required
        )
        parser.SkippedEntityHandler = lambda name, kind: self.note("skipped", name, kind)

    def note(self, *parts: object) -> None:
        parser = self.parser
        print(parser.CurrentLineNumber, parser.CurrentColumnNumber, parser.CurrentByteIndex, *map(repr, parts))

    def read(self, *pieces: str | bytes) -> None:
        for at, piece in enumerate(pieces):
            try:
                print("->", self.parser.Parse(piece, at == len(pieces) - 1))
            except expat.ExpatError as error:
                print("error:", error, error.code, error.lineno, error.offset)
                return


DOCUMENTS = [
    '<?xml version="1.0"?>\n<a/>',
    '<?xml version="1.0" encoding="utf-8" standalone="yes"?><a>&lt;&#65;&#x42;</a>',
    "<a b=\"1\" c='2'>text<b/>more &amp; more\nlines\r\nof\rtext</a>\n",
    "<a><![CDATA[x]]y<z>\n]]></a>",
    "<a><!-- a comment --><?target some data?></a><!-- and after -->",
    '<!DOCTYPE a [<!ENTITY e "v<b>w</b>"><!ENTITY f "&e;&#38;g">]><a>&e;&f;</a>',
    '<!DOCTYPE a PUBLIC "-//X//Y" "http://s"><a>&nbsp;</a>',
    '<!DOCTYPE a SYSTEM "s" [<!ATTLIST a b CDATA "d" c (x|y) #REQUIRED d ID #IMPLIED e NMTOKENS #FIXED " q  r ">]>'
    '\n<a c="x" d=" 1  2 "/>',
    "<!DOCTYPE a [<!ELEMENT a (b,c?,(d|e)*)+><!ELEMENT b (#PCDATA|c)*><!ELEMENT c EMPTY><!ELEMENT d ANY>"
    '<!NOTATION n PUBLIC "p  q"><!NOTATION m SYSTEM "s"><!ENTITY u SYSTEM "f" NDATA n><!ENTITY x SYSTEM "e">]><a/>',
    '<x:a xmlns:x="u" x:b="1" b="2" xmlns="d"><c xmlns=""/><x:d/></x:a>',
    "<\u00e9>\u3042\U0001f600<b t='\u00e9'/></\u00e9>",
    '<a b="x\ny\r\nz\tw&#10;&#32;"/>',
    "",
    "text",
    "<a>",
    "<a></b>",
    "<a/><b/>",
    "<a b='1' b='2'/>",
    "<a b=1/>",
    "<a>&unknown;</a>",
    "<a>&#0;</a>",
    "<a>\x01</a>",
    "<a><b </a>",
    "<a>]]></a>",
    "<a b='<'/>",
    "<!-- a -- b --><a/>",
    " <?xml version='1.0'?><a/>",
    "<?xml version='1.0' encoding='utf-16'?><a/>",
    "<?xml encoding='utf-8'?><a/>",
    "<!DOCTYPE a [<!ENTITY e '&f;'><!ENTITY f '&e;'>]><a>&e;</a>",
    "<!DOCTYPE a [<!ENTITY e '<b>'>]><a>&e;</a>",
    "<p:a/>",
    "<a xmlns:p=''/>",
    "<a><![CDATA[x</a>",
]
for document in DOCUMENTS:
    print("==", repr(document))
    Watcher().read(document)
    Watcher(" ").read(document.encode())

print("== in pieces and encodings")
words = '<?xml version="1.0"?>\n<a b="\u00e9">\u3042 and\n<!--c-->\U0001f600</a>'
for size in (1, 7):
    data = words.encode()
    Watcher().read(*[data[at : at + size] for at in range(0, len(data), size)])
Watcher().read(words.encode("utf-16"))
Watcher().read('<?xml version="1.0" encoding="latin-1"?><a>\u00e9\u00fc</a>'.encode("latin-1"))
Watcher().read('<?xml version="1.0" encoding="cp1252"?><a>\u20ac</a>'.encode("cp1252"))
Watcher(encoding="iso-8859-1").read(b"<a>\xe9</a>")
Watcher().read(b"<a>\xe9</a>")
Watcher().read(b"\xef\xbb\xbf<a/>")

print("== the text that nobody handles")
for expands in (False, True):
    parser = expat.ParserCreate()
    rest: list[str] = []
    if expands:
        parser.DefaultHandlerExpand = rest.append
    else:
        parser.DefaultHandler = rest.append
    parser.StartElementHandler = lambda name, given: print(name, given)
    parser.Parse('<!DOCTYPE a [<!ENTITY e "v">]><a x="1">t&e;&#65;<!-- c --></a>\n', True)
    print(rest, parser.DefaultHandler is None, parser.DefaultHandlerExpand is None)

print("== joined text")
parser = pyexpat.ParserCreate()
parser.buffer_text = True
parser.buffer_size = 5
parser.CharacterDataHandler = lambda text: print(repr(text), parser.buffer_used, parser.CurrentColumnNumber)
parser.StartElementHandler = lambda name, given: print(name, given, parser.buffer_used)
parser.Parse("<a>ab&lt;cdefgh<!--x-->\u00e9\u00e9<b/>zz", False)
print(parser.buffer_used, parser.buffer_text, parser.buffer_size)
parser.buffer_text = False
parser.Parse("yy</a>", True)
for size in (0, -1, 2**40):
    try:
        parser.buffer_size = size
    except (ValueError, OverflowError) as error:
        print(error)

print("== other things about parsers")
parser = expat.ParserCreate()
print(parser.CurrentLineNumber, parser.CurrentColumnNumber, parser.CurrentByteIndex, parser.ErrorCode)
parser.SetBase("http://base")
print(parser.GetBase(), parser.namespace_prefixes, parser.ordered_attributes, parser.specified_attributes)
print(parser.SetParamEntityParsing(5), parser.SetParamEntityParsing(expat.XML_PARAM_ENTITY_PARSING_ALWAYS))
print(parser.GetReparseDeferralEnabled(), parser.SetReparseDeferralEnabled(False), parser.GetReparseDeferralEnabled())


def refer(names: str | None, base: str | None, system: str | None, public: str | None) -> int:
    print("refers to", names, base, system, public)
    return 0 if system == "bad" else 1


parser.ExternalEntityRefHandler = refer
parser.UnparsedEntityDeclHandler = lambda name, base, system, public, notation: print(
    name, base, system, public, notation
)
parser.Parse('<!DOCTYPE a [<!ENTITY u SYSTEM "s" NDATA n><!ENTITY x SYSTEM "y"><!ENTITY z SYSTEM "bad">]><a>&x;')
print(parser.SetParamEntityParsing(1))
try:
    parser.Parse("&z;</a>", True)
except pyexpat.error as error:
    print(error, parser.ErrorCode, parser.ErrorLineNumber, parser.ErrorColumnNumber, parser.ErrorByteIndex)

parser = expat.ParserCreate(namespace_separator="}")
parser.namespace_prefixes = True
parser.specified_attributes = True
parser.StartElementHandler = lambda name, given: print(name, given)
parser.Parse('<!DOCTYPE a [<!ATTLIST p:a b CDATA "d">]><p:a xmlns:p="u" p:c="1"/>', True)


def attempt(what: Callable[[], object]) -> None:
    try:
        print("ok", what())
    except (ValueError, RuntimeError, LookupError, expat.ExpatError) as error:
        print(type(error).__name__, error)


def fail(name: str) -> None:
    raise ValueError("this one fails for " + name)


attempt(lambda: parser.Parse("<b/>", True))
attempt(lambda: expat.ParserCreate("utf-8", "ab"))
attempt(lambda: expat.ParserCreate("x\0y"))
attempt(lambda: expat.ParserCreate("nope").Parse(b"<a/>", True))
attempt(lambda: expat.ParserCreate("nope").Parse("<a/>", True))
attempt(lambda: expat.ParserCreate("utf-32").Parse(b"<a/>", True))
attempt(lambda: parser.SetBillionLaughsAttackProtectionActivationThreshold(-1))
attempt(lambda: parser.SetBillionLaughsAttackProtectionMaximumAmplification(0.5))
failing = expat.ParserCreate()
failing.EndElementHandler = fail
attempt(lambda: failing.Parse("<a>\n<b></b></a>", True))
print(failing.ErrorCode, failing.CurrentLineNumber, failing.CurrentColumnNumber)
attempt(lambda: failing.Parse("", True))
nested = expat.ParserCreate()
nested.StartElementHandler = lambda name, given: print(nested.Parse("x"))
attempt(lambda: nested.Parse("<a/>", True))
attempt(lambda: expat.ParserCreate().ParseFile(io.BytesIO(b"<a>\n" + b"<b/>" * 2000 + b"</a>")))
attempt(lambda: expat.ParserCreate().ParseFile(io.BytesIO(b"<a>\n" + b"<b/>" * 2000 + b"</b>")))

laughs = '<!DOCTYPE a [<!ENTITY e0 "ha">'
for level in range(1, 9):
    laughs += f'<!ENTITY e{level} "' + f"&e{level - 1};" * 10 + '">'
attempt(lambda: expat.ParserCreate().Parse(laughs + "]><a>&e3;</a>", True))
small = expat.ParserCreate()
small.SetBillionLaughsAttackProtectionActivationThreshold(1000)
try:
    small.Parse(laughs + "]><a>&e5;</a>", True)
except expat.ExpatError as error:
    print(expat.ErrorString(error.code))

print("== tables")
print(expat.errors.codes[expat.errors.XML_ERROR_SYNTAX], expat.errors.messages[3], len(expat.errors.codes))
print(expat.model.XML_CTYPE_SEQ, expat.model.XML_CQUANT_PLUS, expat.ErrorString(0), expat.ErrorString(100))
print(expat.native_encoding, expat.version_info[0], expat.EXPAT_VERSION[:6], expat.features[0])
print(expat.ExpatError is expat.error, expat.ExpatError.__module__, repr(expat.ExpatError("a")))
for name in ("", "a", "a1", "1a", "-a", "p:a", "\u00e9", "a b", "\u0300", "a\u0300"):
    print(repr(name), xml.is_valid_name(name), end=" ")
print()
for text in ("", "a\n\t\r", "\0", "\x0b", "\ufffe", "\U0001f600", "\x7f"):
    print(repr(text), xml.is_valid_text(text), end=" ")
print()
