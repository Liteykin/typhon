# What kind of data a file has, by the end of its name.
import os
import posixpath
from io import TextIOWrapper, open
from typing import Callable, Iterable
from urllib.parse import urlparse
from warnings import _deprecated_here

# Anybody may make files with such names on Windows.
knownfiles: list[str] = [] if os.name == "nt" else [
    "/etc/mime.types",
    "/etc/httpd/mime.types",
    "/etc/httpd/conf/mime.types",
    "/etc/apache/mime.types",
    "/etc/apache2/mime.types",
    "/usr/local/etc/httpd/conf/mime.types",
    "/usr/local/lib/netscape/mime.types",
    "/usr/local/etc/httpd/conf/mime.types",
    "/usr/local/etc/mime.types",
]

_TYPES = (
    "js=text/javascript mjs=text/javascript dcm=application/dicom efi=application/efi epub=application/epub+zip "
    "gz=application/gzip json=application/json webmanifest=application/manifest+json doc=application/msword "
    "dot=application/msword wiz=application/msword nq=application/n-quads nt=application/n-triples "
    "cjs=application/node bin=application/octet-stream a=application/octet-stream o=application/octet-stream "
    "obj=application/octet-stream so=application/octet-stream oda=application/oda ogx=application/ogg "
    "pdf=application/pdf ai=application/pdf p7c=application/pkcs7-mime ps=application/postscript "
    "eps=application/postscript rtf=application/rtf sql=application/sql texi=application/texinfo "
    "texinfo=application/texinfo toml=application/toml trig=application/trig m3u=application/vnd.apple.mpegurl "
    "m3u8=application/vnd.apple.mpegurl dll=application/vnd.microsoft.portable-executable "
    "exe=application/vnd.microsoft.portable-executable cab=application/vnd.ms-cab-compressed "
    "xls=application/vnd.ms-excel xlb=application/vnd.ms-excel eot=application/vnd.ms-fontobject "
    "chm=application/vnd.ms-htmlhelp thmx=application/vnd.ms-officetheme ppt=application/vnd.ms-powerpoint "
    "pot=application/vnd.ms-powerpoint ppa=application/vnd.ms-powerpoint pps=application/vnd.ms-powerpoint "
    "pwz=application/vnd.ms-powerpoint odg=application/vnd.oasis.opendocument.graphics "
    "odp=application/vnd.oasis.opendocument.presentation ods=application/vnd.oasis.opendocument.spreadsheet "
    "odt=application/vnd.oasis.opendocument.text "
    "pptx=application/vnd.openxmlformats-officedocument.presentationml.presentation "
    "xlsx=application/vnd.openxmlformats-officedocument.spreadsheetml.sheet "
    "docx=application/vnd.openxmlformats-officedocument.wordprocessingml.document rar=application/vnd.rar "
    "sqlite3=application/vnd.sqlite3 sqlite=application/vnd.sqlite3 wasm=application/wasm "
    "7z=application/x-7z-compressed bcpio=application/x-bcpio cpio=application/x-cpio csh=application/x-csh "
    "deb=application/x-debian-package dvi=application/x-dvi gtar=application/x-gtar hdf=application/x-hdf "
    "h5=application/x-hdf5 latex=application/x-latex mif=application/x-mif cdf=application/x-netcdf "
    "nc=application/x-netcdf p12=application/x-pkcs12 php=application/x-httpd-php pfx=application/x-pkcs12 "
    "ram=application/x-pn-realaudio pyc=application/x-python-code pyo=application/x-python-code rpm=application/x-rpm "
    "sh=application/x-sh shar=application/x-shar swf=application/x-shockwave-flash sv4cpio=application/x-sv4cpio "
    "sv4crc=application/x-sv4crc tar=application/x-tar tcl=application/x-tcl tex=application/x-tex "
    "roff=application/x-troff t=application/x-troff tr=application/x-troff man=application/x-troff-man "
    "me=application/x-troff-me ms=application/x-troff-ms ustar=application/x-ustar src=application/x-wais-source "
    "xsl=application/xml rdf=application/xml wsdl=application/xml xpdl=application/xml yaml=application/yaml "
    "yml=application/yaml zip=application/zip 3gp=audio/3gpp 3gpp=audio/3gpp 3g2=audio/3gpp2 3gpp2=audio/3gpp2 "
    "aac=audio/aac adts=audio/aac loas=audio/aac ass=audio/aac au=audio/basic snd=audio/basic flac=audio/flac "
    "mka=audio/matroska m4a=audio/mp4 mp3=audio/mpeg mp2=audio/mpeg ogg=audio/ogg opus=audio/opus aif=audio/x-aiff "
    "aifc=audio/x-aiff aiff=audio/x-aiff ra=audio/x-pn-realaudio wav=audio/vnd.wave weba=audio/webm "
    "ttc=font/collection otf=font/otf ttf=font/ttf woff=font/woff woff2=font/woff2 hjif=haptics/hjif "
    "hmpg=haptics/hmpg ivs=haptics/ivs avif=image/avif bmp=image/bmp emf=image/emf fits=image/fits g3=image/g3fax "
    "gif=image/gif ief=image/ief jp2=image/jp2 jpg=image/jpeg jpe=image/jpeg jpeg=image/jpeg jpm=image/jpm "
    "jpx=image/jpx jxl=image/jxl heic=image/heic heif=image/heif png=image/png svg=image/svg+xml t38=image/t38 "
    "tiff=image/tiff tif=image/tiff tfx=image/tiff-fx ico=image/vnd.microsoft.icon webp=image/webp wmf=image/wmf "
    "ras=image/x-cmu-raster pnm=image/x-portable-anymap pbm=image/x-portable-bitmap pgm=image/x-portable-graymap "
    "ppm=image/x-portable-pixmap rgb=image/x-rgb xbm=image/x-xbitmap xpm=image/x-xpixmap xwd=image/x-xwindowdump "
    "eml=message/rfc822 mht=message/rfc822 mhtml=message/rfc822 nws=message/rfc822 gltf=model/gltf+json "
    "glb=model/gltf-binary stl=model/stl css=text/css csv=text/csv html=text/html htm=text/html md=text/markdown "
    "markdown=text/markdown n3=text/n3 txt=text/plain bat=text/plain c=text/plain h=text/plain ksh=text/plain "
    "pl=text/plain srt=text/plain rtx=text/richtext tsv=text/tab-separated-values vtt=text/vtt py=text/x-python "
    "rst=text/x-rst etx=text/x-setext sgm=text/x-sgml sgml=text/x-sgml vcf=text/x-vcard xml=text/xml "
    "mkv=video/matroska mk3d=video/matroska-3d mp4=video/mp4 mpeg=video/mpeg m1v=video/mpeg mpa=video/mpeg "
    "mpe=video/mpeg mpg=video/mpeg ogv=video/ogg mov=video/quicktime qt=video/quicktime webm=video/webm "
    "avi=video/vnd.avi m4v=video/x-m4v wmv=video/x-ms-wmv movie=video/x-sgi-movie"
)

