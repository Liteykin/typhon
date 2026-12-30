# Lines of text that are at most so wide, and the space in front of them.
from typing import Callable

_SPACE = "\t\n\x0b\x0c\r "

# Whether a dash can follow this, so that two of them stand between words.
def _ends_word(letter: str) -> bool:
    return letter.isalnum() or letter in "_!\"'&.,?"

def _is_letter(text: str, at: int) -> bool:
    if at < 0 or at >= len(text):
        return False
    return text[at] == "_" or text[at].isalnum() and not text[at].isdecimal()

# How many dashes start here, if there are at least two and then a word goes on. Otherwise 0.
def _dashes(text: str, at: int) -> int:
    end = at
    while end < len(text) and text[end] == "-":
        end += 1
    is_one = end - at >= 2 and end < len(text) and (text[end] == "_" or text[end].isalnum())
    return end - at if is_one else 0

# Whether a line can end after the hyphen here, as in `well-known`.
def _is_hyphen(text: str, at: int) -> bool:
    if text[at] != "-" or not _is_letter(text, at - 1):
        return False
    if not (_is_letter(text, at - 2) or at > 1 and text[at - 2] == "-" and _is_letter(text, at - 3)):
        return False
    after = at + 2 if at + 2 < len(text) and text[at + 2] == "-" else at + 1
    return _is_letter(text, at + 1) and _is_letter(text, after + 1)

# Where the piece ends that starts here: space, dashes, or a word up to its hyphen.
def _end_of_piece(text: str, start: int, on_hyphens: bool) -> int:
    end = start
    while end < len(text) and text[end] in _SPACE:
        end += 1
    if end > start:
        return end
    if on_hyphens and start > 0 and _ends_word(text[start - 1]):
        end += _dashes(text, start)
        if end > start:
            return end
    end += 1
    while end < len(text) and text[end] not in _SPACE:
        if on_hyphens:
            if _is_hyphen(text, end):
                return end + 1
            if _ends_word(text[end - 1]) and _dashes(text, end) > 0:
                return end
        end += 1
    return end

class TextWrapper:
    def __init__(self, width: int = 70, initial_indent: str = "", subsequent_indent: str = "",
                 expand_tabs: bool = True, replace_whitespace: bool = True, fix_sentence_endings: bool = False,
                 break_long_words: bool = True, drop_whitespace: bool = True, break_on_hyphens: bool = True,
                 tabsize: int = 8, *, max_lines: int | None = None, placeholder: str = " [...]") -> None:
        self.width = width
        self.initial_indent = initial_indent
        self.subsequent_indent = subsequent_indent
        self.expand_tabs = expand_tabs
        self.replace_whitespace = replace_whitespace
        self.fix_sentence_endings = fix_sentence_endings
        self.break_long_words = break_long_words
        self.drop_whitespace = drop_whitespace
        self.break_on_hyphens = break_on_hyphens
        self.tabsize = tabsize
        self.max_lines = max_lines
        self.placeholder = placeholder

    def fill(self, text: str) -> str:
        return "\n".join(self.wrap(text))

    def wrap(self, text: str) -> list[str]:
        pieces = self._pieces(text)
        lines: list[str] = []
        if self.width <= 0:
            raise ValueError(f"invalid width {self.width} (must be > 0)")
        most = self.max_lines
        if most is not None:
            indent = self.subsequent_indent if most > 1 else self.initial_indent
            if len(indent) + len(self.placeholder.lstrip()) > self.width:
                raise ValueError("placeholder too large for max width")
        # The next one is the last one.
        pieces.reverse()
        while pieces:
            indent = self.subsequent_indent if lines else self.initial_indent
            width = self.width - len(indent)
            if self.drop_whitespace and lines and pieces[-1].strip() == "":
                pieces.pop()
            line: list[str] = []
            length = 0
            while pieces and length + len(pieces[-1]) <= width:
                length += len(pieces[-1])
                line.append(pieces.pop())
            if pieces and len(pieces[-1]) > width:
                self._break_word(pieces, line, 1 if width < 1 else width - length)
                length = sum([len(piece) for piece in line])
            if self.drop_whitespace and line and line[-1].strip() == "":
                length -= len(line.pop())
            if not line:
                continue
            is_rest = not pieces or self.drop_whitespace and len(pieces) == 1 and not pieces[0].strip()
            if most is None or len(lines) + 1 < most or is_rest and length <= width:
                lines.append(indent + "".join(line))
                continue
            while line and not (line[-1].strip() and length + len(self.placeholder) <= width):
                length -= len(line.pop())
            if line:
                lines.append(indent + "".join(line) + self.placeholder)
            elif lines and len(lines[-1].rstrip()) + len(self.placeholder) <= self.width:
                lines[-1] = lines[-1].rstrip() + self.placeholder
            else:
                lines.append(indent + self.placeholder.lstrip())
            break
        return lines

    def _pieces(self, text: str) -> list[str]:
        if self.expand_tabs:
            text = text.expandtabs(self.tabsize)
        if self.replace_whitespace:
            for space in _SPACE:
                text = text.replace(space, " ")
        pieces: list[str] = []
        at = 0
        while at < len(text):
            end = _end_of_piece(text, at, self.break_on_hyphens)
            piece = text[at:end]
            if self.fix_sentence_endings and piece == " " and pieces:
                before = pieces[-1].rstrip("\"'") if pieces[-1][-1] in "\"'" else pieces[-1]
                if len(pieces[-1]) - len(before) < 2 and len(before) > 1 and before[-1] in ".!?" and "a" <= before[-2] <= "z":
                    piece = "  "
            pieces.append(piece)
            at = end
        return pieces

    # As much as fits of a word that is too long for any line.
    def _break_word(self, pieces: list[str], line: list[str], left: int) -> None:
        if self.break_long_words and left > 0:
            end = left
            piece = pieces[-1]
            if self.break_on_hyphens and len(piece) > left:
                hyphen = piece.rfind("-", 0, left)
                if hyphen > 0 and piece[:hyphen].strip("-"):
                    end = hyphen + 1
            line.append(piece[:end])
            pieces[-1] = piece[end:]
        elif not line:
            line.append(pieces.pop())

