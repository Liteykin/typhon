"""Writes `crates/runtime/src/codecs/tables.rs`: the names of all encodings that Python 3.15 knows,
and the letters of those with one byte for each.

    python3 tests/tools/encodings.py
"""

import codecs
import encodings
import pathlib
import pkgutil
import sys
from encodings.aliases import aliases

if sys.version_info[:2] != (3, 15):
    sys.exit("this needs Python 3.15")

# The numbers of these are the places in this list.
OWN = [
    "utf_8", "ascii", "latin_1", "utf_8_sig", "utf_16", "utf_16_le", "utf_16_be", "utf_32", "utf_32_le", "utf_32_be",
    "unicode_escape", "raw_unicode_escape",
]
ONE_BYTE = [f"iso8859_{number}" for number in range(2, 17) if number != 12]
ONE_BYTE += [f"cp{number}" for number in [*range(1250, 1259), 437, 850, 852, 855, 858, 862, 866, 874]]
ONE_BYTE += ["koi8_r", "koi8_u", "mac_roman"]
# Only Windows has these, and one is a file of the package that is no encoding.
NOT_HERE = {"aliases", "mbcs", "oem", "_win_cp_codecs"}


def names(module: str) -> str:
    """Everything that means this encoding."""
    return " ".join(sorted({module, *(name for name, own in aliases.items() if own == module)}))


def letters(module: str) -> list[int]:
    """What the bytes from 128 on mean, or 0."""
    codec = codecs.lookup(module)
    first = codec.decode(bytes(range(128)))[0]
    assert first == bytes(range(128)).decode("ascii"), module
    found = [codec.decode(bytes([byte]), "ignore")[0] for byte in range(128, 256)]
    return [ord(letter) if letter else 0 for letter in found]


modules = sorted({module.name for module in pkgutil.iter_modules(encodings.__path__)} - NOT_HERE)
rest = [module for module in modules if module not in OWN + ONE_BYTE]
special = [module for module in rest if module.endswith("_codec") or module == "rot_13"]
lines = [
    "//! The names of all encodings that Python 3.15 knows, and what the bytes of some mean.",
    "//! Written by `tests/tools/encodings.py`.",
    "",
    "/// The names of each encoding. Those that come after the ones with a table are in `ODD` and `LATER`.",
    f"pub static NAMES: [&str; {len(OWN + ONE_BYTE)}] = [",
    *(f'    "{names(module)}",' for module in OWN + ONE_BYTE),
    "];",
    "",
    "/// Those that don't turn text into bytes.",
    f'pub static ODD: &str = "{" ".join(map(names, special))}";',
    "",
    "/// All others.",
    "#[rustfmt::skip]",
    f'pub static LATER: &str = "{" ".join(names(module) for module in rest if module not in special)}";',
    "",
    "/// What the bytes from 128 on mean in each encoding with a table. No letter has the number 0.",
    "#[rustfmt::skip]",
    f"pub static LETTERS: [[u16; 128]; {len(ONE_BYTE)}] = [",
    *(f"    {letters(module)}," for module in ONE_BYTE),
    "];",
]
folder = pathlib.Path(__file__).parents[2] / "crates/runtime/src/codecs"
(folder / "tables.rs").write_text("\n".join(lines) + "\n")
