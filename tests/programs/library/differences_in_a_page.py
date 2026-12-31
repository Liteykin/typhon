"""Differences as a table in a page."""
import difflib
from difflib import HtmlDiff

old = "one\ntwo\nthree\nfour  x\n\nsix\nseven\neight\nnine\nten\neleven\ntwelve\tt\n".splitlines()
new = "one\n2\nthree\nfour x\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\tz & <b>\nend\n".splitlines()
long_old = ["a" * 30 + " " + "b" * 30, "same " * 12, "x"]
long_new = ["a" * 30 + "c" + "b" * 31, "same " * 12, "y" * 45]
page = HtmlDiff()
print(page.make_table(old, new))
print(page.make_table(old, new, "Old <1>", "New", context=True, numlines=1))
print(page.make_table(old, new, context=True, numlines=0))
print(HtmlDiff(tabsize=4, wrapcolumn=20).make_table(long_old, long_new, "l", "r"))
print(HtmlDiff(wrapcolumn=20).make_table(long_old, long_new, context=True, numlines=1))
print(page.make_table(old, old), page.make_table(old, old, context=True))
print(page.make_table([], []), page.make_table([], ["x"]), page.make_table(["x"], []))
print(HtmlDiff().make_file(["a"], ["b"], "from", "to"))
print(HtmlDiff().make_file(["ä"], ["b"], charset="ascii"))
print(HtmlDiff(linejunk=None, charjunk=difflib.IS_CHARACTER_JUNK).make_table(["a  b"], ["a b"]))
