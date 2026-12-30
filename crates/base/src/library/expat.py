# Reads XML as the library Expat does, with the same errors at the same places.
from builtins.bytes import _bytes_decode, _bytes_find, _bytes_startswith, _str_encode

def RefuseLater(allowed: bool, text: str) -> None: ...

_MESSAGES: tuple[str, ...] = (
    "",
    "out of memory",
    "syntax error",
    "no element found",
    "not well-formed (invalid token)",
    "unclosed token",
    "partial character",
    "mismatched tag",
    "duplicate attribute",
    "junk after document element",
    "illegal parameter entity reference",
    "undefined entity",
    "recursive entity reference",
    "asynchronous entity",
    "reference to invalid character number",
    "reference to binary entity",
    "reference to external entity in attribute",
    "XML or text declaration not at start of entity",
    "unknown encoding",
    "encoding specified in XML declaration is incorrect",
    "unclosed CDATA section",
    "error in processing external entity reference",
    "document is not standalone",
    "unexpected parser state - please send a bug report",
    "entity declared in parameter entity",
    "requested feature requires XML_DTD support in Expat",
    "cannot change setting once parsing has begun",
    "unbound prefix",
    "must not undeclare prefix",
    "incomplete markup in parameter entity",
    "XML declaration not well-formed",
    "text declaration not well-formed",
    "illegal character(s) in public id",
    "parser suspended",
    "parser not suspended",
    "parsing aborted",
    "parsing finished",
    "cannot suspend in external parameter entity",
    "reserved prefix (xml) must not be undeclared or bound to another namespace name",
    "reserved prefix (xmlns) must not be declared or undeclared",
    "prefix must not be bound to one of the reserved namespace names",
    "invalid argument",
    "a successful prior call to function XML_GetBuffer is required",
    "limit on input amplification factor (from DTD and entities) breached",
    "parser not started",
)
# The characters beyond ASCII that names can start with, and those that can only come after them,
# as the first and the last one of each range.
_STARTS: tuple[int, ...] = (
    0xc0, 0xd6, 0xd8, 0xf6, 0xf8, 0x131, 0x134, 0x13e, 0x141, 0x148, 0x14a, 0x17e, 0x180, 0x1c3,
    0x1cd, 0x1f0, 0x1f4, 0x1f5, 0x1fa, 0x217, 0x250, 0x2a8, 0x2bb, 0x2c1, 0x386, 0x386, 0x388,
    0x38a, 0x38c, 0x38c, 0x38e, 0x3a1, 0x3a3, 0x3ce, 0x3d0, 0x3d6, 0x3da, 0x3da, 0x3dc, 0x3dc,
    0x3de, 0x3de, 0x3e0, 0x3e0, 0x3e2, 0x3f3, 0x401, 0x40c, 0x40e, 0x44f, 0x451, 0x45c, 0x45e,
    0x481, 0x490, 0x4c4, 0x4c7, 0x4c8, 0x4cb, 0x4cc, 0x4d0, 0x4eb, 0x4ee, 0x4f5, 0x4f8, 0x4f9,
    0x531, 0x556, 0x559, 0x559, 0x561, 0x586, 0x5d0, 0x5ea, 0x5f0, 0x5f2, 0x621, 0x63a, 0x641,
    0x64a, 0x671, 0x6b7, 0x6ba, 0x6be, 0x6c0, 0x6ce, 0x6d0, 0x6d3, 0x6d5, 0x6d5, 0x6e5, 0x6e6,
    0x905, 0x939, 0x93d, 0x93d, 0x958, 0x961, 0x985, 0x98c, 0x98f, 0x990, 0x993, 0x9a8, 0x9aa,
    0x9b0, 0x9b2, 0x9b2, 0x9b6, 0x9b9, 0x9dc, 0x9dd, 0x9df, 0x9e1, 0x9f0, 0x9f1, 0xa05, 0xa0a,
    0xa0f, 0xa10, 0xa13, 0xa28, 0xa2a, 0xa30, 0xa32, 0xa33, 0xa35, 0xa36, 0xa38, 0xa39, 0xa59,
    0xa5c, 0xa5e, 0xa5e, 0xa72, 0xa74, 0xa85, 0xa8b, 0xa8d, 0xa8d, 0xa8f, 0xa91, 0xa93, 0xaa8,
    0xaaa, 0xab0, 0xab2, 0xab3, 0xab5, 0xab9, 0xabd, 0xabd, 0xae0, 0xae0, 0xb05, 0xb0c, 0xb0f,
    0xb10, 0xb13, 0xb28, 0xb2a, 0xb30, 0xb32, 0xb33, 0xb36, 0xb39, 0xb3d, 0xb3d, 0xb5c, 0xb5d,
    0xb5f, 0xb61, 0xb85, 0xb8a, 0xb8e, 0xb90, 0xb92, 0xb95, 0xb99, 0xb9a, 0xb9c, 0xb9c, 0xb9e,
    0xb9f, 0xba3, 0xba4, 0xba8, 0xbaa, 0xbae, 0xbb5, 0xbb7, 0xbb9, 0xc05, 0xc0c, 0xc0e, 0xc10,
    0xc12, 0xc28, 0xc2a, 0xc33, 0xc35, 0xc39, 0xc60, 0xc61, 0xc85, 0xc8c, 0xc8e, 0xc90, 0xc92,
    0xca8, 0xcaa, 0xcb3, 0xcb5, 0xcb9, 0xcde, 0xcde, 0xce0, 0xce1, 0xd05, 0xd0c, 0xd0e, 0xd10,
    0xd12, 0xd28, 0xd2a, 0xd39, 0xd60, 0xd61, 0xe01, 0xe2e, 0xe30, 0xe30, 0xe32, 0xe33, 0xe40,
    0xe45, 0xe81, 0xe82, 0xe84, 0xe84, 0xe87, 0xe88, 0xe8a, 0xe8a, 0xe8d, 0xe8d, 0xe94, 0xe97,
    0xe99, 0xe9f, 0xea1, 0xea3, 0xea5, 0xea5, 0xea7, 0xea7, 0xeaa, 0xeab, 0xead, 0xeae, 0xeb0,
    0xeb0, 0xeb2, 0xeb3, 0xebd, 0xebd, 0xec0, 0xec4, 0xf40, 0xf47, 0xf49, 0xf69, 0x10a0, 0x10c5,
    0x10d0, 0x10f6, 0x1100, 0x1100, 0x1102, 0x1103, 0x1105, 0x1107, 0x1109, 0x1109, 0x110b, 0x110c,
    0x110e, 0x1112, 0x113c, 0x113c, 0x113e, 0x113e, 0x1140, 0x1140, 0x114c, 0x114c, 0x114e, 0x114e,
    0x1150, 0x1150, 0x1154, 0x1155, 0x1159, 0x1159, 0x115f, 0x1161, 0x1163, 0x1163, 0x1165, 0x1165,
    0x1167, 0x1167, 0x1169, 0x1169, 0x116d, 0x116e, 0x1172, 0x1173, 0x1175, 0x1175, 0x119e, 0x119e,
    0x11a8, 0x11a8, 0x11ab, 0x11ab, 0x11ae, 0x11af, 0x11b7, 0x11b8, 0x11ba, 0x11ba, 0x11bc, 0x11c2,
    0x11eb, 0x11eb, 0x11f0, 0x11f0, 0x11f9, 0x11f9, 0x1e00, 0x1e9b, 0x1ea0, 0x1ef9, 0x1f00, 0x1f15,
    0x1f18, 0x1f1d, 0x1f20, 0x1f45, 0x1f48, 0x1f4d, 0x1f50, 0x1f57, 0x1f59, 0x1f59, 0x1f5b, 0x1f5b,
    0x1f5d, 0x1f5d, 0x1f5f, 0x1f7d, 0x1f80, 0x1fb4, 0x1fb6, 0x1fbc, 0x1fbe, 0x1fbe, 0x1fc2, 0x1fc4,
    0x1fc6, 0x1fcc, 0x1fd0, 0x1fd3, 0x1fd6, 0x1fdb, 0x1fe0, 0x1fec, 0x1ff2, 0x1ff4, 0x1ff6, 0x1ffc,
    0x2126, 0x2126, 0x212a, 0x212b, 0x212e, 0x212e, 0x2180, 0x2182, 0x3007, 0x3007, 0x3021, 0x3029,
    0x3041, 0x3094, 0x30a1, 0x30fa, 0x3105, 0x312c, 0x4e00, 0x9fa5, 0xac00, 0xd7a3,
)
_OTHERS: tuple[int, ...] = (
    0xb7, 0xb7, 0x2d0, 0x2d1, 0x300, 0x345, 0x360, 0x361, 0x387, 0x387, 0x483, 0x486, 0x591, 0x5a1,
    0x5a3, 0x5b9, 0x5bb, 0x5bd, 0x5bf, 0x5bf, 0x5c1, 0x5c2, 0x5c4, 0x5c4, 0x640, 0x640, 0x64b,
    0x652, 0x660, 0x669, 0x670, 0x670, 0x6d6, 0x6e4, 0x6e7, 0x6e8, 0x6ea, 0x6ed, 0x6f0, 0x6f9,
    0x901, 0x903, 0x93c, 0x93c, 0x93e, 0x94d, 0x951, 0x954, 0x962, 0x963, 0x966, 0x96f, 0x981,
    0x983, 0x9bc, 0x9bc, 0x9be, 0x9c4, 0x9c7, 0x9c8, 0x9cb, 0x9cd, 0x9d7, 0x9d7, 0x9e2, 0x9e3,
    0x9e6, 0x9ef, 0xa02, 0xa02, 0xa3c, 0xa3c, 0xa3e, 0xa42, 0xa47, 0xa48, 0xa4b, 0xa4d, 0xa66,
    0xa71, 0xa81, 0xa83, 0xabc, 0xabc, 0xabe, 0xac5, 0xac7, 0xac9, 0xacb, 0xacd, 0xae6, 0xaef,
    0xb01, 0xb03, 0xb3c, 0xb3c, 0xb3e, 0xb43, 0xb47, 0xb48, 0xb4b, 0xb4d, 0xb56, 0xb57, 0xb66,
    0xb6f, 0xb82, 0xb83, 0xbbe, 0xbc2, 0xbc6, 0xbc8, 0xbca, 0xbcd, 0xbd7, 0xbd7, 0xbe7, 0xbef,
    0xc01, 0xc03, 0xc3e, 0xc44, 0xc46, 0xc48, 0xc4a, 0xc4d, 0xc55, 0xc56, 0xc66, 0xc6f, 0xc82,
    0xc83, 0xcbe, 0xcc4, 0xcc6, 0xcc8, 0xcca, 0xccd, 0xcd5, 0xcd6, 0xce6, 0xcef, 0xd02, 0xd03,
    0xd3e, 0xd43, 0xd46, 0xd48, 0xd4a, 0xd4d, 0xd57, 0xd57, 0xd66, 0xd6f, 0xe31, 0xe31, 0xe34,
    0xe3a, 0xe46, 0xe4e, 0xe50, 0xe59, 0xeb1, 0xeb1, 0xeb4, 0xeb9, 0xebb, 0xebc, 0xec6, 0xec6,
    0xec8, 0xecd, 0xed0, 0xed9, 0xf18, 0xf19, 0xf20, 0xf29, 0xf35, 0xf35, 0xf37, 0xf37, 0xf39,
    0xf39, 0xf3e, 0xf3f, 0xf71, 0xf84, 0xf86, 0xf8b, 0xf90, 0xf95, 0xf97, 0xf97, 0xf99, 0xfad,
    0xfb1, 0xfb7, 0xfb9, 0xfb9, 0x20d0, 0x20dc, 0x20e1, 0x20e1, 0x3005, 0x3005, 0x302a, 0x302f,
    0x3031, 0x3035, 0x3099, 0x309a, 0x309d, 0x309e, 0x30fc, 0x30fe,
)

