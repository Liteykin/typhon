# Only on Unix: it needs a terminal of its own.
"""Examples and tests on a terminal, where the results have colours.

>>> 1 + 1
2
>>> 1 + 2
4
"""

import doctest
import os
import re
import sys
import termios
import unittest


class Numbers(unittest.TestCase):
    def test_right(self) -> None:
        self.assertEqual(1, 1)

    def test_again(self) -> None:
        self.assertIn(1, [1])

    def test_skipped(self) -> None:
        self.skipTest("later")


def on_terminal(name: str) -> str:
    """What a child with its own terminal prints."""
    sys.stdout.flush()
    child, master = os.forkpty()
    if child == 0:
        try:
            if name == "examples":
                print(doctest.testmod(verbose=True))
            else:
                unittest.main(argv=["program", "-v"], exit=False)
            sys.stdout.flush()
        except BaseException as error:
            print("stopped", type(error))
        finally:
            # On macOS, what nobody has read yet goes away together with this child.
            termios.tcdrain(1)
            os._exit(0)
    parts: list[bytes] = []
    try:
        while part := os.read(master, 4096):
            parts.append(part)
    except OSError:
        # Linux says so when the other end is closed.
        pass
    os.waitpid(child, 0)
    text = b"".join(parts).decode().replace("\r\n", "\n").replace("\x1b", "<esc>")
    # Where the file is and how long the tests took is different each time.
    return re.sub(r"in \d+\.\d+s", "in no time", re.sub(r'File ".*[/\\]', 'File "', text))


os.environ["TERM"] = "xterm"
for name in ("NO_COLOR", "FORCE_COLOR", "PYTHON_COLORS"):
    os.environ.pop(name, None)
print(on_terminal("examples"))
print(on_terminal("tests"))
os.environ["NO_COLOR"] = "1"
print(on_terminal("examples"))
