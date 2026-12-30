# Only on Unix: there is no `locale` on Windows yet.
"""How `locale` and `encodings` complete the names of languages and encodings."""

import encodings
import locale
import os
from encodings.aliases import aliases

codes = "de de_DE en C POSIX sr sr_RS uz_UZ ca_ES be_BY ks_IN japanese sh "
codes += "zz zz_ZZ a3_az.koic UTF-8 es_ES.iso iw_il ru hy_AM"
kinds = ["", "utf8", "UTF-8", "iso-8859-1", "ISO8859-15", "latin_1", "cp1252", "windows-1252", "eucJP", "x-y", "88591"]
kinds.append("ascii")
for code in codes.split():
    for kind in kinds:
        for modifier in ("", "euro", "latin", "EURO", "devanagari", "x"):
            name = code + ("." + kind if kind else "") + ("@" + modifier if modifier else "")
            print(name, locale.normalize(name), end=" ")
    print(locale.normalize(code.upper() + ":utf-8"))

for name in ("LC_ALL", "LC_CTYPE", "LANG", "LANGUAGE"):
    os.environ.pop(name, None)
print(locale.getdefaultlocale())
os.environ["LANGUAGE"] = "fr:de"
print(locale.getdefaultlocale(), locale.getdefaultlocale(("LANG",)))
for value in ("de_DE.UTF-8", "en_US", "C", "de_DE@euro", "ca_ES@valencia", "x@euro", "nowhere", "UTF-8"):
    os.environ["LANG"] = value
    try:
        print(locale.getdefaultlocale())
    except ValueError as error:
        print(error)

for name in ("UTF-8", "  a  b", "iso 8859.1", "a__b", "-a-", "A.b.c", "", "x--y", "_a", "a!b"):
    print(repr(encodings.normalize_encoding(name)), end=" ")
print(aliases["latin1"], aliases.get("u8"), len(aliases), list(aliases.items())[:5], sorted(aliases)[-3:])
found = encodings.search_function("latin 1")
print(found.name if found else None, encodings.search_function("nosuch"))
print(issubclass(encodings.CodecRegistryError, LookupError), issubclass(encodings.CodecRegistryError, SystemError))