def SystemText(what: int, number: int) -> str: ...

def _default_types() -> dict[str, str]:
    return {"." + end: kind for end, _, kind in [row.partition("=") for row in _TYPES.split()]}

def _default_common() -> dict[str, str]:
    return {
        ".apk": "application/vnd.android.package-archive",
        ".midi": "audio/midi",
        ".mid": "audio/midi",
        ".pict": "image/pict",
        ".pct": "image/pict",
        ".pic": "image/pict",
        ".xul": "text/xul",
    }

def _default_suffixes() -> dict[str, str]:
    return {
        ".svgz": ".svg.gz", ".tgz": ".tar.gz", ".taz": ".tar.gz", ".tz": ".tar.gz", ".tbz2": ".tar.bz2",
        ".txz": ".tar.xz",
    }

def _default_encodings() -> dict[str, str]:
    return {".gz": "gzip", ".Z": "compress", ".bz2": "bzip2", ".xz": "xz", ".br": "br"}

inited = False
types_map: dict[str, str] = _default_types()
common_types: dict[str, str] = _default_common()
suffix_map: dict[str, str] = _default_suffixes()
encodings_map: dict[str, str] = _default_encodings()

class MimeTypes:
    def __init__(self, filenames: tuple[str, ...] = (), strict: bool = True) -> None:
        self.suffix_map = _default_suffixes()
        self.encodings_map = _default_encodings()
        self.types_map: tuple[dict[str, str], dict[str, str]] = ({}, {})
        self.types_map_inv: tuple[dict[str, list[str]], dict[str, list[str]]] = ({}, {})
        if not inited:
            init()
        for end, kind in _default_types().items():
            self._add(kind, end, True)
        for end, kind in _default_common().items():
            self._add(kind, end, False)
        for name in filenames:
            self.read(name, strict)

    def _add(self, kind: str, end: str, strict: bool) -> None:
        if not kind:
            return
        by_end, by_kind = self._maps(strict)
        by_end[end] = kind
        ends = by_kind.setdefault(kind, [])
        if end not in ends:
            ends.append(end)

    def _maps(self, strict: bool) -> tuple[dict[str, str], dict[str, list[str]]]:
        if strict:
            return self.types_map[1], self.types_map_inv[1]
        return self.types_map[0], self.types_map_inv[0]

    def add_type(self, type: str, ext: str, strict: bool = True, _place: str = __place__) -> None:
        if ext and not ext.startswith("."):
            _deprecated_here(
                "Using undotted extensions is deprecated and will raise a ValueError in Python 3.16", _place
            )
        self._add(type, ext, strict)

    def guess_type(self, url: str, strict: bool = True) -> tuple[str | None, str | None]:
        parts = urlparse(url)
        if parts.scheme == "data":
            return self._of_data(parts.path)
        # A single letter is the name of a disk.
        if len(parts.scheme) < 2:
            return self.guess_file_type(url, strict=strict)
        return self._of_name(parts.path, strict, posixpath.splitext)

    # The type stands before the data, and is plain text if nothing is said.
    def _of_data(self, rest: str) -> tuple[str | None, str | None]:
        head, comma, _ = rest.partition(",")
        if not comma:
            return None, None
        kind = head.partition(";")[0]
        return kind if "/" in kind and "=" not in kind else "text/plain", None

    def guess_file_type(self, path: str, *, strict: bool = True) -> tuple[str | None, str | None]:
        return self._of_name(os.path.splitdrive(path)[1], strict, os.path.splitext)

    def _of_name(
        self, path: str, strict: bool, splitext: Callable[[str], tuple[str, str]],
    ) -> tuple[str | None, str | None]:
        base, end = splitext(path)
        while end.lower() in self.suffix_map:
            base, end = splitext(base + self.suffix_map[end.lower()])
        encoding = self.encodings_map.get(end)
        if encoding is not None:
            end = splitext(base)[1]
        end = end.lower()
        kind = self.types_map[1].get(end)
        if kind is None and not strict:
            kind = self.types_map[0].get(end)
        return kind, encoding

    def guess_all_extensions(self, type: str, strict: bool = True) -> list[str]:
        kind = type.lower()
        found = list(self.types_map_inv[1].get(kind, []))
        if not strict:
            found += [end for end in self.types_map_inv[0].get(kind, []) if end not in found]
        return found

    def guess_extension(self, type: str, strict: bool = True) -> str | None:
        found = self.guess_all_extensions(type, strict)
        return found[0] if found else None

    # What Windows knows about the names of files. Other systems have nothing like that.
    def read_windows_registry(self, strict: bool = True) -> None:
        if os.name == "nt":
            found = SystemText(12, 0).split("\0")
            for end, kind in zip(found[::2], found[1::2]):
                self._add(kind, end, strict)

    def read(self, filename: str, strict: bool = True) -> None:
        with open(filename, encoding="utf-8") as file:
            self.readfp(file, strict)

    def readfp(self, fp: Iterable[str], strict: bool = True) -> None:
        for line in fp:
            words = line.split()
            for place, word in enumerate(words):
                if word.startswith("#"):
                    words = words[:place]
                    break
            for end in words[1:]:
                self._add(words[0], "." + end, strict)

