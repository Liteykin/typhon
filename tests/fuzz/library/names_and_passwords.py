"""Files for `netrc`, most of them broken."""

import netrc
import os
import random
import sys
import tempfile

random.seed(int(sys.argv[1]))
def show(t):
    with tempfile.NamedTemporaryFile("w", delete=False) as f: f.write(t)
    try:
        n = netrc.netrc(f.name); print(repr(t), n.hosts, n.macros, repr(str(n)), n.authenticators("a"), n.authenticators("zz"))
    except netrc.NetrcParseError as e: print(repr(t), str(e).replace(f.name,"F"), e.msg, e.lineno)
    os.remove(f.name)
for t in ('"', '""', '"" machine a', ' ""  ', "\n", " ", "#", "# a", '"\n', "machine a \\", "machine \"a", "machine a ''", "#\nmachine a", "# \nmachine a", "machine a # b\nlogin c", "machine a #\nlogin c", "machine a\n#\nlogin c"):
    show(t)
W = ["machine", "default", "login", "user", "account", "password", "macdef", "a", "b", "#", "#c", '"', "\\", "\\\\", '"x y"', "", "'", '""']
for _ in range(300):
    show("".join([random.choice(W) + random.choice([" ", " ", " ", "\n", "\n", "\t", "\n\n", ""]) for _ in range(random.randrange(9))]))
for _ in range(300):
    show("machine a " + "".join([random.choice(W[2:6]) + random.choice([" ", "\n"]) + random.choice(W[7:]) + random.choice([" ", " ", " ", "\n", "\n", "\t", "\n\n"]) for _ in range(random.randrange(5))]))
