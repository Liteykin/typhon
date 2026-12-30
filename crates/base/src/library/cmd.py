# Later: Cmd.complete Cmd.complete_help Cmd.completedefault Cmd.completenames Cmd.get_names
# Shells that read a line and call the method for its first word. The compiler tells `_commands`
# and `_command` which methods a class has.
import string
import sys
from io import TextIOBase

PROMPT = "(Cmd) "
IDENTCHARS = string.ascii_letters + string.digits + "_"

def _told(value: bool | None) -> bool | None:
    return value

# The text of a docstring without the spaces that only fit the code around it.
def _without_indent(text: str) -> str:
    lines = text.expandtabs().split("\n")
    margin = min([len(line) - len(line.lstrip()) for line in lines[1:] if line.strip()], default=0)
    lines = [lines[0].lstrip()] + [line[margin:] for line in lines[1:]]
    while lines and not lines[-1]:
        lines.pop()
    while lines and not lines[0]:
        lines.pop(0)
    return "\n".join(lines)

class Cmd:
    prompt = PROMPT
    identchars = IDENTCHARS
    ruler = "="
    lastcmd = ""
    intro: str | None = None
    doc_leader = ""
    doc_header = "Documented commands (type help <topic>):"
    misc_header = "Miscellaneous help topics:"
    undoc_header = "Undocumented commands:"
    nohelp = "*** No help on %s"
    use_rawinput = True

    def __init__(
        self, completekey: str = "tab", stdin: TextIOBase | None = None, stdout: TextIOBase | None = None,
    ) -> None:
        self.stdin: TextIOBase = sys.stdin if stdin is None else stdin
        self.stdout: TextIOBase = sys.stdout if stdout is None else stdout
        self.cmdqueue: list[str] = []
        self.completekey = completekey

    def _commands(self) -> str:
        return "do_help\0List available commands with \"help\" or detailed help with \"help cmd\".\0"

    def _command(self, name: str, line: str) -> bool | None:
        if name == "do_help":
            return _told(self.do_help(line))
        return None

    # The names of the methods, and their docstrings.
    def _found(self) -> dict[str, str]:
        parts = self._commands().split("\0")
        found: dict[str, str] = {}
        for at in range(0, len(parts) - 1, 2):
            found.setdefault(parts[at], parts[at + 1])
        return found

    def cmdloop(self, intro: str | None = None) -> None:
        self.preloop()
        if intro is not None:
            self.intro = intro
        if self.intro:
            self.stdout.write(self.intro + "\n")
        stop: bool | None = None
        while not stop:
            if self.cmdqueue:
                line = self.cmdqueue.pop(0)
            elif self.use_rawinput:
                try:
                    line = input(self.prompt)
                except EOFError:
                    line = "EOF"
            else:
                self.stdout.write(self.prompt)
                self.stdout.flush()
                line = self.stdin.readline()
                line = line.rstrip("\r\n") if line else "EOF"
            line = self.precmd(line)
            stop = self.onecmd(line)
            stop = self.postcmd(stop, line)
        self.postloop()

    def precmd(self, line: str) -> str:
        return line

    def postcmd(self, stop: bool | None, line: str) -> bool | None:
        return stop

    def preloop(self) -> None:
        pass

    def postloop(self) -> None:
        pass

    def parseline(self, line: str) -> tuple[str | None, str | None, str]:
        line = line.strip()
        if not line:
            return None, None, line
        if line[0] == "?":
            line = "help " + line[1:]
        elif line[0] == "!":
            if "do_shell" not in self._found():
                return None, None, line
            line = "shell " + line[1:]
        end = 0
        while end < len(line) and line[end] in self.identchars:
            end += 1
        return line[:end], line[end:].strip(), line

    def onecmd(self, line: str) -> bool | None:
        name, rest, line = self.parseline(line)
        if not line:
            return _told(self.emptyline())
        if name is None:
            return _told(self.default(line))
        self.lastcmd = "" if line == "EOF" else line
        if not name or "do_" + name not in self._found():
            return _told(self.default(line))
        return self._command("do_" + name, rest or "")

    def emptyline(self) -> bool | None:
        if self.lastcmd:
            return self.onecmd(self.lastcmd)
        return None

    def default(self, line: str) -> bool | None:
        self.stdout.write(f"*** Unknown syntax: {line}\n")
        return None

    def do_help(self, arg: str) -> bool | None:
        found = self._found()
        if arg:
            if "help_" + arg in found:
                self._command("help_" + arg, "")
                return None
            doc = _without_indent(found.get("do_" + arg, ""))
            self.stdout.write((doc if doc else self.nohelp.replace("%s", arg)) + "\n")
            return None
        names = sorted(found)
        topics = {name[5:] for name in names if name.startswith("help_")}
        documented: list[str] = []
        others: list[str] = []
        for name in names:
            if name.startswith("do_"):
                word = name[3:]
                if word in topics or found[name]:
                    topics.discard(word)
                    documented.append(word)
                else:
                    others.append(word)
        self.stdout.write(self.doc_leader + "\n")
        self.print_topics(self.doc_header, documented, 15, 80)
        self.print_topics(self.misc_header, sorted(topics), 15, 80)
        self.print_topics(self.undoc_header, others, 15, 80)
        return None

    def print_topics(self, header: str, cmds: list[str], cmdlen: int, maxcol: int) -> None:
        if cmds:
            self.stdout.write(header + "\n")
            if self.ruler:
                self.stdout.write(self.ruler * len(header) + "\n")
            self.columnize(cmds, maxcol - 1)
            self.stdout.write("\n")

    # Fills columns that are as wide as they need to be, in as few rows as fit. If none fit, each
    # text gets a line.
    def columnize(self, list: list[str], displaywidth: int = 80) -> None:
        if not list:
            self.stdout.write("<empty>\n")
            return
        rows, widths, columns = 1, [0], [list]
        while rows < len(list):
            columns = [list[at:at + rows] for at in range(0, len(list), rows)]
            widths = [max([len(text) for text in column]) for column in columns]
            if sum(widths) + 2 * len(widths) - 2 <= displaywidth:
                break
            rows += 1
        if rows == len(list):
            widths, columns = [0], [list]
        for row in range(rows):
            texts = [column[row] if row < len(column) else "" for column in columns]
            while texts and not texts[-1]:
                texts.pop()
            self.stdout.write("  ".join([text.ljust(width) for text, width in zip(texts, widths)]) + "\n")