_SPACES = " \t\n\r"
_PLAIN = {"lt": "<", "gt": ">", "amp": "&", "quot": '"', "apos": "'"}
_XML = "http://www.w3.org/XML/1998/namespace"
_IN_URI = "%:/?#[]@!$&'()*+,;=-._~"
_XMLNS = "http://www.w3.org/2000/xmlns/"

# What a text ends with: nothing special, a character that XML doesn't allow, or a part of one that
# has several bytes, or two.
_ENDS, _BAD, _CUT, _HALF = 0, 1, 2, 3

# The part of a document that the next character belongs to.
_PROLOG, _CONTENT, _CDATA, _EPILOG = 0, 1, 2, 3

# Which step follows on which part of a declaration, and what the part means there. A space may come
# anywhere between two of them.
_STEPS: dict[str, tuple[str, str]] = {
    "first xml": ("prolog", "xml"),
    "prolog <!DOCTYPE": ("doctype", ""),
    "prolog start": ("content", ""),
    "doctype name": ("doctype id", "doctype name"),
    "doctype id [": ("inside", "doctype opens"),
    "doctype id >": ("after", "doctype ends"),
    "doctype id SYSTEM": ("doctype system", ""),
    "doctype id PUBLIC": ("doctype public", ""),
    "doctype public literal": ("doctype system", "doctype public"),
    "doctype system literal": ("doctype last", "doctype system"),
    "doctype last [": ("inside", "doctype opens"),
    "doctype last >": ("after", "doctype ends"),
    "doctype end >": ("after", "doctype ends"),
    "after start": ("content", ""),
    "inside ]": ("doctype end", ""),
    "inside %name": ("inside", "parameter"),
    "inside <!ENTITY": ("entity", ""),
    "inside <!ATTLIST": ("attlist", ""),
    "inside <!ELEMENT": ("element", ""),
    "inside <!NOTATION": ("notation", ""),
    "end >": ("inside", ""),
    "entity %": ("parameter", ""),
    "entity name": ("entity value", "entity name"),
    "entity value literal": ("end", "entity value"),
    "entity value SYSTEM": ("entity system", ""),
    "entity value PUBLIC": ("entity public", ""),
    "entity public literal": ("entity system", "entity public"),
    "entity system literal": ("entity last", "entity system"),
    "entity last >": ("inside", "entity ends"),
    "entity last NDATA": ("entity notation", ""),
    "entity notation name": ("end", "entity notation"),
    "parameter name": ("parameter value", "parameter name"),
    "parameter value literal": ("end", "entity value"),
    "parameter value SYSTEM": ("parameter system", ""),
    "parameter value PUBLIC": ("parameter public", ""),
    "parameter public literal": ("parameter system", "entity public"),
    "parameter system literal": ("parameter last", "entity system"),
    "parameter last >": ("inside", "entity ends"),
    "notation name": ("notation id", "notation name"),
    "notation id SYSTEM": ("notation system", ""),
    "notation id PUBLIC": ("notation public", ""),
    "notation public literal": ("notation last", "notation public"),
    "notation system literal": ("end", "notation system"),
    "notation last literal": ("end", "notation system"),
    "notation last >": ("inside", "notation ends"),
    "attlist name": ("attribute", "attlist name"),
    "attlist prefixed": ("attribute", "attlist name"),
    "attribute >": ("inside", ""),
    "attribute name": ("attribute type", "attribute name"),
    "attribute prefixed": ("attribute type", "attribute name"),
    "attribute type (": ("choice", ""),
    "attribute type NOTATION": ("notations", ""),
    "choice name": ("choices", "attribute choice"),
    "choice prefixed": ("choices", "attribute choice"),
    "choice nmtoken": ("choices", "attribute choice"),
    "choices |": ("choice", ""),
    "choices )": ("default", ""),
    "notations (": ("notation choice", ""),
    "notation choice name": ("notation choices", "attribute notation"),
    "notation choices |": ("notation choice", ""),
    "notation choices )": ("default", ""),
    "default #IMPLIED": ("attribute", "attribute implied"),
    "default #REQUIRED": ("attribute", "attribute required"),
    "default #FIXED": ("fixed", ""),
    "default literal": ("attribute", "attribute default"),
    "fixed literal": ("attribute", "attribute fixed"),
    "element name": ("model", "element name"),
    "element prefixed": ("model", "element name"),
    "model EMPTY": ("end", "element model"),
    "model ANY": ("end", ""),
    "model (": ("group first", "group opens first"),
    "group first #PCDATA": ("mixed", "element model"),
    "group first (": ("group", "group opens"),
    "group (": ("group", "group opens"),
    "mixed )": ("end", ""),
    "mixed )*": ("end", ""),
    "mixed |": ("mixed name", ""),
    "mixed name name": ("mixed names", ""),
    "mixed name prefixed": ("mixed names", ""),
    "mixed names )*": ("end", ""),
    "mixed names |": ("mixed name", ""),
    "group next ,": ("group", "group sequence"),
    "group next |": ("group", "group choice"),
}
_WORDS = {
    "doctype id": "SYSTEM PUBLIC",
    "entity value": "SYSTEM PUBLIC",
    "parameter value": "SYSTEM PUBLIC",
    "entity last": "NDATA",
    "notation id": "SYSTEM PUBLIC",
    "attribute type": "NOTATION",
    "model": "EMPTY ANY",
}
_TYPES = ("CDATA", "ID", "IDREF", "IDREFS", "ENTITY", "ENTITIES", "NMTOKEN", "NMTOKENS")

