"""Shells that call a method for the first word of each line."""

import cmd
import io
import sys


class Shell(cmd.Cmd):
    """Adds numbers."""

    prompt = "> "
    use_rawinput = False
    total: int = 0

    def do_add(self, arg: str) -> None:
        """Adds a number.

        The total is shown.
            Even this.
        """
        try:
            self.total += int(arg)
        except ValueError:
            print("not a number:", repr(arg))
            return
        print("total", self.total)

    def do_quit(self, arg: str) -> bool:
        return True

    def do_long_name(self, arg: str) -> None:
        "One line."

    def do_shell(self, arg: str) -> None:
        "Runs a shell."
        print("shell", repr(arg))

    def do_EOF(self, arg: str) -> bool:
        """Ends the shell."""
        print("end")
        return True

    do_q = do_EOF

    def help_topic(self) -> None:
        print("about the topic")

    def help_quit(self) -> None:
        print("quits")

    def other(self) -> None:
        print("never called")


class Told(Shell):
    """Shows when each method is called."""

    intro = "hello"
    ruler = "-"
    nohelp = "nothing about %s"
    doc_header = "What there is:"

    def precmd(self, line: str) -> str:
        print("before", repr(line))
        return line.lower() if line != "EOF" else line

    def postcmd(self, stop: bool | None, line: str) -> bool | None:
        print("after", stop, repr(line))
        return stop

    def preloop(self) -> None:
        print("start")

    def postloop(self) -> None:
        print("done")

    def emptyline(self) -> None:
        pass

    def default(self, line: str) -> None:
        print("what is", repr(line))

    def do_add(self, arg: str) -> None:
        """Adds twice."""
        super().do_add(arg)
        return super().do_add(arg)


class Both(cmd.Cmd):
    def do_own(self, arg: str) -> bool:
        print("own", arg)
        return arg == "stop"


def run(shell: cmd.Cmd, text: str) -> None:
    out = io.StringIO()
    shell.stdin, shell.stdout = io.StringIO(text), out
    shell.cmdloop()
    print(repr(out.getvalue()))


LINES = "help\nhelp add\nhelp quit\nhelp none\nhelp long_name\n? add\n?\nhelp topic\nwhat is\nadd  1 \n\nadd\n!ls -l\n!\n"
run(Shell(), LINES)
run(Shell(), "add 3\nquit\nadd 4\n")
run(Told(), LINES)
run(Told(), "ADD 1\nQuit\n")
shell = Shell()
for line in ["add 1", "  add", "add;1", "1x", "?", "!x y", "", "_a b", "a-b c", "EOF", " ", "add\t2", "é 1", "?add", "!"]:
    print(repr(line), shell.parseline(line))
print(cmd.Cmd().parseline("!x y"), cmd.Cmd().parseline("? x"))
print(shell.onecmd("add 5"), repr(shell.lastcmd), shell.onecmd(""), shell.onecmd("nope"), shell.onecmd("quit"))
print(shell.onecmd("EOF"), repr(shell.lastcmd), shell.onecmd(""), shell.identchars == cmd.IDENTCHARS, cmd.PROMPT)
told = Told()
told.cmdqueue = ["add 7", "", "quit", "left"]
told.cmdloop("another intro")
print(told.cmdqueue, told.intro)
both = Both()
print(both.onecmd("own 2"), both.onecmd("own stop"), both.onecmd("add 1"))
both.onecmd("help")
both.onecmd("help help")
shell.onecmd("help q")
print(shell.onecmd("q"))
for width in (80, 30, 12, 3):
    shell.columnize(["a", "bb", "ccc", "dddd"] * len(sys.argv) * 5, displaywidth=width)
shell.columnize([])
shell.columnize(["one"])
shell.print_topics("Head", ["x", "y"], 15, 80)
shell.print_topics("Head", [], 15, 80)
