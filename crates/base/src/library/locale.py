# Later on Windows: locale
# How numbers, money, dates and the order of texts look in the languages of the system.
import os
from builtins.languages import normalize
from builtins.moments import _learn_names
from typing import Any, Callable, Iterable

def LocaleText(what: int, number: int, name: str) -> str: ...
def LocaleNumber(place: int, one: str, other: str) -> int: ...
def SysPlatform() -> str: ...
def SystemText(what: int, number: int) -> str: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

class Error(Exception):
    pass

_IS_MAC = SysPlatform() == "darwin"
LC_CTYPE: int = 2 if _IS_MAC else 0
LC_NUMERIC: int = 4 if _IS_MAC else 1
LC_TIME: int = 5 if _IS_MAC else 2
LC_COLLATE: int = 1 if _IS_MAC else 3
LC_MONETARY: int = 3 if _IS_MAC else 4
LC_MESSAGES: int = 6 if _IS_MAC else 5
LC_ALL: int = 0 if _IS_MAC else 6
# Letters in C have no sign in Linux for ARM.
CHAR_MAX: int = 127 if _IS_MAC or not SystemText(4, 0).endswith("aarch64") else 255

CODESET: int = 0 if _IS_MAC else 0xE
D_T_FMT: int = 1 if _IS_MAC else 0x20028
D_FMT: int = 2 if _IS_MAC else 0x20029
T_FMT: int = 3 if _IS_MAC else 0x2002A
T_FMT_AMPM: int = 4 if _IS_MAC else 0x2002B
AM_STR: int = 5 if _IS_MAC else 0x20026
PM_STR: int = 6 if _IS_MAC else 0x20027
DAY_1: int = 7 if _IS_MAC else 0x20007
DAY_2: int = 8 if _IS_MAC else 0x20008
DAY_3: int = 9 if _IS_MAC else 0x20009
DAY_4: int = 10 if _IS_MAC else 0x2000A
DAY_5: int = 11 if _IS_MAC else 0x2000B
DAY_6: int = 12 if _IS_MAC else 0x2000C
DAY_7: int = 13 if _IS_MAC else 0x2000D
ABDAY_1: int = 14 if _IS_MAC else 0x20000
ABDAY_2: int = 15 if _IS_MAC else 0x20001
ABDAY_3: int = 16 if _IS_MAC else 0x20002
ABDAY_4: int = 17 if _IS_MAC else 0x20003
ABDAY_5: int = 18 if _IS_MAC else 0x20004
ABDAY_6: int = 19 if _IS_MAC else 0x20005
ABDAY_7: int = 20 if _IS_MAC else 0x20006
MON_1: int = 21 if _IS_MAC else 0x2001A
MON_2: int = 22 if _IS_MAC else 0x2001B
MON_3: int = 23 if _IS_MAC else 0x2001C
MON_4: int = 24 if _IS_MAC else 0x2001D
MON_5: int = 25 if _IS_MAC else 0x2001E
MON_6: int = 26 if _IS_MAC else 0x2001F
MON_7: int = 27 if _IS_MAC else 0x20020
MON_8: int = 28 if _IS_MAC else 0x20021
MON_9: int = 29 if _IS_MAC else 0x20022
MON_10: int = 30 if _IS_MAC else 0x20023
MON_11: int = 31 if _IS_MAC else 0x20024
MON_12: int = 32 if _IS_MAC else 0x20025
ABMON_1: int = 33 if _IS_MAC else 0x2000E
ABMON_2: int = 34 if _IS_MAC else 0x2000F
ABMON_3: int = 35 if _IS_MAC else 0x20010
ABMON_4: int = 36 if _IS_MAC else 0x20011
ABMON_5: int = 37 if _IS_MAC else 0x20012
ABMON_6: int = 38 if _IS_MAC else 0x20013
ABMON_7: int = 39 if _IS_MAC else 0x20014
ABMON_8: int = 40 if _IS_MAC else 0x20015
ABMON_9: int = 41 if _IS_MAC else 0x20016
ABMON_10: int = 42 if _IS_MAC else 0x20017
ABMON_11: int = 43 if _IS_MAC else 0x20018
ABMON_12: int = 44 if _IS_MAC else 0x20019
ERA: int = 45 if _IS_MAC else 0x2002C
ERA_D_FMT: int = 46 if _IS_MAC else 0x2002E
ERA_D_T_FMT: int = 47 if _IS_MAC else 0x20030
ERA_T_FMT: int = 48 if _IS_MAC else 0x20031
ALT_DIGITS: int = 49 if _IS_MAC else 0x2002F
RADIXCHAR: int = 50 if _IS_MAC else 0x10000
THOUSEP: int = 51 if _IS_MAC else 0x10001
YESEXPR: int = 52 if _IS_MAC else 0x50000
NOEXPR: int = 53 if _IS_MAC else 0x50001
CRNCYSTR: int = 56 if _IS_MAC else 0x4000F

