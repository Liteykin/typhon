"""What `netrc` reads from files."""

import netrc
import os
import tempfile


def show(t: str) -> None:
    with tempfile.NamedTemporaryFile("w", delete=False) as f: f.write(t)
    try:
        n = netrc.netrc(f.name); print(repr(t), n.hosts, n.macros, repr(str(n)), n.authenticators("a"), n.authenticators("zz"))
    except netrc.NetrcParseError as e: print(repr(t), str(e).replace(f.name,"F"), e.msg, e.lineno)
    os.remove(f.name)
for t in ("machine a login b password c\n", "machine a\nlogin b\naccount d password c\ndefault login x password y", "# hi there\nmachine a #x\n login b # password q\n password #c\n", "macdef init\ncd /pub\nls\n\nmachine a login q", "macdef init\ncd", "foo", "machine", "machine a foo b", 'machine "a b" login "x\\"y" password p\\ q', "machine a login b machine a login c", "#machine a\nmachine a", "machine a password", "machine a login\nmachine b", "machine a user u password p # c d\n#e\n", "macdef x\n\n\nmachine a", '"', 'machine a login ""', "\n\nmachine a\n\n  bad"):
    show(t)
try: netrc.netrc("/none")
except Exception as e: print(type(e).__name__, e)
