# The signals of Windows. The first two are for `os.kill` with a group of programs.
from enum import IntEnum

class Signals(IntEnum):
    CTRL_C_EVENT = 0
    CTRL_BREAK_EVENT = 1
    SIGINT = 2
    SIGILL = 4
    SIGFPE = 8
    SIGSEGV = 11
    SIGTERM = 15
    SIGBREAK = 21
    SIGABRT = 22

NSIG = 23

CTRL_C_EVENT = Signals.CTRL_C_EVENT
CTRL_BREAK_EVENT = Signals.CTRL_BREAK_EVENT
SIGINT = Signals.SIGINT
SIGILL = Signals.SIGILL
SIGFPE = Signals.SIGFPE
SIGSEGV = Signals.SIGSEGV
SIGTERM = Signals.SIGTERM
SIGBREAK = Signals.SIGBREAK
SIGABRT = Signals.SIGABRT

# What only other systems have. Programs don't see it here, and no signal has this number.
class Sigmasks(IntEnum):
    SIG_BLOCK = 0
    SIG_UNBLOCK = 1
    SIG_SETMASK = 2

SIGALRM = Signals.CTRL_C_EVENT
SIGBUS = Signals.CTRL_C_EVENT
SIGCHLD = Signals.CTRL_C_EVENT
SIGCONT = Signals.CTRL_C_EVENT
SIGEMT = Signals.CTRL_C_EVENT
SIGHUP = Signals.CTRL_C_EVENT
SIGINFO = Signals.CTRL_C_EVENT
SIGIO = Signals.CTRL_C_EVENT
SIGIOT = Signals.CTRL_C_EVENT
SIGKILL = Signals.CTRL_C_EVENT
SIGPIPE = Signals.CTRL_C_EVENT
SIGPROF = Signals.CTRL_C_EVENT
SIGQUIT = Signals.CTRL_C_EVENT
SIGSTOP = Signals.CTRL_C_EVENT
SIGSYS = Signals.CTRL_C_EVENT
SIGTRAP = Signals.CTRL_C_EVENT
SIGTSTP = Signals.CTRL_C_EVENT
SIGTTIN = Signals.CTRL_C_EVENT
SIGTTOU = Signals.CTRL_C_EVENT
SIGURG = Signals.CTRL_C_EVENT
SIGUSR1 = Signals.CTRL_C_EVENT
SIGUSR2 = Signals.CTRL_C_EVENT
SIGVTALRM = Signals.CTRL_C_EVENT
SIGWINCH = Signals.CTRL_C_EVENT
SIGXCPU = Signals.CTRL_C_EVENT
SIGXFSZ = Signals.CTRL_C_EVENT
