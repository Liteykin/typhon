# Later: Chrome Chromium Edge Elinks Epiphany Konqueror MacOSXOSAScript Mozilla Opera UnixBrowser main parse_args register_X_browsers register_standard_browsers
# Later on Windows: webbrowser
# Shows a page in the browser of the user.
import os
import shlex
import shutil
import subprocess
import sys
from typing import Callable

class Error(Exception):
    __module__ = "webbrowser"

class BaseBrowser:
    def __init__(self, name: str = "") -> None:
        self.args = ["%s"]
        self.name = name
        self.basename = name

    # The same browser under the path of its program.
    def _at(self, path: str) -> BaseBrowser | None:
        return None

    def open(self, url: str, new: int = 0, autoraise: bool = True) -> bool:
        raise NotImplementedError

    def open_new(self, url: str) -> bool:
        return self.open(url, 1)

    def open_new_tab(self, url: str) -> bool:
        return self.open(url, 2)

def _check_url(url: str) -> None:
    if url.lstrip().startswith("-"):
        raise ValueError(f"Invalid URL (leading dash disallowed): {url!r}")

# A command that shows the page and then ends, or that is there as long as its window.
class GenericBrowser(BaseBrowser):
    def __init__(self, name: str | list[str]) -> None:
        words = [name] if isinstance(name, str) else name
        self.name = words[0]
        self.args = ["%s"] if isinstance(name, str) else words[1:]
        self.basename = os.path.basename(self.name)

    def _at(self, path: str) -> BaseBrowser | None:
        return GenericBrowser([path, *self.args])

    def _words(self, url: str) -> list[str]:
        _check_url(url)
        return [self.name] + [word.replace("%s", url) for word in self.args]

    def open(self, url: str, new: int = 0, autoraise: bool = True) -> bool:
        try:
            return subprocess.run(self._words(url)).returncode == 0
        except OSError:
            return False

# One that goes on while the program does.
class BackgroundBrowser(GenericBrowser):
    def _at(self, path: str) -> BaseBrowser | None:
        return BackgroundBrowser([path, *self.args])

    def open(self, url: str, new: int = 0, autoraise: bool = True) -> bool:
        try:
            return subprocess.Popen(self._words(url), start_new_session=True).poll() is None
        except OSError:
            return False

_BUNDLES = {
    "google chrome": "com.google.Chrome", "chromium": "org.chromium.Chromium", "firefox": "org.mozilla.firefox",
    "safari": "com.apple.Safari", "opera": "com.operasoftware.Opera", "microsoft edge": "com.microsoft.edgemac",
    "brave browser": "com.brave.Browser",
}

class MacOS(BaseBrowser):
    def open(self, url: str, new: int = 0, autoraise: bool = True) -> bool:
        _check_url(url)
        words = ["/usr/bin/open"]
        if self.name != "default":
            words += ["-b", _BUNDLES[self.name]]
        elif not url.lower().startswith(("http://", "https://")):
            # The system would take another program for this one.
            words += ["-b", _default_bundle()]
        return subprocess.run([*words, url], stderr=subprocess.DEVNULL).returncode == 0

# The browser that the user has chosen on macOS.
def _default_bundle() -> str:
    domain = "com.apple.LaunchServices/com.apple.launchservices.secure"
    found = subprocess.run(["/usr/bin/defaults", "read", domain, "LSHandlers"], capture_output=True, text=True).stdout
    for part in found.split("{"):
        if "LSHandlerURLScheme = http;" in part:
            for line in part.splitlines():
                key, _, value = line.strip().rstrip(";").partition(" = ")
                if key == "LSHandlerRoleAll" and value != '"-"':
                    return value.strip('"')
    return _BUNDLES["safari"]

# By their names in small letters: what makes a browser, and the one that is already there.
_browsers: dict[str, tuple[Callable[[], BaseBrowser] | None, BaseBrowser | None]] = {}
_order: list[str] = []
_is_ready = False

# What may open a page on a system without a command for all of them.
_COMMANDS = (
    "xdg-open", "gvfs-open", "x-www-browser", "gnome-open", "firefox", "google-chrome", "chromium",
    "chromium-browser", "opera", "microsoft-edge", "www-browser",
)

def _find_browsers() -> None:
    global _is_ready
    if _is_ready:
        return
    _is_ready = True
    if sys.platform == "darwin":
        names = {"MacOS": "default", "MacOSX": "default", "chrome": "google chrome", "chromium": "chromium"}
        names |= {"firefox": "firefox", "safari": "safari", "opera": "opera", "microsoft-edge": "microsoft edge"}
        for name, own in (names | {"brave": "brave browser"}).items():
            _add(name, None, MacOS(own), False)
    elif "DISPLAY" in os.environ or "WAYLAND_DISPLAY" in os.environ:
        for command in _COMMANDS:
            if shutil.which(command):
                _add(command, None, BackgroundBrowser(command), False)
    wanted = [command for command in os.environ.get("BROWSER", "").split(os.pathsep) if command]
    for command in reversed(wanted):
        if command.lower() not in _browsers:
            made = _of_command(command)
            if made is None:
                continue
            _browsers[command.lower()] = None, made
        _order.insert(0, command)

# A browser for a command that a program or the environment has written out.
def _of_command(command: str) -> BaseBrowser | None:
    if "%s" in command:
        words = shlex.split(command)
        if words[-1] == "&":
            return BackgroundBrowser(words[:-1])
        return GenericBrowser(words)
    return GenericBrowser(command) if shutil.which(command) else None

def _add(name: str, make: Callable[[], BaseBrowser] | None, known: BaseBrowser | None, is_first: bool) -> None:
    _browsers[name.lower()] = make, known
    if is_first:
        _order.insert(0, name)
    else:
        _order.append(name)

def register(
    name: str, klass: Callable[[], BaseBrowser] | None, instance: BaseBrowser | None = None, *, preferred: bool = False
) -> None:
    _find_browsers()
    _add(name, klass, instance, preferred)

def get(using: str | None = None) -> BaseBrowser:
    _find_browsers()
    for name in _order if using is None else [using]:
        if "%s" in name:
            made = _of_command(name)
            if made is not None:
                return made
        make, known = _browsers.get(name.lower(), (None, None))
        if make is not None:
            return make()
        if known is not None:
            return known
        base = os.path.basename(name.lower())
        known = _browsers[base][1] if base in _browsers else None
        if known is not None and known.basename == base and shutil.which(name):
            made = known._at(name)
            if made is not None:
                return made
    raise Error("could not locate runnable browser")

def open(url: str, new: int = 0, autoraise: bool = True) -> bool:
    _check_url(url)
    _find_browsers()
    for name in _order:
        if get(name).open(url, new, autoraise):
            return True
    return False

def open_new(url: str) -> bool:
    return open(url, 1)

def open_new_tab(url: str) -> bool:
    return open(url, 2)
