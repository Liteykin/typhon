"""The kinds of files that their names tell."""

import io
import mimetypes
import os
import shutil
import sys
import tempfile
import warnings

NAMES = (
    "index.html a.tar.gz a.TAR.GZ a.tgz a.svgz photo.JPG x.mid noend .html a.html/ a.html?x http://h/a.css?q=1#f.png "
    "http://h.html file:///a/b.json data:image/png;base64,xx data:,x data: data:foo=1,x c:/a.html //h/a.html a.xz a.Z a.z"
).split()
for name in NAMES[: len(NAMES) * len(sys.argv)]:
    print(name, mimetypes.guess_type(name), mimetypes.guess_type(name, strict=False), mimetypes.guess_file_type(name))
for kind in ("text/html", "IMAGE/JPEG", "audio/midi", "x/y", "text/plain"):
    print(kind, mimetypes.guess_extension(kind), mimetypes.guess_all_extensions(kind), mimetypes.guess_extension(kind, False))

mimetypes.add_type("application/x-own", ".own")
print(mimetypes.guess_type("a.own"), mimetypes.guess_type("a.own.gz"), mimetypes.guess_extension("application/x-own"))
print(mimetypes.inited, mimetypes.types_map[".own"], mimetypes.common_types, len(mimetypes.types_map) > 213)
print(mimetypes.encodings_map, mimetypes.suffix_map, mimetypes.knownfiles)

own = mimetypes.MimeTypes()
print(len(own.types_map[True]), len(own.types_map[False]), own.guess_type("a.own"))
own.readfp(io.StringIO("# note\na/b  ext1 ext2 # c\nc/d\n\ne/f html"))
print(own.guess_type("p.ext2"), own.guess_all_extensions("a/b"), own.guess_type("a.html"), own.guess_extension("c/d"))
own.add_type("x/z", ".mid", strict=False)
print(own.guess_type("a.mid"), own.guess_type("a.mid", strict=False), own.guess_all_extensions("audio/midi", False))

folder = tempfile.mkdtemp()
own_types = os.path.join(folder, "own.types")
with open(own_types, "w") as file:
    file.write("a/one one uno\n#a/two two\n")
found = mimetypes.read_mime_types(own_types)
if found is not None:
    print(len(found), found[".uno"], ".two" in found)
print(mimetypes.read_mime_types("nothing.types"))
mimetypes.init([own_types])
print(mimetypes.guess_type("x.one"), mimetypes.MimeTypes((own_types,)).guess_type("x.uno"))
shutil.rmtree(folder)

# Without a kind or an ending there is nothing to add, and an ending without its dot is an old habit.
own.add_type("", ".empty")
own.add_type("x/none", "")
print(own.guess_type("a.empty"), own.guess_extension("x/none"), own.guess_all_extensions("x/none"))
with warnings.catch_warnings(record=True) as told:
    warnings.simplefilter("always")
    own.add_type("x/dotless", "dotless")
print([(one.category.__name__, str(one.message)) for one in told], own.guess_extension("x/dotless"), own.guess_type("a.dotless"))


def own_kinds() -> None:
    own = mimetypes.MimeTypes()
    print(own.guess_type("a.tar.gz"), own.guess_type("a.html"), mimetypes.inited)


own_kinds()
