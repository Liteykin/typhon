# Only on Unix: it starts the programs that every Unix has.
"""Runs other programs and talks to them."""

import os
import subprocess
import sys
import tempfile
from pathlib import Path
from subprocess import DEVNULL, PIPE, STDOUT, CalledProcessError, Popen, TimeoutExpired

UPPER = ["tr", "a-z", "A-Z"]

done = subprocess.run(["echo", "one", "two  three"], capture_output=True, text=True)
print(done, done.args, done.stdout.split(), repr(done.stderr))
print(subprocess.run(["sh", "-c", "echo out; echo err >&2; exit 3"], stdout=PIPE, stderr=STDOUT))
print(subprocess.run("echo $((1 + 2)) | cat", shell=True, stdout=PIPE, encoding="utf-8"))
print(subprocess.run(("true",)), subprocess.run("false", stdout=DEVNULL).returncode)
print(subprocess.run(UPPER, input="hällo\n", text=True, capture_output=True).stdout)
print(subprocess.run(UPPER, input=b"bytes\r\n", capture_output=True).stdout)
print(repr(subprocess.run(["printf", r"a\r\nb\rc\n"], capture_output=True, universal_newlines=True).stdout))
print(subprocess.run(["printf", r"\377a"], capture_output=True, errors="replace").stdout)
print(subprocess.check_output(["cat"], input=b"abc"), subprocess.check_output("echo hi", shell=True, text=True))
print(subprocess.call(["sh", "-c", "exit 5"]), subprocess.check_call(["true"]))
print(subprocess.getoutput("echo a; echo b >&2"), subprocess.getstatusoutput("echo no; exit 4"))

for command in (["sh", "-c", "echo bad; exit 9"], ["sh", "-c", "kill -9 $$"]):
    try:
        subprocess.run(command, check=True, stdout=PIPE)
    except CalledProcessError as error:
        print(error, error.returncode, error.cmd, error.output, error.stderr)
    try:
        subprocess.check_output(command, text=True, stderr=DEVNULL)
    except CalledProcessError as error:
        print(repr(error.stdout), error.cmd)
try:
    subprocess.check_call("exit 2", shell=True)
except subprocess.SubprocessError as error:
    print(type(error).__name__, error)

folder = Path(tempfile.mkdtemp())
for missing in (["/no/such/program"], ["no-such-program", "x"], [str(folder)]):
    try:
        subprocess.run(missing)
    except (FileNotFoundError, PermissionError) as error:
        print(type(error).__name__, str(error).replace(str(folder), "FOLDER"), error.errno)
try:
    subprocess.run(["true"], cwd="/no/such/folder")
except FileNotFoundError as error:
    print(error, error.filename)
print(subprocess.run(["pwd", "-P"], cwd=folder, stdout=PIPE, text=True).stdout.strip() == os.path.realpath(folder))
print(subprocess.run(["env"], env={"A": "1", "B": "x y"}, stdout=PIPE).stdout)
print(subprocess.run(["sh", "-c", "echo $NEW"], env={**os.environ, "NEW": "new"}, stdout=PIPE, text=True).stdout)
os.environ["NEW"] = "newer"
print(subprocess.run(["sh", "-c", "echo $NEW"], env=os.environ, stdout=PIPE, text=True).stdout)

# What it writes goes to a file, and comes from one.
path = folder / "out.txt"
with open(path, "w") as out:
    subprocess.run(["echo", "in the file"], stdout=out)
    print(subprocess.run(["sh", "-c", "echo more; echo error >&2"], stdout=out, stderr=STDOUT, check=True).returncode)
print(path.read_text())
with open(path, "rb") as source:
    print(subprocess.run(["wc", "-l"], stdin=source, stdout=PIPE).stdout.strip())

# Talking to one that goes on.
with Popen(["cat"], stdin=PIPE, stdout=PIPE, text=True, bufsize=1) as process:
    for word in ("first", "second", "dritte Zeile ü"):
        process.stdin.write(word + "\n")
        process.stdin.flush()
        print(repr(process.stdout.readline()))
    print(process.poll(), process.returncode)
    process.stdin.close()
    print(repr(process.stdout.read()), process.wait(), process.poll())