_own: list[MimeTypes] = []

def init(files: list[str] | None = None) -> None:
    global inited, types_map, common_types, suffix_map, encodings_map
    inited = True
    names = files or []
    if files is None or not _own:
        _own[:] = [MimeTypes()]
        _own[0].read_windows_registry()
        names = knownfiles + names
    known = _own[0]
    for name in names:
        if os.path.isfile(name):
            known.read(name)
    encodings_map = known.encodings_map
    suffix_map = known.suffix_map
    types_map = known.types_map[1]
    common_types = known.types_map[0]

def _known() -> MimeTypes:
    if not _own:
        init()
    return _own[0]

def guess_type(url: str, strict: bool = True) -> tuple[str | None, str | None]:
    return _known().guess_type(url, strict)

def guess_file_type(path: str, *, strict: bool = True) -> tuple[str | None, str | None]:
    return _known().guess_file_type(path, strict=strict)

def guess_all_extensions(type: str, strict: bool = True) -> list[str]:
    return _known().guess_all_extensions(type, strict)

def guess_extension(type: str, strict: bool = True) -> str | None:
    return _known().guess_extension(type, strict)

def add_type(type: str, ext: str, strict: bool = True, _place: str = __place__) -> None:
    _known().add_type(type, ext, strict, _place)

def read_mime_types(file: str) -> dict[str, str] | None:
    try:
        known = MimeTypes((file,))
    except OSError:
        return None
    return known.types_map[1]