# The system only knows the environment as it was at the start.
def _tell_system() -> None:
    for name in ("LC_ALL", "LC_COLLATE", "LC_CTYPE", "LC_MESSAGES", "LC_MONETARY", "LC_NUMERIC", "LC_TIME", "LANG"):
        LocaleText(5, 0, f"{name}={os.environ[name]}" if name in os.environ else name)

# Python takes the letters of the environment when it starts, and prefers UTF-8 to `C`. Then it tells the environment.
def _begin() -> bool:
    _tell_system()
    if (LocaleText(1, LC_CTYPE, "") or "C") == "C" and not os.environ.get("LC_ALL"):
        for name in ("C.UTF-8", "C.utf8", "UTF-8"):
            if LocaleText(1, LC_CTYPE, name):
                os.environ["LC_CTYPE"] = name
                _tell_system()
                LocaleText(1, LC_ALL, "")
                _learn_names()
                break
    return True

# The calendars import this on Windows too.
_has_begun: bool = os.name != "nt" and _begin()

def setlocale(category: int, locale: str | None = None) -> str:
    if "\0" in (locale or ""):
        raise ValueError("embedded null character")
    if locale == "":
        _tell_system()
    found = LocaleText(0 if locale is None else 1, category, locale or "") if _has_begun else ""
    if locale is not None:
        _learn_names()
    if not found:
        raise Error("locale query failed" if locale is None else "unsupported locale setting")
    return found

def setlocale(category: int, locale: tuple[str | None, str | None]) -> str:
    language, encoding = locale
    if language is None:
        language = "C"
    return setlocale(category, normalize(language if encoding is None else f"{language}.{encoding}"))

def setlocale(category: int, locale: Iterable[str]) -> str:
    parts = list(locale)
    if len(parts) != 2:
        raise TypeError("Locale must be None, a string, or an iterable of two strings -- language code, encoding.")
    return setlocale(category, (parts[0], parts[1]))

def nl_langinfo(key: int, /) -> str:
    if not _has_begun or key not in _ITEMS:
        raise ValueError("unsupported langinfo constant")
    return LocaleText(2, key, "")

_ITEMS = (
    CODESET, D_T_FMT, D_FMT, T_FMT, T_FMT_AMPM, AM_STR, PM_STR, ERA, ERA_D_FMT, ERA_D_T_FMT, ERA_T_FMT, ALT_DIGITS,
    RADIXCHAR, THOUSEP, YESEXPR, NOEXPR, CRNCYSTR, *range(DAY_1, DAY_7 + 1), *range(ABDAY_1, ABDAY_7 + 1),
    *range(MON_1, MON_12 + 1), *range(ABMON_1, ABMON_12 + 1),
)

def getencoding() -> str:
    return nl_langinfo(CODESET) or "utf-8"

def getpreferredencoding(do_setlocale: bool = True) -> str:
    return "utf-8"

def strcoll(string1: str, string2: str, /) -> int:
    return LocaleNumber(-1, string1, string2) if _has_begun else 0

def strxfrm(string: str, /) -> str:
    if "\0" in string:
        raise ValueError("embedded null character")
    return LocaleText(4, 0, string) if _has_begun else ""

# The sizes of the groups of digits, from the right. The last number says whether the one before it goes on.
def _sizes(place: int) -> list[int]:
    sizes = [ord(size) for size in LocaleText(3, place, "")]
    return sizes + [0] if sizes and sizes[-1] != CHAR_MAX else sizes

def localeconv() -> dict[str, Any]:
    names = "int_curr_symbol currency_symbol mon_decimal_point mon_thousands_sep".split()
    found: dict[str, Any] = {name: LocaleText(3, 3 + place, "") for place, name in enumerate(names)}
    found["mon_grouping"] = _sizes(7)
    found["positive_sign"] = LocaleText(3, 8, "")
    found["negative_sign"] = LocaleText(3, 9, "")
    names = "int_frac_digits frac_digits p_cs_precedes p_sep_by_space n_cs_precedes n_sep_by_space p_sign_posn n_sign_posn".split()
    for place, name in enumerate(names):
        found[name] = LocaleNumber(place, "", "")
    found["decimal_point"] = LocaleText(3, 0, "")
    found["thousands_sep"] = LocaleText(3, 1, "")
    found["grouping"] = _sizes(2)
    return found

# Puts the signs of the language into a number, which stays as wide as it was if it has spaces.
def _with_signs(shown: str, grouping: bool, monetary: bool) -> str:
    whole, point, rest = shown.partition(".")
    room = 0
    if grouping:
        whole, room = _grouped(whole, LocaleText(3, 6 if monetary else 1, ""), _sizes(7 if monetary else 2))
    shown = whole + (LocaleText(3, 5 if monetary else 0, "") if point else "") + rest
    left = min(room, len(shown) - len(shown.lstrip(" ")))
    right = min(room - left, len(shown) - len(shown.rstrip(" ")))
    return shown[left:len(shown) - right]