def wrap(text: str, width: int = 70, *, initial_indent: str = "", subsequent_indent: str = "",
         expand_tabs: bool = True, replace_whitespace: bool = True, fix_sentence_endings: bool = False,
         break_long_words: bool = True, drop_whitespace: bool = True, break_on_hyphens: bool = True,
         tabsize: int = 8, max_lines: int | None = None, placeholder: str = " [...]") -> list[str]:
    return TextWrapper(width, initial_indent, subsequent_indent, expand_tabs, replace_whitespace,
                       fix_sentence_endings, break_long_words, drop_whitespace, break_on_hyphens, tabsize,
                       max_lines=max_lines, placeholder=placeholder).wrap(text)

def fill(text: str, width: int = 70, *, initial_indent: str = "", subsequent_indent: str = "",
         expand_tabs: bool = True, replace_whitespace: bool = True, fix_sentence_endings: bool = False,
         break_long_words: bool = True, drop_whitespace: bool = True, break_on_hyphens: bool = True,
         tabsize: int = 8, max_lines: int | None = None, placeholder: str = " [...]") -> str:
    return TextWrapper(width, initial_indent, subsequent_indent, expand_tabs, replace_whitespace,
                       fix_sentence_endings, break_long_words, drop_whitespace, break_on_hyphens, tabsize,
                       max_lines=max_lines, placeholder=placeholder).fill(text)

def shorten(text: str, width: int, *, initial_indent: str = "", subsequent_indent: str = "",
            fix_sentence_endings: bool = False, break_long_words: bool = True, break_on_hyphens: bool = True,
            placeholder: str = " [...]") -> str:
    wrapper = TextWrapper(width, initial_indent, subsequent_indent, fix_sentence_endings=fix_sentence_endings,
                          break_long_words=break_long_words, break_on_hyphens=break_on_hyphens,
                          max_lines=1, placeholder=placeholder)
    return wrapper.fill(" ".join(text.split()))

def dedent(text: str) -> str:
    lines = text.split("\n")
    first = ""
    last = ""
    for line in lines:
        if line and not line.isspace():
            first = line if not first or line < first else first
            last = line if line > last else last
    margin = 0
    while margin < len(first) and first[margin] in " \t" and first[margin] == last[margin]:
        margin += 1
    return "\n".join(["" if line.isspace() else line[margin:] for line in lines])

def indent(text: str, prefix: str) -> str:
    return "".join([line if line.isspace() else prefix + line for line in text.splitlines(True)])

def indent(text: str, prefix: str, predicate: Callable[[str], bool]) -> str:
    return "".join([prefix + line if predicate(line) else line for line in text.splitlines(True)])
