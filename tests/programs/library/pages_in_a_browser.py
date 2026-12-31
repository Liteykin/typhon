# Only on Unix: Windows starts a browser in another way.
"""Pages for the browser, which is a harmless command here."""

import os
import webbrowser

os.environ["BROWSER"] = "nosuchprogram:false %s:nosuchprogram %s:echo a b:echo 'the page' %s"


def show(url: str) -> None:
    try:
        print(webbrowser.open(url), flush=True)
    except (ValueError, webbrowser.Error) as error:
        print(type(error).__name__, error, flush=True)


for page in ("http://a/b?c=1&d='x y'", "", "-x", " --x", "http://a/%action", "file:///ä"):
    show(page)
print(webbrowser.open_new("http://new"), flush=True)
print(webbrowser.open_new_tab("http://tab"), webbrowser.open("http://both", new=2, autoraise=False), flush=True)
