# Only on Unix: Windows has no `syslog`.
"""The log that the system keeps. The mask lets nothing from here get into it."""

import sys
import syslog
from syslog import LOG_DEBUG, LOG_ERR, LOG_UPTO

n = len(sys.argv)
print(syslog.LOG_MASK(n), LOG_UPTO(LOG_ERR), LOG_UPTO(n), [syslog.LOG_USER, syslog.LOG_LOCAL7, syslog.LOG_PID])
syslog.setlogmask(LOG_UPTO(LOG_ERR))
print(syslog.setlogmask(LOG_UPTO(LOG_ERR)))
syslog.syslog("not written")
syslog.syslog(LOG_DEBUG, "not written %s either")
syslog.openlog("typhon", syslog.LOG_PID, syslog.LOG_LOCAL0)
syslog.syslog(LOG_DEBUG | syslog.LOG_USER, "nor this")
syslog.openlog(logoption=syslog.LOG_PID)
syslog.closelog()
syslog.closelog()
try:
    syslog.syslog("a\0b")
except ValueError as error:
    print(error)
try:
    syslog.openlog("a\0b")
except ValueError as error:
    print(error)
