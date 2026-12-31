# Only on Unix: only there a program can become another one
"""Programs that `os` starts in all of its ways, and the variables that they get."""

import os
import subprocess
import sys

flush = sys.stdout.flush


def show(process: int) -> None:
    status = os.waitpid(process, 0)[1]
    print(os.WIFEXITED(status), os.waitstatus_to_exitcode(status))
    flush()


# What a program gets are the variables that `os.environ` has when it starts.
say = 'echo "[$ONE] [$TWO]"'
os.environ["ONE"] = "first"
os.system(say)
subprocess.run(["sh", "-c", say])
os.putenv("TWO", "put")
os.system(say)
print("TWO" in os.environ, os.getenv("TWO"))
os.environ["TWO"] = "own"
flush()
subprocess.run(say, shell=True)
os.unsetenv("ONE")
os.system(say)
print(os.environ["ONE"])
os.reload_environ()
print("ONE" in os.environ, os.environ["TWO"])
del os.environ["TWO"]
flush()
os.system(say)
os.environb[b"ONE"] = b"bytes"
print(os.environb[b"ONE"], os.getenvb(b"ONE"), os.getenvb(b"NONE"), os.getenvb(b"NONE", b"-"), b"ONE" in os.environb)
print(os.environ["ONE"], os.supports_bytes_environ, os.environb.get(b"NONE"))
flush()
os.system(say)

with os.popen("echo out; exit 3") as found:
    print(found.read())
found = os.popen("printf 'a\\nb\\n'")
for line in found:
    print(line.rstrip(), end=";")
print(found.close())
found = os.popen("exit 3")
print(found.readlines(), found.close(), found.closed)
print(os.popen("kill -9 $$").close())
flush()
to = os.popen("cat -n", "w")
to.write("some\n")
print("lines", file=to)
print(to.close())
flush()

print(os.spawnl(os.P_WAIT, "/bin/sh", "sh", "-c", "exit 4"), os.spawnlp(os.P_WAIT, "sh", "sh", "-c", "kill $$"))
print(os.spawnv(os.P_WAIT, "/nothing", ["nothing"]))
flush()
print(os.spawnve(os.P_WAIT, "/bin/sh", ["sh", "-c", say], {"ONE": "1", "TWO": "2"}))
flush()
print(os.spawnvpe(os.P_WAIT, "sh", ("sh", "-c", say), {"ONE": "3", "PATH": "/nothing:/bin"}))
flush()
show(os.spawnvp(os.P_NOWAIT, "sh", ["sh", "-c", "exit 5"]))

variables = {"ONE": "x"}
show(os.posix_spawn("/bin/sh", ["sh", "-c", say], variables))
reads, writes = os.pipe()
actions = [(os.POSIX_SPAWN_DUP2, writes, 1), (os.POSIX_SPAWN_CLOSE, reads)]
show(os.posix_spawnp("sh", ["sh", "-c", "echo piped"], variables, file_actions=actions))
show(os.posix_spawn("/bin/sh", ["sh", "-c", 'test "$PATH" && echo all'], os.environ))
print(os.read(reads, 100))
flush()
show(os.posix_spawn("/bin/cat", ["cat"], variables, file_actions=[(os.POSIX_SPAWN_OPEN, 0, "/dev/null", os.O_RDONLY, 0)]))


def fails(what: int) -> None:
    try:
        if what == 0:
            os.posix_spawn("/nothing", ["a"], variables)
        elif what == 1:
            os.posix_spawnp("no-such-program", ["a"], variables)
        elif what == 2:
            os.execv("/nothing", ["a"])
        elif what == 3:
            os.execve("/nothing", ["a"], variables)
        elif what == 4:
            os.execvp("no-such-program", ["a"])
        elif what == 5:
            os.execv("/bin/sh", [])
        elif what == 6:
            os.execve("/bin/sh", [""], variables)
        elif what == 7:
            os.execve("/bin/sh", ["a"], {"a=b": "c"})
        elif what == 8:
            os.execv("a\0", ["a"])
        elif what == 9:
            os.execv("/bin/sh", ["a\0"])
        elif what == 10:
            os.popen("ls", "rb")
        elif what == 11:
            os.popen("ls", "r", 0)
        elif what == 12:
            os.putenv("a=b", "c")
        elif what == 13:
            os.unsetenv("a=b")
        elif what == 14:
            os.spawnv(os.P_WAIT, "/bin/sh", [])
        elif what == 15:
            os.posix_spawn("/bin/sh", [], variables)
        elif what == 16:
            os.execvpe("no-such-program", ["a"], variables)
        elif what == 17:
            os.register_at_fork()
        else:
            print(os.environb[b"NONE"])
    except (OSError, ValueError, TypeError, KeyError) as error:
        print(what, type(error).__name__, error)


for what in range(19):
    fails(what)

os.register_at_fork(before=lambda: print("before"), after_in_parent=lambda: print("parent"))
os.register_at_fork(before=lambda: print("first"), after_in_child=lambda: print("child"))
flush()
if (process := os.fork()) == 0:
    flush()
    os._exit(0)
show(process)

for way in range(4):
    if (process := os.fork()) == 0:
        flush()
        if way == 0:
            os.execl("/bin/sh", "sh", "-c", "echo execl")
        elif way == 1:
            os.execlp("sh", "sh", "-c", "echo execlp")
        elif way == 2:
            os.execvp("sh", ["sh", "-c", say])
        os.execvpe("sh", ["sh", "-c", say], {"TWO": "own", "PATH": "/bin"})
    show(process)
flush()
os.execve("/bin/sh", ["sh", "-c", "echo last $ONE"], variables)