# The groups of a whole number, and how many letters are new.
def _grouped(whole: str, sign: str, sizes: list[int]) -> tuple[str, int]:
    digits = whole.rstrip(" ")
    end = len(digits)
    groups: list[str] = []
    size = 0
    for place in range(end if sizes else 0):
        wanted = sizes[min(place, len(sizes) - 1)]
        if not end or not "0" <= digits[end - 1] <= "9" or wanted == CHAR_MAX:
            break
        size = wanted or size
        groups.append(digits[max(end - size, 0):end])
        end = max(end - size, 0)
    before = digits[:end]
    if before and "0" <= before[-1] <= "9":
        groups.append(before)
        before = ""
    shown = before + sign.join(reversed(groups)) + whole[len(digits):]
    return shown, len(sign) * max(len(groups) - 1, 0)

def localize(string: str, grouping: bool = False, monetary: bool = False) -> str:
    return _with_signs(string, grouping, monetary)

def delocalize(string: str) -> str:
    thousands, point = LocaleText(3, 1, ""), LocaleText(3, 0, "")
    if thousands:
        string = string.replace(thousands, "")
    return string.replace(point, ".") if point else string

def atof(string: str) -> float:
    return float(delocalize(string))

def atof[T](string: str, func: Callable[[str], T]) -> T:
    return func(delocalize(string))

def atoi(string: str) -> int:
    return int(delocalize(string))

def str(val: float) -> str:
    return _with_signs(f"{val:.12g}", False, False)

# A directive of a format, with the name of a value and stars for its width.
def _end_of_directive(f: str, start: int) -> int:
    at = start + 1
    if f[at:at + 1] == "(":
        close = f.find(")", at)
        if close < 0:
            return -1
        at = close + 1
    while f[at:at + 1] and f[at] in "-#0 +*.hlL123456789":
        at += 1
    return at + 1 if f[at:at + 1] and f[at] in "eEfFgGdiouxXcrs%a" else -1

def format_string(f: str, val: Any, grouping: bool = False, monetary: bool = False) -> str:
    out: list[str] = []
    is_tuple = isinstance(val, tuple)
    size: int = len(val) if is_tuple else 1
    is_dict = isinstance(val, dict)
    used = 0
    at = 0
    while (start := f.find("%", at)) >= 0:
        end = _end_of_directive(f, start)
        RefuseLater(end > 0, "a format that `%` doesn't know in `locale.format_string` is not supported yet")
        out.append(f[at:start])
        directive = f[start:end]
        at = end
        if directive[-1] == "%":
            out.append("%")
            continue
        count = 1 + directive.count("*")
        if used >= size and not is_dict:
            raise IndexError("tuple index out of range")
        shown: str = directive % (val[used:used + count] if is_tuple else val)
        used += count
        out.append(_with_signs(shown, grouping, monetary) if directive[-1] in "eEfFgGdiu" else shown)
    return "".join(out) + f[at:]

def currency(val: float, symbol: bool = True, grouping: bool = False, international: bool = False) -> str:
    digits = LocaleNumber(0 if international else 1, "", "")
    # Python asks for this number, whatever `CHAR_MAX` is.
    if digits == 127:
        raise ValueError("Currency formatting is not possible using the 'C' locale.")
    shown = _with_signs(f"{abs(val):.{digits}f}", grouping, True)
    is_negative = val < 0
    sign = LocaleText(3, 9 if is_negative else 8, "")
    place = LocaleNumber(7 if is_negative else 6, "", "")
    # Some languages have the sign directly next to the number, and others outside of everything.
    if place == 3:
        shown = sign + shown
    elif place == 4:
        shown += sign
    if symbol:
        money = LocaleText(3, 3 if international else 4, "")
        space = " " if LocaleNumber(5 if is_negative else 3, "", "") else ""
        if LocaleNumber(4 if is_negative else 2, "", ""):
            shown = money + space + shown
        else:
            shown += space + (money.removesuffix(" ") if international else money)
    match place:
        case 0:
            return f"({shown})"
        case 2:
            return shown + sign
        case 3 | 4:
            return shown
    return sign + shown

def _parts_of(localename: str) -> tuple[str | None, str | None]:
    code, sign, modifier = normalize(localename).partition("@")
    language, point, encoding = code.partition(".")
    if point:
        return language + sign + modifier, encoding.partition(".")[0]
    if modifier == "euro":
        return code + "@euro", "ISO8859-15"
    if code == "C":
        return None, None
    if code == "UTF-8":
        return None, "UTF-8"
    raise ValueError(f"unknown locale: {localename}")

def getlocale(category: int = LC_CTYPE) -> tuple[str | None, str | None]:
    found = setlocale(category)
    if category == LC_ALL and ";" in found:
        raise TypeError("category LC_ALL is not supported")
    return _parts_of(found)

def getdefaultlocale(
    envvars: tuple[str, ...] = ("LC_ALL", "LC_CTYPE", "LANG", "LANGUAGE"),
) -> tuple[str | None, str | None]:
    for name in envvars:
        found = os.environ.get(name, "")
        if found:
            return _parts_of(found.partition(":")[0] if name == "LANGUAGE" else found)
    return _parts_of("C")
