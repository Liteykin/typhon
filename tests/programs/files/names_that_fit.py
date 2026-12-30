"""`fnmatch`, whose patterns can be wrong in many ways."""

import fnmatch

for pattern in [
    "*", "*.py", "a?c", "[abc]", "[!abc]", "[a-c]x", "[]]", "[!]]", "[", "[a", "[!", "a[-x]b",
    "a[x-]b", "[c-a]", "[!c-a]", "[a-cx-z]", "[--0]", "**", "*a*b*", "[^a]", "[[]", "[a-]", "[a-a]",
    "[z-ab]", "[!-a]", "?*?",
]:
    names = ["", "a", "b", "c", "x", "z", "-", "]", "[", "!", "^", "[a", "[!", "abc", "a.py", "b.py", "ax", "cx", "a-b",
             "axb", "ayb", "aXXbYY", "0", ".", "/", "ab\nc"]
    print(pattern, fnmatch.filter(names, pattern), fnmatch.fnmatch("a", pattern), fnmatch.fnmatchcase("A", pattern))
    print(fnmatch.filterfalse(names, pattern))
