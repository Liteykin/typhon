# Only on Unix: Windows starts a browser in another way.
"""Browsers that a program finds by name, or adds. `echo` stands for one."""

import os
import webbrowser

os.environ["BROWSER"] = f"echo -n %s{os.pathsep}/bin/nothing{os.pathsep}echo"
print(webbrowser.open("https://a.org/x?y=1"))
webbrowser.register("mine", None, webbrowser.GenericBrowser("echo"))
mine = webbrowser.get("mine")
print(mine.open("u"), mine.name, mine.args, mine.basename, flush=True)
print(webbrowser.get("MINE") is mine, webbrowser.get("echo %s x").open_new_tab("k"))
webbrowser.register("other", lambda: webbrowser.GenericBrowser(["/bin/echo", "to", "<%s>"]), preferred=True)
other = webbrowser.get("other")
print(other.name, other.args, other.basename, webbrowser.get().name, flush=True)
print(webbrowser.open_new("https://b.org"))
for name in ("nope", "/bin/echo", "/nowhere/echo"):
    try:
        print(webbrowser.get(name).name)
    except webbrowser.Error as error:
        print(type(error).__name__, error)
for url in ("-x", " --help"):
    try:
        webbrowser.open(url)
    except ValueError as error:
        print(error)


class Printer(webbrowser.BaseBrowser):
    def open(self, url: str, new: int = 0, autoraise: bool = True) -> bool:
        print("page", url, new)
        return True


webbrowser.register("printer", Printer, preferred=True)
print(webbrowser.open_new_tab("https://c.org"))
