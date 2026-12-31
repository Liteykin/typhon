# The names and passwords for other computers in `~/.netrc`.
import os
from builtins.accounts import _own_number
from io import open

class NetrcParseError(Exception):
    def __init__(self, msg: str, filename: str | None = None, lineno: int | None = None) -> None:
        self.filename = filename
        self.lineno = lineno
        self.msg = msg
        super().__init__(msg)

    def __str__(self) -> str:
        return f"{self.msg} ({self.filename}, line {self.lineno})"

# Reads the words of a file one after the other.
class _Words:
    def __init__(self, text: str) -> None:
        self.text = text
        self.at = 0
        self.line = 1
        # The line before the last word and what is in front of it.
        self.before = 1

    # Takes one letter, or nothing at the end.
    def letter(self) -> str:
        found = self.text[self.at:self.at + 1]
        self.at += len(found)
        self.line += found == "\n"
        return found

    def rest_of_line(self) -> str:
        end = self.text.find("\n", self.at) + 1
        found = self.text[self.at:end] if end else self.text[self.at:]
        self.at += len(found)
        return found

    # The next word, or an empty one at the end.
    def word(self) -> str:
        return self.next_word() or ""

    # The next word, if there is one. Quotes can also have nothing in them.
    def next_word(self) -> str | None:
        self.before = self.line
        letter = self.letter()
        while letter and letter in "\n\t\r ":
            letter = self.letter()
        if not letter:
            return None
        is_quoted = letter == '"'
        if is_quoted:
            letter = self.letter()
        found: list[str] = []
        while letter and letter not in ('"' if is_quoted else "\n\t\r "):
            found.append(self.letter() if letter == "\\" else letter)
            letter = self.letter()
        return "".join(found)

class netrc:
    def __init__(self, file: str | None = None) -> None:
        self.hosts: dict[str, tuple[str, str, str]] = {}
        self.macros: dict[str, list[str]] = {}
        path = os.path.join(os.path.expanduser("~"), ".netrc") if file is None else file
        with open(path, encoding="utf-8") as opened:
            text = opened.read()
        words = _Words(text)
        word = words.next_word()
        while word is not None:
            word = self._entry(path, words, word, file is None)

    # Reads what starts with a word, and returns the word after it.
    def _entry(self, path: str, words: _Words, start: str, is_own: bool) -> str | None:
        if start.startswith("#"):
            if start == "#" and words.line == words.before:
                words.rest_of_line()
            return words.next_word()
        if start == "macdef":
            self._macro(path, words, words.word())
            return words.next_word()
        if start not in ("machine", "default"):
            raise NetrcParseError(f"bad toplevel token {start!r}", path, words.line)
        host = words.word() if start == "machine" else start
        if not host:
            raise NetrcParseError(f"missing {start!r} name", path, words.line)
        login = account = password = ""
        while True:
            word = words.next_word()
            if word is not None and word.startswith("#"):
                if words.line == words.before:
                    words.rest_of_line()
            elif word is None or word in ("machine", "default", "macdef"):
                self.hosts[host] = (login, account, password)
                if is_own and login != "anonymous":
                    _check_owner(path)
                return word
            elif word in ("login", "user"):
                login = words.word()
            elif word == "account":
                account = words.word()
            elif word == "password":
                password = words.word()
            else:
                raise NetrcParseError(f"bad follower token {word!r}", path, words.line)

    def _macro(self, path: str, words: _Words, name: str) -> None:
        lines: list[str] = []
        self.macros[name] = lines
        while (line := words.rest_of_line()) != "\n":
            if not line:
                raise NetrcParseError("Macro definition missing null line terminator.", path, words.line)
            lines.append(line)

    def authenticators(self, host: str) -> tuple[str, str, str] | None:
        return self.hosts.get(host) or self.hosts.get("default")

    def __repr__(self) -> str:
        parts: list[str] = []
        for host, (login, account, password) in self.hosts.items():
            parts.append(f"machine {host}\n\tlogin {login}\n")
            if account:
                parts.append(f"\taccount {account}\n")
            parts.append(f"\tpassword {password}\n")
        for name, lines in self.macros.items():
            parts += [f"macdef {name}\n", *lines, "\n"]
        return "".join(parts)

def _check_owner(path: str) -> None:
    user = _own_number()
    if user is None:
        return
    about = os.stat(path)
    if about.st_uid != user:
        raise NetrcParseError(f"~/.netrc file owner (uid {about.st_uid}) does not match current user (uid {user})")
    if about.st_mode & 0o077:
        raise NetrcParseError(
            "~/.netrc access too permissive: access permissions must restrict access to only the owner")