def _error_text(code: int) -> str:
    return _MESSAGES[code] if 0 < code < len(_MESSAGES) else ""

# Whether names can have this character, or start with it.
def _is_named(letter: str, is_first: bool) -> bool:
    if letter < "\x80":
        return letter in "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_" or (
            not is_first and letter in "0123456789-."
        )
    code = ord(letter)
    return _is_within(code, _STARTS) or (not is_first and _is_within(code, _OTHERS))

def _is_within(code: int, ranges: tuple[int, ...]) -> bool:
    low, high = 0, len(ranges)
    while low < high:
        middle = (low + high) // 2
        if ranges[middle] <= code:
            low = middle + 1
        else:
            high = middle
    return low % 2 == 1 or low > 0 and ranges[low - 1] == code

def _is_letter(letter: str) -> bool:
    return "a" <= letter <= "z" or "A" <= letter <= "Z"

def _is_after_word(parts: list[str]) -> bool:
    return len(parts) > 0 and not parts[-1].endswith(" ")

# The first character that no document can have, or the end.
def _allowed(text: str) -> int:
    at = 0
    for letter in text:
        if letter < " " and letter not in "\t\n\r" or letter == "\ufffe" or letter == "\uffff":
            return at
        at += 1
    return at

# Whether markup can need this character.
def _is_markup(letter: str) -> bool:
    return letter in _SPACES or " " < letter <= "~" and letter not in "$@\\^`{}~"

def _lines_as_one(text: str) -> str:
    return text.replace("\r\n", "\n").replace("\r", "\n") if "\r" in text else text

# Whether these first bytes can be those of a declaration.
def _can_declare(start: bytes) -> bool:
    return b"<?xml".startswith(start[:5]) and (len(start) < 6 or start[5] in b" \t\r\n")

# The character of a reference such as `&#65;` without its marks, if there is one.
def _numbered(digits: str) -> str | None:
    base = 10
    if digits.startswith("x"):
        base, digits = 16, digits[1:]
    code = 0
    for digit in digits:
        code = code * base + int(digit, base)
        if code > 0x10FFFF:
            return None
    if code < 32 and code not in (9, 10, 13) or 0xD800 <= code < 0xE000 or code in (0xFFFE, 0xFFFF):
        return None
    return chr(code)

class _Broken(Exception):
    def __init__(self, code: int, place: int) -> None:
        super().__init__(code)
        self.code = code
        self.place = place

# The text so far ends within something.
class _Unfinished(Exception):
    pass

class _Entity:
    def __init__(self, name: str, is_parameter: bool, is_outside: bool) -> None:
        self.name = name
        self.is_parameter = is_parameter
        self.is_outside = is_outside
        self.value: str | None = None
        self.system: str | None = None
        self.public: str | None = None
        self.notation: str | None = None
        self.is_open = False

# An attribute that the document declares for an element.
class _Declared:
    def __init__(self, name: str, is_text: bool, value: str | None) -> None:
        self.name = name
        self.is_text = is_text
        self.value = value

# A text that is read: the document, or what an entity stands for.
class _Source:
    def __init__(self, text: str, entity: _Entity | None, depth: int) -> None:
        self.text = text
        self.at = 0
        self.stop = len(text)
        self.ends = _ENDS
        self.entity = entity
        self.depth = depth
        self.ampersand = -1

