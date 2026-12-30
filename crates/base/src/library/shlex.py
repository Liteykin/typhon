# Later: shlex.debug shlex.source shlex.sourcehook shlex.push_source shlex.pop_source
# Splits text into words, as a shell does.
import sys
from collections import deque
from io import StringIO, TextIOBase
from typing import Iterable

_LETTERS = "abcdfeghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_"
_MORE_LETTERS = "ßàáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞ"
# What nobody has to quote, apart from letters and digits.
_PLAIN = "_@%+=:,./-"

class shlex:
    def __init__(self, instream: str | TextIOBase | None = None, infile: str | None = None, posix: bool = False,
                 punctuation_chars: str | bool = False) -> None:
        self.instream: TextIOBase = sys.stdin
        if isinstance(instream, str):
            self.instream = StringIO(instream)
        elif instream is not None:
            self.instream = instream
        self.infile = infile
        self.posix = posix
        self.eof: str | None = None if posix else ""
        self.commenters = "#"
        self.wordchars = _LETTERS + (_MORE_LETTERS if posix else "")
        self.whitespace = " \t\r\n"
        self.whitespace_split = False
        self.quotes = "'\""
        self.escape = "\\"
        self.escapedquotes = '"'
        self.lineno = 1
        self.token: str | None = ""
        self.pushback: deque[str | None] = deque()
        self._punctuation: str = "();<>|&" if punctuation_chars is True else ""
        if isinstance(punctuation_chars, str):
            self._punctuation = punctuation_chars
        if self._punctuation:
            self.wordchars += "~-./*?="
            self.wordchars = "".join([letter for letter in self.wordchars if letter not in self._punctuation])
        # Letters that were read too early.
        self._held: list[str] = []
        self._is_done = False

    @property
    def punctuation_chars(self) -> str:
        return self._punctuation

    def push_token(self, tok: str | None) -> None:
        self.pushback.appendleft(tok)

    def get_token(self) -> str | None:
        if self.pushback:
            return self.pushback.popleft()
        return self.read_token()

    def _next(self) -> str:
        letter = self._held.pop() if self._held else self.instream.read(1)
        if letter == "\n":
            self.lineno += 1
        return letter

    def _escaped(self) -> str:
        letter = self._next()
        if not letter:
            raise ValueError("No escaped character")
        return letter

    # What is between two quotes, without them.
    def _quoted(self, quote: str) -> str:
        text = ""
        while True:
            letter = self._next()
            if not letter:
                raise ValueError("No closing quotation")
            if letter == quote:
                return text
            if self.posix and letter in self.escape and quote in self.escapedquotes:
                after = self._escaped()
                if after != letter and after != quote:
                    text += letter
                letter = after
            text += letter

    def read_token(self) -> str | None:
        word = ""
        # Nothing in quotes is a word too.
        is_word = False
        is_punctuation = False
        while not self._is_done:
            letter = self._next()
            if not letter:
                self._is_done = True
            elif letter in self.whitespace:
                if is_word:
                    break
            elif letter in self.commenters:
                self.instream.readline()
                self.lineno += 1
                if is_word and self.posix:
                    break
            elif is_punctuation:
                if letter not in self._punctuation:
                    self._held.append(letter)
                    break
                word += letter
            elif self.posix and letter in self.escape:
                word += self._escaped()
                is_word = True
            elif letter in self.wordchars:
                word += letter
                is_word = True
            elif not is_word and letter in self._punctuation:
                word = letter
                is_word = True
                is_punctuation = True
            elif letter in self.quotes and self.posix:
                word += self._quoted(letter)
                is_word = True
            elif letter in self.quotes and not is_word:
                word = letter + self._quoted(letter) + letter
                is_word = True
                break
            elif letter in self.quotes or self.whitespace_split and letter not in self._punctuation:
                word += letter
                is_word = True
            elif not is_word:
                word = letter
                is_word = True
                break
            else:
                if self._punctuation:
                    self._held.append(letter)
                else:
                    self.pushback.appendleft(letter)
                break
        self.token = ""
        return None if self.posix and not is_word else word

    def error_leader(self, infile: str | None = None, lineno: int | None = None) -> str:
        name = self.infile if infile is None else infile
        return f'"{name}", line {self.lineno if lineno is None else lineno}: '

    def __iter__(self) -> shlex:
        return self

    def __next__(self) -> str:
        token = self.get_token()
        if token is None or token == self.eof:
            raise StopIteration
        return token

def split(s: str, comments: bool = False, posix: bool = True) -> list[str]:
    words = shlex(s, posix=posix)
    words.whitespace_split = True
    if not comments:
        words.commenters = ""
    return list(words)

def join(split_command: Iterable[str]) -> str:
    return " ".join([quote(word) for word in split_command])

def quote(s: str) -> str:
    if s and s.isascii() and all([letter.isalnum() or letter in _PLAIN for letter in s]):
        return s
    return "'" + s.replace("'", "'\"'\"'") + "'"
