# Options as C programs have them: single letters after `-`, and words after `--`.
import os
def RefuseLater(allowed: bool, text: str) -> None: ...

class GetoptError(Exception):
    def __init__(self, msg: str, opt: str = "") -> None:
        self.msg = msg
        self.opt = opt
        super().__init__(msg, opt)

    def __str__(self) -> str:
        return self.msg

error = GetoptError

class _Reader:
    def __init__(self, args: list[str], letters: str, words: list[str]) -> None:
        self.found: list[tuple[str, str]] = []
        self.args = args
        self.letters = letters
        self.words = words

    # The next argument is what this option wants.
    def _next(self, shown: str, option: str) -> str:
        if not self.args:
            raise GetoptError(f"option {shown} requires argument", option)
        return self.args.pop(0)

    # The word that starts like this, with a `=` if it takes an argument, or `=?` if it can.
    def _known(self, option: str) -> str:
        fitting = [word for word in self.words if word.startswith(option)]
        if not fitting:
            raise GetoptError(f"option --{option} not recognized", option)
        for end in ("", "=", "=?"):
            if option + end in fitting:
                return option + end
        if len(fitting) > 1:
            shown = ", ".join(fitting)
            raise GetoptError(f"option --{option} not a unique prefix; possible options: {shown}", option)
        return fitting[0]

    def read_word(self, text: str) -> None:
        option, has_value, value = text.partition("=")
        known = self._known(option)
        option = known.rstrip("?").rstrip("=")
        if known == option:
            if has_value:
                raise GetoptError(f"option --{option} must not have an argument", option)
        elif not has_value and not known.endswith("?"):
            value = self._next("--" + option, option)
        self.found.append(("--" + option, value))

    def read_letters(self, text: str) -> None:
        at = 0
        while at < len(text):
            letter = text[at]
            at += 1
            place = -1 if letter == ":" else self.letters.find(letter)
            if place < 0:
                raise GetoptError(f"option -{letter} not recognized", letter)
            value = ""
            if self.letters.startswith(":", place + 1):
                value = text[at:]
                at = len(text)
                if not value and not self.letters.startswith("::", place + 1):
                    value = self._next("-" + letter, letter)
            self.found.append(("-" + letter, value))

    # Reads the options up to `--` or something else. That stays there.
    def read(self) -> bool:
        while self.args and self.args[0].startswith("-") and self.args[0] != "-":
            text = self.args.pop(0)
            if text == "--":
                return False
            if text.startswith("--"):
                self.read_word(text[2:])
            else:
                self.read_letters(text[1:])
        return True

def getopt(args: list[str], shortopts: str, longopts: list[str] = []) -> tuple[list[tuple[str, str]], list[str]]:
    reader = _Reader(args.copy(), shortopts, longopts)
    reader.read()
    return reader.found, reader.args

def getopt(args: list[str], shortopts: str, longopts: str) -> tuple[list[tuple[str, str]], list[str]]:
    return getopt(args, shortopts, [longopts])

def gnu_getopt(args: list[str], shortopts: str, longopts: list[str] = []) -> tuple[list[tuple[str, str]], list[str]]:
    RefuseLater(not shortopts.startswith("-"), "`gnu_getopt` with a `-` before the letters is not supported yet")
    stops = shortopts.startswith("+") or bool(os.environ.get("POSIXLY_CORRECT"))
    reader = _Reader(args.copy(), shortopts.removeprefix("+"), longopts)
    others: list[str] = []
    while reader.read() and reader.args and not stops:
        others.append(reader.args.pop(0))
    return reader.found, others + reader.args

def gnu_getopt(args: list[str], shortopts: str, longopts: str) -> tuple[list[tuple[str, str]], list[str]]:
    return gnu_getopt(args, shortopts, [longopts])