# Reads XML, and calls a method for each part of it. Those that give False leave the part to `_other`.
class _Reader:
    def __init__(self, encoding: str | None, between: str | None) -> None:
        self._told = encoding
        self._encoding = "utf-8"
        self._letters = ""
        self._is_known = False
        self._bytes = b""
        # Between the name of a namespace and one in it. Without it, there are no namespaces.
        self._between = between
        self._with_prefixes = False
        self._in_lines = False
        self._expands = True
        self._parameters = 0
        self._now = _Source("", None, 0)
        self._sources: list[_Source] = []
        self._is_last = False
        self._part = _PROLOG
        self._step = "first"
        self._tags: list[str] = []
        self._names: list[str] = []
        self._spaces: dict[str, str | None] = {"xml": _XML}
        self._changed: list[list[tuple[str, str | None]]] = []
        self._entities: dict[str, _Entity] = {}
        self._parameter_entities: dict[str, _Entity] = {}
        self._declared: dict[str, list[_Declared]] = {}
        self._has_parameters = False
        self._is_alone = False
        self._is_followed = True
        # Where the current part starts in the document, and a place whose line is known.
        self._event = 0
        self._event_end = 0
        self._place = 0
        self._line = 1
        self._column = 0
        # The line and the column where the current piece starts.
        self._first = (1, 0)
        self._error = 0
        self._cut = _ENDS
        self._value_at = -1
        self._target = ""
        self._declares = ""
        self._tried = 0
        self._defers = True
        # How many bytes are read and forgotten, and how many characters entities have added.
        self._passed = 0
        self._added = 0
        self._most = 8388608
        self._factor = 100.0
        # The declaration that is being read.
        self._name = ""
        self._system: str | None = None
        self._public: str | None = None
        self._is_opened = False
        self._entity: _Entity | None = None
        self._element = ""
        self._attribute = ""
        self._type = ""
        self._groups: list[str] = []

    # What a document consists of.
    def _xml(self, version: str, encoding: str | None, is_alone: int) -> bool:
        return False

    def _opens(self, name: str, attributes: list[tuple[str, str]], specified: int) -> bool:
        return False

    def _closes(self, name: str) -> bool:
        return False

    def _text(self, text: str) -> bool:
        return False

    def _comment(self, text: str) -> bool:
        return False

    def _instruction(self, target: str, text: str) -> bool:
        return False

    def _starts_cdata(self) -> bool:
        return False

    def _ends_cdata(self) -> bool:
        return False

    def _starts_space(self, prefix: str | None, uri: str | None) -> None:
        pass

    def _ends_space(self, prefix: str | None) -> None:
        pass

    def _starts_doctype(self, name: str, system: str | None, public: str | None, has_more: bool) -> bool:
        return False

    def _ends_doctype(self) -> bool:
        return False

    def _declares_entity(self, entity: _Entity) -> bool:
        return False

    def _declares_notation(self, name: str, system: str | None, public: str | None) -> bool:
        return False

    def _declares_attribute(
        self, element: str, name: str, kind: str, default: str | None, is_required: bool
    ) -> bool:
        return False

    def _declares_element(self, name: str) -> bool:
        return False

    # What is in the element that was declared last: `EMPTY`, a `(`, or `#PCDATA` after that.
    def _holds(self, model: str) -> None: pass

    def _skips(self, name: str, is_parameter: bool) -> bool:
        return False

    # A reference to an entity in another file. Nobody reads it with 0, and -1 leaves it to `_other`.
    def _refers(self, names: str | None, system: str | None, public: str | None) -> int:
        return -1

    # Whether somebody handles this kind of declaration, so that `_other` doesn't get its text.
    def _wants(self, declares: str) -> bool:
        return False

    def _other(self, text: str) -> None:
        pass

    # Reads the next piece of a document for a program, whose own functions can fail.
    def _take(self, data: str | bytes | bytearray, is_last: bool) -> None:
        if self._error in (35, 36):
            self._error = 36
            raise _Broken(36, 0)
        if self._error:
            # Each further piece fails like the first one, as if its text came once more.
            self._where()
            lines, columns = self._line - self._first[0], self._column - self._first[1]
            self._first = (self._line, 0 if lines else self._column)
            self._line += lines
            self._column += 0 if lines else columns
            raise _Broken(self._error, self._event)
        self._move((self._sources[0] if self._sources else self._now).at)
        self._first = (self._line, self._column)
        try:
            if isinstance(data, str):
                self._feed_text(data, is_last)
            else:
                self._feed_bytes(bytes(data), is_last)
        except _Broken:
            raise
        except Exception:
            self._error = 35
            if not self._sources:
                self._event = self._now.at
            self._event_end = 0
            raise
        if is_last:
            self._error = 36

    # The text comes in pieces of any size.
    def _feed_text(self, text: str, is_last: bool) -> None:
        self._told = "utf-8"
        self._is_known = True
        self._feed(text, is_last)

    def _feed(self, text: str, is_last: bool) -> None:
        now = self._sources[0] if self._sources else self._now
        if now.at > 0:
            self._move(now.at)
            self._passed += self._size_of(now.text[:now.at])
            now.text = now.text[now.at:]
            self._place -= now.at
            self._event -= now.at
            now.stop -= now.at
            now.at = 0
        self._is_last = is_last
        if text:
            start = len(now.text)
            now.text += text
            if now.ends == _ENDS:
                now.stop = start + _allowed(text)
                if now.stop < len(now.text):
                    now.ends = _BAD
        now.ampersand = -1
        if self._is_deferred(is_last):
            return
        try:
            self._read()
        except _Broken as error:
            self._error = error.code
            if not self._sources:
                self._event = error.place
            raise
        self._tried = 0 if now.at else self._waiting()

    # The number of bytes that nobody has read yet.
    def _waiting(self) -> int:
        now = self._sources[0] if self._sources else self._now
        return self._size_of(now.text[now.at:]) + len(self._bytes)

    def _size_of(self, text: str) -> int:
        encoding = self._encoding
        if not self._letters and (encoding == "utf-8" or encoding.startswith("utf-16")):
            return len(text.encode(encoding, "surrogatepass"))
        return len(text)

    # Entities in entities can stand for a text without an end.
    def _add_size(self, size: int) -> None:
        self._added += size
        read = self._passed + (self._sources[0] if self._sources else self._now).at
        if self._added + read > self._most and self._added + read > self._factor * max(read, 1):
            raise self._broken(43, self._event)

    # The line, the column and the byte where the current part starts.
    def _where(self) -> tuple[int, int, int]:
        at = self._event_end or self._event
        self._move(at)
        now = self._sources[0] if self._sources else self._now
        return self._line, self._column, self._passed + self._size_of(now.text[:at])

    # Something long that comes in small pieces is only tried again once there is twice as much.
    def _is_deferred(self, is_last: bool) -> bool:
        return self._tried > 0 and self._defers and not is_last and self._waiting() < 2 * self._tried

    def _feed_bytes(self, data: bytes, is_last: bool) -> None:
        self._bytes += data
        if self._is_deferred(is_last):
            return
        if not self._is_known:
            if not self._find_encoding(is_last):
                self._tried = len(self._bytes)
                return
            start = 3 if self._bytes[:3] == b"\xef\xbb\xbf" else 0
            if self._encoding == "utf-8" and self._told is None and _can_declare(self._bytes[start:start + 6]):
                # What this declares is about the bytes after it.
                end = self._bytes.find(b"?>") + 2
                if end < 2 and not is_last:
                    data = self._bytes
                    text = self._decoded(False)
                    if _allowed(text) == len(text):
                        self._bytes = data
                        self._tried = len(data)
                        return
                    self._feed(text, False)
                if end >= 2:
                    rest = self._bytes[end:]
                    self._bytes = self._bytes[:end]
                    first = self._decoded(True)
                    self._bytes = rest
                    self._is_known = True
                    self._tried = 0
                    self._feed(first, False)
            self._is_known = True
        self._feed(self._decoded(is_last), is_last)

    # The first bytes can tell which encoding it is, whatever somebody has said about it.
    def _find_encoding(self, is_last: bool) -> bool:
        start = self._bytes[:3]
        known = "utf-8" if self._told is None else self._codec_of(self._told, False)
        if known is None:
            self._letters = self._letters_of(self._told or "")
            if not self._letters:
                raise _Broken(18, 0)
            return True
        if start:
            if len(start) == 1 and start[0] in b"\xfe\xff\xef\0<" or start == b"\xef\xbb":
                if is_last:
                    raise _Broken(5, 0)
                return False
            first, second = start[0], start[1] if len(start) > 1 else 1
            if first == 0xFE and second == 0xFF or first == 0 and known != "utf-16-le":
                known = "utf-16-be"
            elif first == 0xFF and second == 0xFE or first != 0 and second == 0:
                known = "utf-16-le"
            elif start == b"\xef\xbb\xbf":
                known = "utf-8"
        self._encoding = known
        return len(start) > 0 or is_last

    # The encodings that Expat knows itself.
    def _codec_of(self, name: str, is_low: bool) -> str | None:
        return {
            "UTF-8": "utf-8",
            "ISO-8859-1": "latin-1",
            "US-ASCII": "ascii",
            "UTF-16": "utf-16-le" if is_low else "utf-16-be",
            "UTF-16LE": "utf-16-le",
            "UTF-16BE": "utf-16-be",
        }.get(name.upper())

    # Any other one has a character for each byte.
    def _letters_of(self, name: str) -> str:
        letters = bytes(range(256)).decode(name, "replace")
        if len(letters) != 256:
            raise ValueError("multi-byte encodings are not supported")
        for code in range(256):
            letter = chr(code)
            if letters[code] != letter and (_is_markup(letter) or _is_markup(letters[code])):
                return ""
        return letters.replace("\ufffd", "\0")

    # The bytes as text, up to those that are no text, or that need more of them.
    def _decoded(self, is_last: bool) -> str:
        data, encoding = self._bytes, self._encoding
        self._bytes = b""
        if self._letters:
            return "".join([self._letters[byte] for byte in data])
        try:
            return data.decode(encoding)
        except UnicodeDecodeError as error:
            text, rest = data[:error.start].decode(encoding), data[error.start:]
        if encoding == "utf-8":
            first = rest[0]
            size = 0 if first < 0xC0 or first > 0xF4 else 2 if first < 0xE0 else 3 if first < 0xF0 else 4
            ends = _CUT if len(rest) < size else _BAD
        elif encoding.startswith("utf-16"):
            high = rest[-1] if encoding == "utf-16-le" else rest[0]
            ends = _HALF if len(rest) == 1 else _CUT if len(rest) < 4 and 0xD8 <= high < 0xDC else _BAD
        else:
            ends = _BAD
        if ends == _BAD:
            # Nobody reads the rest, but it counts as something that waits.
            return text + "\0" * len(rest)
        if is_last:
            self._cut = ends
        else:
            self._bytes = rest
        return text

    # The line and column of a place in the document.
    def _move(self, to: int) -> None:
        text = self._sources[0].text if self._sources else self._now.text
        at = self._place
        if to <= at:
            return
        last = text.rfind("\n", at, to)
        self._line += text.count("\n", at, to)
        if "\r" in text:
            last = max(last, text.rfind("\r", at, to))
            self._line += text.count("\r", at, to) - text.count("\r\n", at, to)
        self._column = to - last - 1 if last >= 0 else self._column + to - at
        self._place = to

    def _read(self) -> None:
        try:
            while True:
                now = self._now
                if not self._sources:
                    self._event = now.at
                if now.at >= now.stop and now.ends == _ENDS:
                    if not self._end():
                        return
                elif self._part == _CONTENT:
                    self._read_content(now, now.at)
                elif self._part == _CDATA:
                    self._read_cdata(now, now.at)
                elif self._part == _PROLOG:
                    self._read_prolog(now, now.at)
                else:
                    self._read_epilog(now, now.at)
        except _Unfinished:
            pass

    # Goes on after the end of a text, or gives False if the document needs more or is complete.
    def _end(self) -> bool:
        now = self._now
        if self._sources:
            if self._part == _CDATA:
                raise self._broken(20, now.at)
            if self._part == _CONTENT and len(self._tags) != now.depth:
                raise self._broken(13, now.at)
            entity = now.entity
            if entity is not None:
                entity.is_open = False
            self._now = self._sources.pop()
            return True
        if self._is_last:
            if self._part == _CDATA and self._cut != _CUT:
                raise _Broken(20, now.at)
            if self._cut:
                raise _Broken(6 if self._cut == _CUT else 5, now.at)
            if self._part != _EPILOG:
                raise _Broken(3, now.at)
        return False

    def _broken(self, code: int, place: int) -> _Broken:
        return _Broken(code, self._event if self._sources else place)

    # What is wrong at the end of the text, where a part of the document isn't complete.
    def _short(self) -> Exception:
        now = self._now
        if self._value_at >= 0:
            return self._broken(4, self._value_at)
        if now.ends == _BAD:
            return self._broken(4, now.stop)
        if not self._is_last and not self._sources:
            return _Unfinished()
        return self._broken(6 if self._cut == _CUT and not self._sources else 5, now.at)

    def _letter(self, at: int) -> str:
        if at >= self._now.stop:
            raise self._short()
        return self._now.text[at]

    def _wrong(self, at: int) -> _Broken:
        return self._broken(4, at)

    def _find(self, wanted: str, at: int) -> int:
        found = self._now.text.find(wanted, at, self._now.stop)
        if found < 0:
            raise self._short()
        return found

    def _after_spaces(self, at: int) -> int:
        text, stop = self._now.text, self._now.stop
        while at < stop and text[at] in _SPACES:
            at += 1
        return at

    # The end of a name that starts here. In namespaces, one ":" can separate two parts of it.
    def _name_end(self, at: int, has_parts: bool) -> int:
        if not self._starts_name(at):
            raise self._wrong(at)
        text, stop = self._now.text, self._now.stop
        has_colon = False
        at += 1
        while at < stop:
            letter = text[at]
            if letter == ":" and (self._between is None or has_parts and not has_colon):
                has_colon = True
                if self._between is not None and not self._starts_name(at + 1):
                    raise self._wrong(at + 1)
            elif not _is_named(letter, False):
                return at
            at += 1
        raise self._short()

    def _starts_name(self, at: int) -> bool:
        letter = self._letter(at)
        return _is_named(letter, True) or letter == ":" and self._between is None

    # The end of a reference, whose "&" is before this place.
    def _reference_end(self, at: int) -> int:
        if self._letter(at) != "#":
            end = self._name_end(at, False)
        else:
            digits = "0123456789"
            end = at + 1
            if self._letter(end) == "x":
                digits = "0123456789abcdefABCDEF"
                end += 1
            first = end
            while self._letter(end) in digits:
                end += 1
            if end == first:
                raise self._wrong(end)
        if self._letter(end) != ";":
            raise self._wrong(end)
        return end + 1

    def _read_content(self, now: _Source, at: int) -> None:
        text = now.text
        letter = self._letter(at)
        if letter == "<":
            letter = self._letter(at + 1)
            if letter == "/":
                self._read_end_tag(at)
            elif letter == "!":
                self._read_marked(at)
            elif letter == "?":
                self._read_instruction(at)
            else:
                self._read_start_tag(at)
        elif letter == "&":
            self._read_reference(at)
        else:
            self._read_text(now, at)

    def _read_text(self, now: _Source, at: int) -> None:
        text = now.text
        end = text.find("<", at, now.stop)
        if end < 0:
            end = now.stop
        if now.ampersand < at:
            now.ampersand = text.find("&", at, now.stop)
            if now.ampersand < 0:
                now.ampersand = now.stop
        end = min(end, now.ampersand)
        if self._in_lines:
            end = self._line_end(at, end)
        wrong = text.find("]]>", at, end)
        if wrong >= 0:
            raise self._wrong(wrong + 2)
        if end == now.stop and now.ends == _ENDS and not self._is_last and not self._sources:
            # These need the characters after them.
            if text[end - 1] in "\r]" and not self._bytes:
                end -= 2 if end - 2 >= at and text[end - 2:end] == "]]" else 1
                if end == at:
                    raise _Unfinished()
        now.at = end
        if not self._text(_lines_as_one(text[at:end])):
            self._other(text[at:end])
        if text[at:end] == "\r" and end == now.stop and now.ends == _ENDS and not self._sources:
            raise _Broken(3, at)

    # A line and its end come one after the other.
    def _line_end(self, at: int, end: int) -> int:
        text = self._now.text
        if self._letters or self._encoding != "utf-8":
            # Text in another encoding comes in pieces of at most this many bytes.
            end = min(end, at + 1024)
            while (over := len(text[at:end].encode()) - 1024) > 0:
                end -= (over + 3) // 4
        if text[at] == "\n":
            return at + 1
        if text[at] == "\r":
            return at + 2 if text.startswith("\n", at + 1) else at + 1
        for line_end in "\n\r":
            found = text.find(line_end, at, end)
            if found >= 0:
                end = found
        return end

    def _read_start_tag(self, at: int) -> None:
        now = self._now
        text = now.text
        end = self._name_end(at + 1, True)
        tag = text[at + 1:end]
        letter = self._letter(end)
        found: list[tuple[str, int, int, int]] = []
        is_empty = False
        while letter != ">":
            is_apart = letter in _SPACES
            if is_apart:
                end = self._after_spaces(end)
                letter = self._letter(end)
                if letter == ">":
                    break
            if letter == "/":
                if self._letter(end + 1) != ">":
                    raise self._wrong(end + 1)
                is_empty = True
                end += 1
                break
            if not is_apart:
                raise self._wrong(end)
            start = end
            end = self._name_end(start, True)
            name = text[start:end]
            end = self._after_spaces(end)
            if self._letter(end) != "=":
                raise self._wrong(end)
            end = self._after_spaces(end + 1)
            quote = self._letter(end)
            if quote != '"' and quote != "'":
                raise self._wrong(end)
            opened = end + 1
            end = self._value_end(opened, quote)
            found.append((name, start, opened, end))
            end += 1
            letter = self._letter(end)
        now.at = end + 1
        changed: list[tuple[str, str | None]] = []
        attributes, specified = self._attributes_of(tag, found, changed)
        name = tag if self._between is None else self._in_space(tag, True)
        is_wanted = self._opens(name, attributes, specified)
        if not is_empty:
            self._tags.append(tag)
            self._names.append(name)
            self._changed.append(changed)
        else:
            if is_wanted:
                self._event_end = end + 1
            is_wanted = self._closes(name) or is_wanted
            self._leave(changed)
            self._event_end = 0
            if not self._tags:
                self._part = _EPILOG
        if not is_wanted:
            self._other(text[at:end + 1])

    # The end of the value of an attribute, which has no "<" and only whole references.
    def _value_end(self, at: int, quote: str) -> int:
        text, stop = self._now.text, self._now.stop
        end = text.find(quote, at, stop)
        limit = end if end >= 0 else stop
        less = text.find("<", at, limit)
        while True:
            at = text.find("&", at, limit)
            if at < 0 or 0 <= less < at:
                break
            at = self._reference_end(at + 1)
        if less >= 0:
            raise self._wrong(less)
        if end < 0:
            raise self._short()
        return end

    # Their values, with those that the document declares, and how many it writes itself.
    def _attributes_of(
        self, tag: str, found: list[tuple[str, int, int, int]], changed: list[tuple[str, str | None]]
    ) -> tuple[list[tuple[str, str]], int]:
        attributes: list[tuple[str, str]] = []
        if not found and not self._declared:
            return attributes, 0
        declared = self._declared.get(tag, [])
        names: set[str] = set()
        has_parts = False
        for name, start, opened, end in found:
            if name in names:
                raise self._broken(8, start)
            names.add(name)
            is_text = True
            for one in declared:
                if one.name == name:
                    is_text = one.is_text
                    break
            value = self._now.text[opened:end]
            if not is_text or "&" in value or "\n" in value or "\t" in value or "\r" in value:
                value = self._value_of(opened, end, is_text)
            if self._between is None or not self._binds(name, value, changed):
                attributes.append((name, value))
                has_parts = has_parts or self._between is not None and ":" in name
        specified = len(attributes)
        for one in declared:
            if one.value is not None and one.name not in names:
                if self._between is None or not self._binds(one.name, one.value, changed):
                    attributes.append((one.name, one.value))
                    has_parts = has_parts or self._between is not None and ":" in one.name
        if has_parts:
            names.clear()
            for index, (name, value) in enumerate(attributes):
                if ":" in name:
                    name = self._in_space(name, False)
                    whole = name
                    if self._with_prefixes:
                        whole = name[:name.rfind(self._between or "")]
                    if whole in names:
                        raise self._broken(8, self._event)
                    names.add(whole)
                    attributes[index] = (name, value)
        return attributes, specified

    # The value of an attribute with its references and spaces replaced.
    def _value_of(self, at: int, end: int, is_text: bool) -> str:
        parts: list[str] = []
        self._add_value(at, end, parts, is_text)
        value = "".join(parts)
        return value if is_text else value.removesuffix(" ")

    def _add_value(self, at: int, end: int, parts: list[str], is_text: bool) -> None:
        now = self._now
        text, stop, ends = now.text, now.stop, now.ends
        now.stop = end
        now.ends = _ENDS
        while at < end:
            letter = text[at]
            start = at
            at += 1
            if letter == "&":
                self._value_at = start
                at = self._reference_end(at)
                self._value_at = -1
                name = text[start + 1:at - 1]
                if name.startswith("#"):
                    number = _numbered(name[1:])
                    if number is None:
                        raise self._broken(14, start)
                    if number != " " or is_text or _is_after_word(parts):
                        parts.append(number)
                elif name in _PLAIN:
                    parts.append(_PLAIN[name])
                else:
                    self._add_entity(name, parts, is_text, start)
            elif letter in _SPACES:
                if letter == "\r" and at < end and text[at] == "\n":
                    at += 1
                if is_text or _is_after_word(parts):
                    parts.append(" ")
            elif letter == "<":
                raise self._wrong(start)
            else:
                while at < end and text[at] not in "&< \t\r\n":
                    at += 1
                parts.append(text[start:at])
        now.stop = stop
        now.ends = ends

    def _add_entity(self, name: str, parts: list[str], is_text: bool, place: int) -> None:
        entity = self._entities.get(name)
        if self._part == _PROLOG:
            is_checked = not self._sources if self._is_alone else not self._has_parameters
        else:
            is_checked = not self._has_parameters or self._is_alone
        if entity is None:
            if is_checked:
                raise self._broken(11, self._event)
            return
        if is_checked and entity.is_outside:
            raise self._broken(24, self._event)
        if entity.is_open:
            raise self._broken(12, place)
        if entity.notation is not None:
            raise self._broken(15, place)
        if entity.value is None:
            raise self._broken(16, place)
        entity.is_open = True
        self._add_size(len(entity.value))
        self._sources.append(self._now)
        self._now = _Source(entity.value, entity, 0)
        self._add_value(0, len(entity.value), parts, is_text)
        self._now = self._sources.pop()
        entity.is_open = False

    # Whether an attribute is about a namespace, which then holds for the element.
    def _binds(self, name: str, uri: str, changed: list[tuple[str, str | None]]) -> bool:
        if name != "xmlns" and not name.startswith("xmlns:"):
            return False
        prefix = name[6:]
        at = self._event
        if not uri and prefix:
            raise self._broken(28, at)
        if prefix == "xmlns":
            raise self._broken(39, at)
        if (prefix == "xml") != (uri == _XML):
            raise self._broken(38 if prefix == "xml" else 40, at)
        if uri == _XMLNS:
            raise self._broken(40, at)
        between = self._between
        if between and between in uri and not (between.isascii() and (between.isalnum() or between in _IN_URI)):
            raise self._broken(2, at)
        changed.append((prefix, self._spaces.get(prefix)))
        self._spaces[prefix] = uri or None
        self._starts_space(prefix or None, uri or None)
        return True

    # A name with the name of its namespace before it.
    def _in_space(self, name: str, is_tag: bool) -> str:
        colon = name.find(":")
        prefix = name[:colon] if colon >= 0 else ""
        uri = self._spaces.get(prefix) if prefix or is_tag else None
        if uri is None:
            if prefix:
                raise self._broken(27, self._event)
            return name
        between = self._between or ""
        whole = uri + between + name[colon + 1:]
        return whole + between + prefix if prefix and self._with_prefixes and between else whole

    def _leave(self, changed: list[tuple[str, str | None]]) -> None:
        for prefix, uri in reversed(changed):
            self._ends_space(prefix or None)
            self._spaces[prefix] = uri

    def _read_end_tag(self, at: int) -> None:
        now = self._now
        text, name = now.text, self._tags[-1] if self._tags else ""
        end = at + 2 + len(name)
        if not name or not text.startswith(name + ">", at + 2) or end >= now.stop:
            end = self._name_end(at + 2, False) if self._between is None else self._any_name_end(at + 2)
            name = text[at + 2:end]
            end = self._after_spaces(end)
            if self._letter(end) != ">":
                raise self._wrong(end)
        if len(self._tags) == now.depth:
            raise self._broken(13, at)
        if name != self._tags[-1]:
            raise self._broken(7, at + 2)
        now.at = end + 1
        if not self._closes(self._names[-1]):
            self._other(text[at:end + 1])
        self._tags.pop()
        self._names.pop()
        self._leave(self._changed.pop())
        if not self._tags:
            self._part = _EPILOG

    # An end tag has to repeat the name, so it can have ":" anywhere but at the start.
    def _any_name_end(self, at: int) -> int:
        end = self._name_end(at, False)
        while self._letter(end) == ":" or _is_named(self._letter(end), False):
            end += 1
        return end

    # What starts with "<!" within an element.
    def _read_marked(self, at: int) -> None:
        now = self._now
        if self._letter(at + 2) == "-":
            return self._read_comment(at)
        if self._letter(at + 2) != "[":
            raise self._wrong(at + 2)
        for index, letter in enumerate("CDATA["):
            place = at + 3 + index
            if self._letter(place) != letter:
                raise self._short() if at + 9 > now.stop and now.ends == _ENDS else self._wrong(place)
        now.at = at + 9
        self._part = _CDATA
        if not self._starts_cdata():
            self._other("<![CDATA[")

    def _read_comment(self, at: int) -> None:
        now = self._now
        end = self._comment_end(at)
        now.at = end
        if not self._comment(_lines_as_one(now.text[at + 4:end - 3])):
            self._other(now.text[at:end])

    def _comment_end(self, at: int) -> int:
        if self._letter(at + 3) != "-":
            raise self._wrong(at + 3)
        end = self._find("--", at + 4)
        if self._letter(end + 2) != ">":
            raise self._wrong(end + 2)
        return end + 3

    def _read_cdata(self, now: _Source, at: int) -> None:
        text = now.text
        if text.startswith("]]>", at) and at + 2 < now.stop:
            now.at = at + 3
            self._part = _CONTENT
            if not self._ends_cdata():
                self._other("]]>")
            return
        self._letter(at)
        end = text.find("]]>", at, now.stop)
        if end < 0:
            end = now.stop
            if now.ends == _ENDS and text[end - 1] in "\r]":
                # These need the characters after them.
                end -= 2 if end - 2 >= at and text[end - 2:end] == "]]" else 1
                if end == at:
                    raise self._short() if not self._sources and not self._is_last else self._broken(20, at)
        if self._in_lines:
            end = self._line_end(at, end)
            bracket = text.find("]", at + 1, end)
            if bracket > at:
                end = bracket
        now.at = end
        if not self._text(_lines_as_one(text[at:end])):
            self._other(text[at:end])

    # Reads "<?name text?>". What looks like the declaration of the document is one only at its start.
    def _read_instruction(self, at: int) -> None:
        now = self._now
        end = self._instruction_end(at)
        target = self._target
        if target == "xml":
            raise self._broken(17, at)
        now.at = end + 2
        text = now.text[self._after_spaces(at + 2 + len(target)):end]
        if not self._instruction(target, _lines_as_one(text)):
            self._other(now.text[at:end + 2])

    def _instruction_end(self, at: int) -> int:
        end = self._name_end(at + 2, False)
        self._target = self._now.text[at + 2:end]
        letter = self._letter(end)
        if letter not in _SPACES and letter != "?" or self._target != "xml" and self._target.lower() == "xml":
            raise self._wrong(end)
        if letter == "?":
            if self._letter(end + 1) != ">":
                raise self._wrong(end + 1)
            return end
        return self._find("?>", end)

    def _read_reference(self, at: int) -> None:
        now = self._now
        end = self._reference_end(at + 1)
        name, whole = now.text[at + 1:end - 1], now.text[at:end]
        letter = _PLAIN.get(name)
        if name.startswith("#"):
            letter = _numbered(name[1:])
            if letter is None:
                raise self._broken(14, at)
        if letter is not None:
            now.at = end
            if not self._text(letter):
                self._other(whole)
            return
        entity = self._entities.get(name)
        if entity is None:
            if not self._has_parameters or self._is_alone:
                raise self._broken(11, at)
            now.at = end
            if not self._skips(name, False):
                self._other(whole)
            return
        if entity.is_outside and (not self._has_parameters or self._is_alone):
            raise self._broken(24, at)
        if entity.is_open:
            raise self._broken(12, at)
        if entity.notation is not None:
            raise self._broken(15, at)
        now.at = end
        if entity.value is None:
            found = self._refers(name, entity.system, entity.public)
            if found == 0:
                raise self._broken(21, at)
            if found < 0:
                self._other(whole)
        elif not self._expands:
            if not self._skips(name, False):
                self._other(whole)
        else:
            self._read_entity(entity)

    # Goes on with what an entity stands for.
    def _read_entity(self, entity: _Entity) -> None:
        value = entity.value or ""
        self._add_size(len(value))
        entity.is_open = True
        self._sources.append(self._now)
        self._now = _Source(value, entity, len(self._tags))

    # The next part outside of the elements: what it is, and where it ends.
    def _token(self, at: int) -> tuple[str, int]:
        now = self._now
        text = now.text
        letter = self._letter(at)
        end = at + 1
        if letter in _SPACES:
            end = self._after_spaces(end)
            if end == now.stop and text[end - 1] == "\r" and not self._is_final():
                end -= 1
                if end == at:
                    raise _Unfinished()
            return "space", end
        if letter in "\"'":
            end = self._find(letter, end) + 1
            if self._follows(end) not in " \t\n\r>%[":
                raise self._wrong(end)
            return "literal", end
        if letter == "<":
            following = self._letter(end)
            if following == "?":
                end = self._instruction_end(at)
                return "xml" if self._target == "xml" else "instruction", end + 2
            if following != "!":
                if not self._starts_name(end):
                    raise self._wrong(end)
                return "start", at
            end += 1
            following = self._letter(end)
            if following == "-":
                return "comment", self._comment_end(at)
            if following == "[":
                return "<![", end + 1
            while _is_letter(self._letter(end)) or text[end] == "_" or text[end] == ":" and self._between is None:
                end += 1
            if text[end] not in _SPACES and (text[end] != "%" or self._letter(end + 1) in " \t\n\r%"):
                raise self._wrong(end)
            if end == at + 2:
                raise self._wrong(end)
            return text[at:end], end
        if letter in ",[|>":
            return letter, end
        if letter == "(":
            return letter, end
        if letter == ")":
            following = self._follows(end)
            if following in "*?+" and end < now.stop:
                return ")" + following, end + 1
            if following not in " \t\n\r>,|)":
                raise self._wrong(end)
            return letter, end
        if letter == "]":
            if self._follows(end) == "]":
                if end + 1 == now.stop and now.ends == _ENDS:
                    raise self._short()
                if text.startswith(">", end + 1):
                    return "]]>", end + 2
            return letter, end
        if letter == "%":
            if self._letter(end) in " \t\n\r%":
                return letter, end
            end = self._name_end(end, False)
            if text[end] != ";":
                raise self._wrong(end)
            return "%name", end + 1
        if letter == "#":
            end = self._word_end(end)
            if self._follows(end) not in " \t\n\r)>%|":
                raise self._wrong(end)
            return text[at:end], end
        if not _is_named(letter, False) and letter != ":":
            raise self._wrong(at)
        kind = "name" if self._starts_name(at) else "nmtoken"
        while end < now.stop:
            letter = text[end]
            if letter == ":" and self._between is not None:
                if kind == "name":
                    kind = "prefixed" if _is_named(self._letter(end + 1), False) else "nmtoken"
                else:
                    kind = "nmtoken"
            elif letter != ":" and not _is_named(letter, False):
                break
            end += 1
        following = self._follows(end)
        if following in "+*?" and end < now.stop and kind != "nmtoken":
            return "name" + following, end + 1
        if following not in " \t\n\r>),|[%":
            raise self._wrong(end)
        return kind, end

    def _is_final(self) -> bool:
        return self._is_last or self._now.ends == _BAD or len(self._sources) > 0 or self._part == _EPILOG

    # The character after a part, or a space at the end of the document.
    def _follows(self, at: int) -> str:
        if at == self._now.stop and self._now.ends == _ENDS and self._is_final():
            return " "
        return self._letter(at)

    def _word_end(self, at: int) -> int:
        if not self._starts_name(at):
            raise self._wrong(at)
        at += 1
        while at < self._now.stop and _is_named(self._now.text[at], False):
            at += 1
        return at

    def _read_epilog(self, now: _Source, at: int) -> None:
        kind, end = self._token(at)
        if not self._read_aside(kind, at, end):
            raise self._broken(9, at)

    # What can stand anywhere outside of elements.
    def _read_aside(self, kind: str, at: int, end: int) -> bool:
        if kind == "space":
            self._now.at = end
            self._other(self._now.text[at:end])
        elif kind == "comment":
            self._read_comment(at)
        elif kind == "instruction" or kind == "xml" and self._part == _EPILOG:
            if kind == "xml":
                return False
            self._read_instruction(at)
        else:
            return False
        return True

    def _read_prolog(self, now: _Source, at: int) -> None:
        text = now.text
        if self._step == "first" and at == 0 and text.startswith("\ufeff"):
            now.at = 1
            return
        kind, end = self._token(at)
        step = self._step
        if step in ("first", "prolog", "inside", "after"):
            if self._read_aside(kind, at, end):
                if step == "first":
                    self._step = "prolog"
                return
        if step == "first" and kind != "xml":
            step = "prolog"
        if kind == "space":
            return self._pass(at, end, self._declares)
        if kind == "name" and step in _WORDS:
            kind = text[at:end]
            if step == "attribute type" and kind in _TYPES:
                self._type = kind
                self._step = "default"
                return self._pass(at, end, "attlist")
            if kind not in _WORDS[step].split(" "):
                raise self._broken(2, at)
        if step in ("group", "group first") and (kind.startswith("name") or kind == "prefixed"):
            self._step = "group next"
            return self._pass(at, end, "element")
        if step == "group next" and kind.startswith(")"):
            self._groups.pop()
            self._step = "group next" if self._groups else "end"
            return self._pass(at, end, "element")
        following = _STEPS.get(step + " " + kind)
        if following is None:
            raise self._broken(10 if kind == "%name" else 17 if kind == "xml" else 2, at)
        self._step, part = following
        if kind == "start":
            self._part = _CONTENT
            return
        if kind.startswith("<!") or step == "prolog":
            self._declares = {"<!DOCTYPE": "doctype", "<!ENTITY": "entity", "<!ATTLIST": "attlist"}.get(
                kind, "element" if kind == "<!ELEMENT" else "notation"
            )
        declares = self._declares
        if step == "inside" and kind == "]" or step == "doctype end":
            declares = self._declares = "doctype"
        elif kind == ">":
            self._declares = "doctype"
        now.at = end
        if part == "xml":
            self._read_declaration(at, end)
        elif part.startswith("doctype"):
            self._read_doctype(part, at, end)
        elif part == "parameter":
            self._read_parameter(text[at + 1:end - 1], at, end)
        elif part.startswith("entity") or part.startswith("parameter"):
            self._read_entity_part(part, at, end)
        elif part.startswith("notation"):
            self._read_notation_part(part, at, end)
        elif part.startswith("att"):
            self._read_attribute_part(part, at, end)
        else:
            if part.startswith("group") or part.startswith("element"):
                self._read_group(part, at, end)
            self._pass(at, end, declares)

    # Whether somebody gets this declaration, which nobody does after an entity that isn't known.
    def _takes(self, declares: str) -> bool:
        return self._wants(declares) and (self._is_followed or declares not in ("entity", "attlist"))

    # A part of a declaration that only counts for those who want to have all of the text.
    def _pass(self, at: int, end: int, declares: str) -> None:
        self._now.at = end
        if not self._takes(declares):
            self._other(self._now.text[at:end])

    def _read_group(self, part: str, at: int, end: int) -> None:
        if part == "element name":
            self._groups.clear()
            self._declares_element(self._now.text[at:end])
        elif part == "element model":
            self._holds(self._now.text[at:end])
        elif part.startswith("group opens"):
            self._groups.append("")
            if part == "group opens first":
                self._holds("(")
        else:
            separator = "|" if part == "group choice" else ","
            if self._groups[-1] not in ("", separator):
                raise self._broken(2, at)
            self._groups[-1] = separator

    # Reads `version`, `encoding` and `standalone`, which can only come in this order.
    def _read_declaration(self, at: int, end: int) -> None:
        found: list[tuple[str, str, int, int]] = []
        text, last = self._now.text, end - 2
        place = at + 5
        while True:
            if place < last and text[place] not in _SPACES:
                raise self._broken(30, place)
            place = self._after_spaces(place)
            if place >= last:
                break
            if found and found[-1][0] == "standalone":
                raise self._broken(30, place)
            start = place
            while place < last and text[place] != "=" and text[place] not in _SPACES and text[place] < "\x80":
                place += 1
            name = text[start:place]
            place = min(self._after_spaces(place), last)
            if place == last or text[place] != "=" or not name:
                raise self._broken(30, place)
            place = min(self._after_spaces(place + 1), last)
            if place == last or text[place] not in "\"'":
                raise self._broken(30, place)
            quote = text[place]
            place += 1
            opened = place
            while place < last and (_is_letter(text[place]) or text[place] in "0123456789.-_"):
                place += 1
            if place == last or text[place] != quote:
                raise self._broken(30, place)
            place += 1
            expected = ("version", "encoding", "standalone")
            value = text[opened:place - 1]
            before = found[-1][0] if found else ""
            is_right = name == "version" if not found else (
                name == "encoding" and before == "version" or name == "standalone" and before in expected[:2]
            )
            if not is_right:
                raise self._broken(30, start)
            if name == "encoding" and not _is_letter(value[:1] or "0"):
                raise self._broken(30, opened)
            if name == "standalone" and value not in ("yes", "no"):
                raise self._broken(30, opened)
            found.append((name, value, start, opened))
        if not found:
            raise self._broken(30, last)
        encoding: str | None = None
        place = at
        is_alone = -1
        for name, value, _, opened in found:
            if name == "encoding":
                encoding, place = value, opened
            elif name == "standalone":
                is_alone = 1 if value == "yes" else 0
        if is_alone == 1:
            self._is_alone = True
            if self._parameters == 1:
                self._parameters = 0
        if not self._xml(found[0][1], encoding, is_alone):
            self._other(text[at:end])
        if encoding is not None and self._told is None:
            now = self._encoding
            is_low = now == "utf-16-le"
            codec = self._codec_of(encoding, is_low)
            if codec is None:
                self._letters = self._letters_of(encoding)
                if not self._letters:
                    raise self._broken(18, place)
                return
            if codec.startswith("utf-16") != now.startswith("utf-16") or codec.startswith("utf-16") and codec != now:
                raise self._broken(19, place)
            self._encoding = codec

    def _read_doctype(self, part: str, at: int, end: int) -> None:
        text = self._now.text[at:end]
        is_wanted = self._wants("doctype")
        if part == "doctype name":
            self._name, self._system, self._public, self._is_opened = text, None, None, False
        elif part == "doctype public":
            self._public = self._public_of(at, end)
        elif part == "doctype system":
            self._system = text[1:-1]
            self._has_parameters = True
        else:
            if not self._is_opened:
                self._is_opened = True
                is_wanted = self._starts_doctype(self._name, self._system, self._public, part == "doctype opens")
            if part == "doctype ends":
                if self._system is not None and self._parameters:
                    if self._refers(None, self._system, self._public) == 0:
                        raise self._broken(21, at)
                is_wanted = self._ends_doctype()
        if not is_wanted:
            self._other(text)

    # The name of something public, in which many spaces count as one.
    def _public_of(self, at: int, end: int) -> str:
        text = self._now.text
        for place in range(at + 1, end - 1):
            letter = text[place]
            if not (_is_letter(letter) or letter in "0123456789 \r\n-'()+,./:=?;!*#@$_%"):
                raise self._broken(32, place)
        return " ".join(text[at + 1:end - 1].split())

    # A reference to a parameter entity, whose text can have more declarations.
    def _read_parameter(self, name: str, at: int, end: int) -> None:
        self._has_parameters = True
        if not self._parameters:
            self._is_followed = self._is_alone
            return self._other(self._now.text[at:end])
        entity = self._parameter_entities.get(name)
        if self._is_alone and not self._sources:
            if entity is None:
                raise self._broken(11, at)
            if entity.is_outside:
                raise self._broken(24, at)
        elif entity is None:
            self._is_followed = self._is_alone
            if not self._skips(name, True):
                self._other(self._now.text[at:end])
            return
        if entity.is_open:
            raise self._broken(12, at)
        if entity.value is not None:
            return self._read_entity(entity)
        found = self._refers(None, entity.system, entity.public)
        if found == 0:
            raise self._broken(21, at)
        self._is_followed = self._is_alone
        if found < 0:
            self._other(self._now.text[at:end])

    def _read_entity_part(self, part: str, at: int, end: int) -> None:
        text = self._now.text[at:end]
        entity = self._entity
        is_wanted = self._takes("entity")
        if part.endswith("name"):
            known = self._parameter_entities if part == "parameter name" else self._entities
            self._entity = None
            if self._is_followed and text not in known and (part == "parameter name" or text not in _PLAIN):
                self._entity = known[text] = _Entity(text, part == "parameter name", len(self._sources) > 0)
        elif part == "entity value":
            if self._is_followed:
                parts: list[str] = []
                wrong: _Broken | None = None
                try:
                    self._add_entity_value(at + 1, end - 1, parts)
                except _Broken as error:
                    wrong = error
                    if not self._sources:
                        self._event = error.place
                if entity is not None:
                    entity.value = "".join(parts)
                    is_wanted = self._declares_entity(entity)
                if wrong is not None:
                    raise wrong
        elif part == "entity public":
            public = self._public_of(at, end)
            if entity is not None:
                entity.public = public
        elif part == "entity system":
            if entity is not None:
                entity.system = text[1:-1]
        elif entity is not None:
            if part == "entity notation":
                entity.notation = text
            is_wanted = self._declares_entity(entity)
        if not is_wanted:
            self._other(text)

    # The text that an entity stands for, in which only some references are replaced at once.
    def _add_entity_value(self, at: int, end: int, parts: list[str]) -> None:
        now = self._now
        text, stop, ends = now.text, now.stop, now.ends
        now.stop = end
        now.ends = _ENDS
        while at < end:
            start = at
            if text[at] == "&":
                self._value_at = at
                at = self._reference_end(at + 1)
                if text[start + 1] == "#":
                    number = _numbered(text[start + 2:at - 1])
                    if number is None:
                        raise self._broken(14, start)
                    parts.append(number)
                else:
                    parts.append(text[start:at])
            elif text[at] == "%":
                self._value_at = at
                at = self._name_end(at + 1, False)
                if text[at] != ";":
                    raise self._wrong(at)
                name = text[start + 1:at]
                at += 1
                if not self._sources:
                    raise self._broken(10, start)
                entity = self._parameter_entities.get(name)
                if entity is None:
                    self._is_followed = self._is_alone
                    break
                if entity.is_open or entity is self._entity:
                    raise self._broken(12, start)
                if entity.value is None:
                    if self._refers(None, entity.system, entity.public) == 0:
                        raise self._broken(21, start)
                    self._is_followed = self._is_alone
                else:
                    self._add_size(len(entity.value))
                    entity.is_open = True
                    self._sources.append(now)
                    self._now = _Source(entity.value, entity, 0)
                    self._add_entity_value(0, len(entity.value), parts)
                    self._now = self._sources.pop()
                    entity.is_open = False
            else:
                while at < end and text[at] not in "&%":
                    at += 1
                parts.append(_lines_as_one(text[start:at]))
            self._value_at = -1
        now.stop = stop
        now.ends = ends

    def _read_notation_part(self, part: str, at: int, end: int) -> None:
        text = self._now.text[at:end]
        is_wanted = self._wants("notation")
        if part == "notation name":
            self._name, self._public = text, None
        elif part == "notation public":
            self._public = self._public_of(at, end)
        else:
            is_system = part == "notation system"
            is_wanted = self._declares_notation(self._name, text[1:-1] if is_system else None, self._public)
        if not is_wanted:
            self._other(text)

    def _read_attribute_part(self, part: str, at: int, end: int) -> None:
        text = self._now.text[at:end]
        is_wanted = self._takes("attlist")
        if part == "attlist name":
            self._element = text
        elif part == "attribute name":
            self._attribute, self._type = text, ""
        elif part in ("attribute choice", "attribute notation"):
            start = "NOTATION(" if part == "attribute notation" else "("
            self._type = (self._type + "|" if self._type else start) + text
        elif self._is_followed:
            value: str | None = None
            if part in ("attribute default", "attribute fixed"):
                value = self._value_of(at + 1, end - 1, self._type == "CDATA")
            declared = self._declared.setdefault(self._element, [])
            if not any(one.name == self._attribute for one in declared):
                declared.append(_Declared(self._attribute, self._type == "CDATA", value))
            kind = self._type + ")" if "(" in self._type else self._type
            is_required = part in ("attribute fixed", "attribute required")
            is_wanted = self._declares_attribute(self._element, self._attribute, kind, value, is_required)
        if not is_wanted:
            self._other(text)