print(process.stdout.closed, process)

process = Popen(["sh", "-c", "for i in 1 2 3; do echo line $i; done; printf end"], stdout=PIPE)
for line in process.stdout:
    print(line)
print(process.wait(), process.args)

process = Popen("cat; echo done >&2; exit 1", shell=True, stdin=PIPE, stdout=PIPE, stderr=PIPE, text=True)
print(process.communicate("some text"), process.returncode)

large = b"0123456789abcdef" * 20000
process = Popen(["cat"], stdin=PIPE, stdout=PIPE)
answer, _ = process.communicate(large)
print(answer == large, len(answer))
print(subprocess.run(["head", "-c", "5"], input=large, stdout=PIPE).stdout)

# One that takes too long.
try:
    subprocess.run(["sh", "-c", "echo early; exec sleep 20"], timeout=0.3, stdout=PIPE, text=True)
except TimeoutExpired as error:
    print(error, error.cmd, error.timeout, error.output, error.stderr)
process = Popen(["sleep", "20"])
try:
    process.wait(timeout=0)
except TimeoutExpired as error:
    print(error)
print(process.poll())
process.terminate()
print(process.wait(), process.returncode)
process = Popen(["sleep", "20"], start_new_session=True)
print(os.getsid(process.pid) == process.pid)
process.kill()
print(process.wait(timeout=10))
process.kill()

for act in (
    lambda: subprocess.run(["cat"], input="a", stdin=PIPE, text=True),
    lambda: subprocess.run(["cat"], capture_output=True, stdout=PIPE, text=True),
    lambda: subprocess.run(["a\0b"], text=True),
    lambda: subprocess.run(["env"], env={"a=b": "c"}, text=True),
):
    try:
        act()
    except ValueError as error:
        print(error)
print(subprocess.list2cmdline(["a b", 'c"d', "e\\", "", 'f \\"g', "h i\\"]))
print(subprocess.CompletedProcess(["x"], 0, "out"))
failed = CalledProcessError(-15, "x")
print(failed, repr(failed), CalledProcessError(-99, ["a"], "out", "err"))
print(repr(TimeoutExpired(["a"], 1.5)), len(sys.argv))

# What is only known while this runs, and what nobody asked for.
for flag in (len(sys.argv) > 1, len(sys.argv) == 1):
    done = subprocess.run(["echo", "a b"], text=flag, stdout=PIPE)
    print(done, type(done.stdout), len(done.stdout))
    print(subprocess.check_output(["echo", "a"], text=flag))
    p = subprocess.Popen(["cat"], universal_newlines=flag, stdin=PIPE, stdout=PIPE)
    print(p.communicate("x")[0]) if flag else print(p.communicate(b"x"))
encoding = "latin-1" if len(sys.argv) == 1 else None
print(subprocess.check_output(["printf", r"\344"], encoding=encoding))


def show(process: subprocess.Popen[str]) -> None:
    for line in process.stdout:
        print(line, end="")


show(subprocess.Popen("ls /usr | sort | head -3", shell=True, stdout=PIPE, text=True))
p = subprocess.Popen(["printf", r"a b\nc d\n"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
out, err = p.communicate()
print(out.decode(), err, len(out), out.split())
for line in out.splitlines():
    print(line.decode().strip(), line.startswith(b"a"))
if p.returncode != 0 or err:
    print("failed")
text = out.decode().strip()
print(text.upper(), [int(x, 16) for x in text.split()])
subprocess.Popen(["cat"], stdin=subprocess.PIPE).communicate(b"only in\n")
print(subprocess.Popen(["cat"], stdin=subprocess.PIPE, stdout=subprocess.PIPE).communicate(b"in\n")[0])

reads, writes = os.pipe()
print(subprocess.run(["sh", "-c", f"echo passed >&{writes}"], pass_fds=(writes,)).returncode, os.read(reads, 100))
for run in (
    lambda: subprocess.run(["true"], pass_fds=(99,)), lambda: subprocess.run(["true"], pass_fds=(-1,)),
    lambda: subprocess.run(["true"], creationflags=1), lambda: os.system("a\0b"),
):
    try:
        run()
    except (OSError, ValueError) as error:
        print(type(error).__name__, error)
