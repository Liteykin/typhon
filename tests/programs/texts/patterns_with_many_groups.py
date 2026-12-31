"""Matches with so many groups that their tuple is an object of its own."""
import re
import sys

text = "2026-01-02T03:04:05.678" if len(sys.argv) > 9 else "1999-12-31T23:59:58"
found = re.match(r"(\d+)-(\d+)-(\d+)T(\d+):(\d+):(\d+)(\.\d+)?(Z)?(.)?", text)
assert found is not None
parts: tuple[str, str, str, str, str, str, str | None, str | None, str | None] = found.groups()
print(parts, len(parts))
print(parts[0], parts[6] is None, parts[8])
filled: tuple[str, str, str, str, str, str, str, str, str] = found.groups("none")
print(filled)
rows: list[tuple[str, str, str, str, str, str, str, str, str, str]] = re.findall(r"(.)(.)(.)(.)(.)(.)(.)(.)(.)(.)", "abcdefghij" * 3)
print(rows)
