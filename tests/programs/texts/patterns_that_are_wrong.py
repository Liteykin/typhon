"""What is wrong with a pattern that a program puts together, and where."""

import re
import sys

n = len(sys.argv)


def said(pattern: str, flags: int = 0) -> str:
    try:
        found = re.compile(pattern, flags)
    except re.PatternError as error:
        return f"{error} ({error.pos}, {error.lineno}, {error.colno}) {error.pattern == pattern}"
    except (OverflowError, ValueError) as error:
        return f"{type(error).__name__}: {error}"
    return f"{found.groups} {dict(found.groupindex)} {found.flags}"


groups = (
    "(", ")", "(a", "a)b", "((a)", "(?", "(?P", "(?P<", "(?P<a", "(?P<a>", "(?P<>a)", "(?P<1a>b)", "(?P<a'>b)", '(?P<a"\'>b)', "(?P<a\\b>c)", "(?P<a\n>b)", "(?P<a\t\r>b)", "(?P<a>b)(?P<a>c)",
    "(?P=a)", "(?P=", "(?P=)", "(?P=1)", "(?P<a>(?P=a))", "(?P<a>b)(?P=a", "(?Px)", "(?P\\x)", "(?x", "(?@)", "(?\\w)", "(?#abc", "(?#abc)d", "(?#a\\)b)c", "(?<", "(?<a)", "(?<\\a)", "(?<=a", "(?=a", "(?!", "(?!)", "(?>a", "(?:a",
    "(?(1)a|b)", "(a)(?(1)b|c)", "(a)(?(1)b|c|d)", "(a)(?(1)b", "(a)(?(0)b)", "(a)(?(2)b)", "(a)(?(1", "(a)(?()b)", "(?(a)b)", "(?P<a>x)(?(a)b)", "(?P<a>x)(?(b)c)", "(a)(?(-1)b)", "(a)(?(99999999999)b)", "(a)(?(0000000001073741824)b)", "(a(?(1)b))",
    "(?<=(a))b", "(?<=(a)\\1)b", "(a)(?<=\\1)b", "(?<=(a)(?(1)b))c", "(?<=(a\\1))b", "(?<=a*)b", "(?<!a|bc)d", "(?<=(?:a{99999}){99999})b", "(a\\1)", "\\1", "\\9", "(a)\\2", "(a)\\10", "(a)\\1\\1", "(?P<é>a)", "(?P<_b1>a)(?P<ñ2>b)", "(?P<a>(?P<b>c)|d)(?P=b)",
)
flags = (
    "(?i)a", "a(?i)", "(?i)(?m)a", "(?iL)a", "(?au)a", "(?ia", "(?i", "(?i;)", "(?ij)a", "(?i\\w)", "(?-", "(?-)", "(?-i", "(?-i:a", "(?-i:a)", "(?-j:a)", "(?-;a)", "(?i-", "(?i-m", "(?i-mq:a)", "(?i-m;a)", "(?-a:b)", "(?i-u:b)", "(?i-i:a)", "(?ims-x:a )", "(?a:\\w)(?u:\\w)",
    "(?x) a # (\n b", "(?x)a#", "|(?i)", "a|(?i)b", "((?i)a)", "(?s)(?i:a)",
)
sets = (
    "[", "[a", "[]", "[]a]", "[^]", "[^]]", "[a-", "[a-]", "[-a]", "[b-a]", "[\\d-a]", "[a-\\d]", "[\\x62-\\x61]", "[a-\\w]", "[\\b]", "[\\q]", "[\\x1]", "[\\xzz]", "[\\1]", "[\\101]", "[\\400]", "[\\8]", "[\\u12]", "[\\U00110000]", "[\\]", "[\\\\]", "[a\\-z]",
)
escapes = (
    "\\", "a\\", "\\q", "\\x", "\\x1", "\\xg", "\\u123", "\\U0001", "\\U00110000", "\\U0010ffff", "\\0", "\\07", "\\012", "\\377", "\\400", "\\777", "\\18", "\\é", "\\%", "\\a\\f\\n\\r\\t\\v\\\\", "\\A\\b\\B\\Z\\z", "(a)\\400",
)
repeats = (
    "*", "+a", "?", "{1}", "{", "{,", "{}", "{a}", "a{", "a{1", "a{,", "a{}", "a{,}", "a{1,", "a{1,a}", "a{2,1}", "a{2}", "a{,2}", "a{2,}", "a**", "a*+", "a*?", "a*??", "a+*", "a?{2}", "^*", "$+", "\\b?", "(^)*", "(?:a*)*", "(?:a)?+", "(a|b)*{2}", "a{4294967295}", "a{1,4294967294}", "a{99999999999999999999}", "(?=a)*", "|*", "(*a)",
)
for names in (groups, flags, sets, escapes, repeats):
    for pattern in names:
        print(repr(pattern), said(pattern))

# Flags that don't go together, and places after several lines.
for pattern, own in (("a", 256 | 32), ("(?a)b", 32), ("(?u)b", 256), ("a", n * 4), ("a\nb\n (", 0), ("a\nb\n (", 64), ("\n\n\\q", 8), ("é\n[b-a]", 2)):
    print(repr(pattern), own, said(pattern, own))
