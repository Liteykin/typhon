# What `shutil` does with whole archives. Programs without a word about them don't read this.
import os
import tarfile
import zipfile
from bz2 import BZ2File
from typing import Callable, Protocol, Sequence, StrPath
def RefuseLater(allowed: bool, text: str) -> None: ...
def SystemUser(what: int, name: str, number: int) -> str: ...

class ReadError(OSError): pass
class RegistryError(Exception): pass

class _Log(Protocol):
    def info(self, msg: str, *args: str) -> None: ...

# The kinds of packed archives by their formats, and what they are.
_KINDS = {
    "tar": ("", "uncompressed tar file"), "gztar": ("gz", "gzip'ed tar-file"), "zip": ("", "ZIP file"),
    "bztar": ("bz2", "bzip2'ed tar-file"), "xztar": ("xz", "xz'ed tar-file"), "zstdtar": ("zst", "zstd'ed tar-file"),
}
_packs: dict[str, str] = {name: about for name, (_, about) in _KINDS.items()}

type _Unpacker = Callable[[str, str], None]

_unpacks: dict[str, tuple[list[str], str, _Unpacker | None]] = {
    "tar": ([".tar"], _KINDS["tar"][1], None), "zip": ([".zip"], _KINDS["zip"][1], None),
    "gztar": ([".tar.gz", ".tgz"], _KINDS["gztar"][1], None), "bztar": ([".tar.bz2", ".tbz2"], _KINDS["bztar"][1], None),
    "xztar": ([".tar.xz", ".txz"], _KINDS["xztar"][1], None), "zstdtar": ([".tar.zst", ".tzst"], _KINDS["zstdtar"][1], None),
}

def get_archive_formats() -> list[tuple[str, str]]:
    return sorted(_packs.items())

def unregister_archive_format(name: str) -> None:
    del _packs[name]

def get_unpack_formats() -> list[tuple[str, list[str], str]]:
    return [(name, _unpacks[name][0], _unpacks[name][1]) for name in sorted(_unpacks)]

def register_unpack_format(name: str, extensions: list[str], function: _Unpacker, *, description: str = "") -> None:
    for extension in extensions:
        for other, (known, _, _) in _unpacks.items():
            if extension in known:
                raise RegistryError(f'{extension} is already registered for "{other}"')
    _unpacks[name] = extensions, description, function

def unregister_unpack_format(name: str) -> None:
    del _unpacks[name]

# The number of a user, or of a group. Windows has none.
def _number(what: int, name: str | None) -> int | None:
    found = SystemUser(what, name, 0) if name is not None and os.name != "nt" else ""
    return int(found.split("\0")[2]) if found else None

def make_archive(
    base_name: StrPath, format: str, root_dir: StrPath | None = None, base_dir: StrPath | None = None, verbose: bool = False,
    dry_run: bool = False, owner: str | None = None, group: str | None = None, logger: _Log | None = None,
) -> str:
    if format not in _packs:
        raise ValueError(f"unknown archive format '{format}'")
    if root_dir is not None and os.stat(root_dir).st_mode & 0o170000 != 0o040000:
        raise NotADirectoryError(20, "Not a directory", root_dir)
    kind = _KINDS[format][0]
    path = base_name + (".zip" if format == "zip" else ".tar." + kind if kind else ".tar")
    folder = os.path.dirname(path)
    if folder and not os.path.exists(folder):
        if logger is not None:
            logger.info("creating %s", folder)
        if not dry_run:
            os.makedirs(folder)
    start = os.curdir if base_dir is None else base_dir
    if format == "zip":
        _make_zip(path, start, root_dir, dry_run, logger)
    else:
        _make_tar(path, kind, start, root_dir, dry_run, owner, group, logger)
    return path if root_dir is None else os.path.abspath(path)

def _make_tar(
    path: str, kind: str, start: str, root: str | None, dry_run: bool, owner: str | None, group: str | None, logger: _Log | None,
) -> None:
    if logger is not None:
        logger.info("Creating tar archive")
    uid, gid = _number(0, owner), _number(3, group)

    def with_owner(entry: tarfile.TarInfo) -> tarfile.TarInfo:
        if gid is not None and group is not None:
            entry.gid, entry.gname = gid, group
        if uid is not None and owner is not None:
            entry.uid, entry.uname = uid, owner
        return entry

    if not dry_run:
        with tarfile.open(path, "w|" + kind) as archive:
            archive.add(start if root is None else os.path.join(root, start), start, filter=with_owner)

def _make_zip(path: str, start: str, root: str | None, dry_run: bool, logger: _Log | None) -> None:
    if logger is not None:
        logger.info("creating '%s' and adding '%s' to it", path, start)
    if dry_run:
        return

    def add(file: str, inside: str) -> None:
        archive.write(file, inside)
        if logger is not None:
            logger.info("adding '%s'", file)

    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
        inside = os.path.normpath(start)
        start = os.path.normpath(start if root is None else os.path.join(root, start))
        own = os.stat(path)
        if inside != os.curdir:
            add(start, inside)
        for here, folders, files in os.walk(start):
            there = os.path.normpath(here if root is None else os.path.relpath(here, root))
            for name in sorted(folders):
                add(os.path.join(here, name), os.path.join(there, name))
            for name in files:
                file = os.path.normpath(os.path.join(here, name))
                try:
                    found = os.stat(file)
                except OSError:
                    continue
                is_own = found.st_ino == own.st_ino and found.st_dev == own.st_dev
                if found.st_mode & 0o170000 == 0o100000 and not is_own:
                    add(file, os.path.join(there, name))

# The format of an archive by its name.
def _format_of(filename: str) -> str:
    for name, (extensions, _, _) in _unpacks.items():
        for extension in extensions:
            if filename.endswith(extension):
                return name
    raise ReadError(f"Unknown archive format '{filename}'")

def unpack_archive(
    filename: StrPath, extract_dir: StrPath | None = None, format: str | None = None, *, filter: str | None = None,
) -> None:
    to = os.getcwd() if extract_dir is None else extract_dir
    if format is not None and format not in _unpacks:
        raise ValueError(f"Unknown unpack format '{format}'")
    format = format or _format_of(filename)
    function = _unpacks[format][2]
    if function is not None:
        if filter is not None:
            RefuseLater(False, "`filter=` for a format of your own")
        function(filename, to)
    elif format == "zip":
        if filter is not None:
            raise TypeError("_unpack_zipfile() got an unexpected keyword argument 'filter'")
        if not zipfile.is_zipfile(filename):
            raise ReadError(f"{filename} is not a zip file")
        with zipfile.ZipFile(filename) as archive:
            archive.extractall(to)
    else:
        try:
            packed = tarfile.open(filename)
        except tarfile.TarError:
            raise ReadError(f"{filename} is not a compressed or uncompressed tar file")
        with packed:
            packed.extractall(to, filter=filter)
