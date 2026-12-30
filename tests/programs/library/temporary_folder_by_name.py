# Only on Unix: it starts in `/tmp`, so that nothing asks for the folder before it does.
"""`tempfile.gettempdir`: the first of the named folders that is there, looked for only once."""

import os
import tempfile

top = tempfile.mkdtemp(dir="/tmp")
os.chdir(top)
os.mkdir("own")
os.environ["TMPDIR"] = os.path.join(top, "nothing")
os.environ["TEMP"] = "own"
os.environ["TMP"] = top
found = tempfile.gettempdir()
print(found == os.path.join(os.getcwd(), "own"), tempfile.gettempdirb() == os.fsencode(found))
os.environ["TMPDIR"] = top
print(tempfile.gettempdir() == found, os.path.dirname(tempfile.mktemp()) == found)
name = os.path.basename(tempfile.mktemp(".end", "start"))
print(name.startswith("start"), name.endswith(".end"), len(name))
with tempfile.TemporaryFile() as file:
    print(file.write(b"abc"), os.listdir(found))
os.chdir("/")
os.rmdir(found)
os.rmdir(top)
