# Only on Unix: `os` only knows these numbers there
"""What the system says about itself, its processes and their users."""

import os
import posix
import sys

print(os.sysconf("SC_PAGE_SIZE") == os.sysconf(os.sysconf_names["SC_PAGESIZE"]), os.sysconf("SC_CLK_TCK"))
print(os.sysconf("SC_NPROCESSORS_ONLN") == os.cpu_count() == os.process_cpu_count())
print(os.pathconf("/", "PC_NAME_MAX"), os.pathconf("/", "PC_LINK_MAX"), os.fpathconf(0, os.pathconf_names["PC_PIPE_BUF"]))
print(os.confstr("CS_PATH"), os.confstr(os.confstr_names["CS_PATH"]))
print("SC_NOTHING" in os.sysconf_names, "PC_PATH_MAX" in os.pathconf_names)

disk = os.statvfs("/")
print(disk.f_bsize, disk[1], disk.f_blocks, disk.f_files > 0, disk.f_flag & os.ST_RDONLY, disk.f_namemax, len(disk))
print(repr(disk).split("=")[0], repr(disk).count("="))
file = os.open("/", os.O_RDONLY)
print(os.fstatvfs(file).f_blocks == disk.f_blocks, os.statvfs(file).f_frsize == disk.f_frsize)

times = os.times()
print(times.user >= 0, times[1] >= 0, times.children_user, times.elapsed > 0, len(times), repr(times).split("=")[0])
print(all(load >= 0 for load in os.getloadavg()), len(os.getloadavg()))
print(os.getgroups(), os.getgrouplist("root", 0) != [], os.getgrouplist("daemon", 1)[:2])

# Only an administrator can take back what was already given away.
start_at = os.getpriority(os.PRIO_PROCESS, 0)
print(start_at, os.setpriority(os.PRIO_PROCESS, os.getpid(), start_at + 3))
print(os.getpriority(os.PRIO_PROCESS, 0), os.nice(0), os.getpriority(os.PRIO_PGRP, 0) <= start_at + 3)
print(os.sched_get_priority_min(os.SCHED_RR), os.sched_get_priority_max(os.SCHED_FIFO), os.sched_yield(), os.sync())


def start(code: int) -> int:
    process = os.fork()
    if process == 0:
        os._exit(code)
    return process


process = start(3)
found, status, usage = os.wait4(process, 0)
print(found == process, os.waitstatus_to_exitcode(status), usage.ru_maxrss > 0, usage.ru_utime >= 0)
process = start(4)
found, status, usage = os.wait3(0)
print(found == process, os.WEXITSTATUS(status), len(usage))
process = start(5)
result = os.waitid(os.P_PID, process, os.WEXITED | os.WNOWAIT)
if result is not None:
    print(result.si_pid == process, result.si_uid == os.getuid(), result.si_status, result.si_code == os.CLD_EXITED, result.si_signo)
    print(repr(result).split("=")[0], os.waitpid(process, 0)[1])
process = start(6)
os.waitpid(process, 0)
for status in (0, 1, 9, 127, 128, 139, 256, 0x137F, 0x117F, 0x127F, 0xFFFF, 0x1300, 0xFF00, 0x107F):
    print(
        os.WIFEXITED(status), os.WIFSIGNALED(status), os.WIFSTOPPED(status), os.WIFCONTINUED(status), os.WCOREDUMP(status),
        os.WSTOPSIG(status), os.WTERMSIG(status), os.WEXITSTATUS(status),
    )


def fails(what: int) -> None:
    try:
        if what == 0:
            os.sysconf("SC_NOTHING")
        elif what == 1:
            os.sysconf(99999)
        elif what == 2:
            os.pathconf("/nothing", "PC_NAME_MAX")
        elif what == 3:
            os.confstr(9999)
        elif what == 4:
            os.statvfs("/nothing")
        elif what == 5:
            os.waitid(os.P_ALL, 0, os.WEXITED)
        elif what == 6:
            os.wait3(0)
        elif what == 7:
            os.sched_get_priority_max(77)
        elif what == 8:
            os.getgrouplist("root\0", 0)
        elif what == 9 and os.getuid() != 0:
            os.setuid(0)
        elif what == 10 and os.getuid() != 0:
            os.setreuid(0, 0)
        elif what == 11 and os.getuid() != 0:
            os.initgroups("root", 0)
        elif what == 12 and os.getuid() != 0:
            os.setgroups([0])
        elif what == 13 and os.getuid() != 0:
            os.mknod("/nothing/x")
    except (OSError, ValueError) as error:
        print(what, type(error).__name__, error)


for what in range(14):
    fails(what)
os.setuid(os.getuid())
os.setgid(os.getgid())
os.setegid(os.getegid())
os.setreuid(-1, os.geteuid())
os.setpgrp()
print(os.getpgrp() == os.getpid(), os.altsep, posix.sysconf("SC_CLK_TCK"), posix.getuid() == os.getuid(), len(sys.argv))
