# Only on Windows: it starts the programs that every Windows has.
"""Runs other programs, and talks to them."""

import os
import subprocess
import tempfile
from pathlib import Path
from subprocess import DEVNULL, PIPE, STDOUT, CalledProcessError, Popen, TimeoutExpired

PYTHON = "python3"


def script(text: str, *words: str) -> list[str]:
    return [PYTHON, "-c", text, *words]


done = subprocess.run("echo one", shell=True, capture_output=True, text=True)
print(done, done.args, repr(done.stdout), repr(done.stderr))
print(subprocess.run(["cmd", "/c", "echo", "a  b"], capture_output=True).stdout)
print(subprocess.run("echo out& echo err>&2", shell=True, stdout=PIPE, stderr=STDOUT).stdout)
print(subprocess.run("exit 3", shell=True), subprocess.call(["cmd", "/c", "exit", "5"]), subprocess.call("exit -1", shell=True))
print(subprocess.check_output("echo hi", shell=True, text=True), subprocess.check_call("cd", shell=True, stdout=DEVNULL))
print(subprocess.getoutput("echo a& echo b>&2"), subprocess.getstatusoutput("echo no& exit 4"))
print(subprocess.run(["findstr", "a"], input="abc\nxyz\nbär\n", text=True, capture_output=True, encoding="utf-8"))
print(subprocess.run(["sort"], input=b"b\r\na\r\n", capture_output=True).stdout)

# The words of a command get to the program as they are.
words = ["a b", 'c"d', "", "e\\", 'f \\"g', "h i\\", "ü", "%PATH%", "x\ty", "\\\\server\\share\\"]
command = script("import sys; sys.stdout.reconfigure(encoding='utf-8'); print(sys.argv[1:])", *words)
print(subprocess.run(command, stdout=PIPE, encoding="utf-8").stdout)
print(subprocess.list2cmdline(words))

for command in ("echo bad& exit 9", "exit 2"):
    try:
        subprocess.run(command, shell=True, check=True, stdout=PIPE)
    except CalledProcessError as error:
        print(error, error.returncode, error.cmd, error.output, error.stderr)

folder = Path(tempfile.mkdtemp())
for missing in (["no-such-program", "x"], [str(folder / "none.exe")], str(folder), ""):
    try:
        subprocess.run(missing)
    except OSError as error:
        print(type(error).__name__, error, error.errno, error.winerror, error.filename)
for where in (folder / "none", ""):
    try:
        subprocess.run("cd", cwd=where, shell=True)
    except OSError as error:
        print(type(error).__name__, error, error.winerror)
print(subprocess.run("cd", cwd=folder, shell=True, stdout=PIPE, text=True).stdout.strip() == str(folder))
print(subprocess.run("echo %B% %a%", shell=True, env={"b": "x y", "A": "1", "a": "2"}, stdout=PIPE).stdout)
print(subprocess.run("echo %NEW%", shell=True, env={**os.environ, "NEW": "new"}, stdout=PIPE, text=True).stdout)

# What it writes goes to a file, and comes from one.
path = folder / "out.txt"
with open(path, "w") as out:
    subprocess.run("echo in the file", shell=True, stdout=out)
    print(subprocess.run("echo more& echo error>&2", shell=True, stdout=out, stderr=STDOUT, check=True).returncode)
print(path.read_bytes())
with open(path, "rb") as source:
    print(subprocess.run(["find", "/c", "/v", ""], stdin=source, stdout=PIPE).stdout)
os.remove(path)
os.rmdir(folder)

# Talking to one that goes on.
upper = script("import sys\nfor line in sys.stdin: print(line.strip().upper(), flush=True)")
with Popen(upper, stdin=PIPE, stdout=PIPE, text=True, bufsize=1) as process:
    for word in ("first", "second"):
        process.stdin.write(word + "\n")
        process.stdin.flush()
        print(repr(process.stdout.readline()))
    print(process.poll(), process.returncode)
    process.stdin.close()
    print(repr(process.stdout.read()), process.wait(), process.poll())
print(process.stdout.closed)

process = Popen("for %i in (1 2 3) do @echo line %i", shell=True, stdout=PIPE)
for line in process.stdout:
    print(line)
print(process.wait(), process.args)

both = script("import sys; print(sys.stdin.read()); print('done', file=sys.stderr); sys.exit(1)")
process = Popen(both, stdin=PIPE, stdout=PIPE, stderr=PIPE, text=True)
print(process.communicate("some\ntext"), process.returncode)

large = b"0123456789abcdef" * 20000
process = Popen(script("import sys; sys.stdout.buffer.write(sys.stdin.buffer.read())"), stdin=PIPE, stdout=PIPE)
answer, _ = process.communicate(large)
print(answer == large, len(answer))
print(subprocess.run(script("print('reads nothing')"), input=large, stdout=PIPE).stdout)

# One that takes too long.
slow = script("import time; print('early', flush=True); time.sleep(20)")
try:
    subprocess.run(slow, timeout=2, stdout=PIPE, text=True)
except TimeoutExpired as error:
    print(error, error.timeout, repr(error.output), error.stderr)
process = Popen(slow, stdout=PIPE)
try:
    process.wait(timeout=0.05)
except TimeoutExpired as error:
    print(error)
try:
    process.communicate(timeout=0.05)
except TimeoutExpired as error:
    print(error.output)
print(process.poll())
process.terminate()
print(process.wait(), process.returncode)
process.kill()
with Popen(slow, stdout=PIPE) as process:
    try:
        process.send_signal(9)
    except ValueError as error:
        print(error)
    process.kill()
print(process.returncode)

for act in (
    lambda: subprocess.run(["a\0b"], text=True),
    lambda: subprocess.run("cd", env={"a=b": "c"}, text=True),
    lambda: subprocess.run("cd", env={"a": "b\0"}, text=True),
    lambda: subprocess.run("cd", cwd="a\0b", text=True),
):
    try:
        act()
    except ValueError as error:
        print(error)

# How the window of a program looks, and what else only Windows knows.
info = subprocess.STARTUPINFO(dwFlags=subprocess.STARTF_USESHOWWINDOW, wShowWindow=subprocess.SW_HIDE)
other = info.copy()
other.dwFlags |= subprocess.STARTF_FORCEOFFFEEDBACK
print(info.dwFlags, info.wShowWindow, other.dwFlags)
flags = subprocess.CREATE_NO_WINDOW | subprocess.BELOW_NORMAL_PRIORITY_CLASS
print(subprocess.run("echo hidden", shell=True, startupinfo=info, creationflags=flags, stdout=PIPE).stdout)
print(subprocess.call("exit 7", shell=True, startupinfo=other, close_fds=False))
print(os.system("exit 3"), os.system("exit -1"), os.system("exit 259"), os.system("echo from the shell"))
