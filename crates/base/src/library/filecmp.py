# Later: demo dircmp.methodmap dircmp.phase0 dircmp.phase1 dircmp.phase2 dircmp.phase3 dircmp.phase4 dircmp.phase4_closure
# Compares files and folders.
import os
import stat
from io import open
from typing import Iterable, StrPath

BUFSIZE = 8 * 1024
DEFAULT_IGNORES = ["RCS", "CVS", "tags", ".git", ".hg", ".bzr", "_darcs", "__pycache__"]

type _Signature = tuple[int, int, float]

# What was found for two files, as long as neither changes.
_cache: dict[tuple[str, str, _Signature, _Signature], bool] = {}

def clear_cache() -> None:
    _cache.clear()

def _signature(path: StrPath) -> _Signature:
    found = os.stat(path)
    return stat.S_IFMT(found.st_mode), found.st_size, found.st_mtime

def cmp(f1: StrPath, f2: StrPath, shallow: bool = True) -> bool:
    first, second = _signature(f1), _signature(f2)
    if first[0] != stat.S_IFREG or second[0] != stat.S_IFREG:
        return False
    if shallow and first == second:
        return True
    if first[1] != second[1]:
        return False
    key = (f1, f2, first, second)
    if key not in _cache:
        if len(_cache) > 100:
            clear_cache()
        _cache[key] = _has_same_data(f1, f2)
    return _cache[key]

def _has_same_data(f1: str, f2: str) -> bool:
    with open(f1, "rb") as first, open(f2, "rb") as second:
        while True:
            data = first.read(BUFSIZE)
            if data != second.read(BUFSIZE):
                return False
            if not data:
                return True

def cmpfiles(
    a: StrPath, b: StrPath, common: Iterable[str], shallow: bool = True
) -> tuple[list[str], list[str], list[str]]:
    same: list[str] = []
    different: list[str] = []
    failed: list[str] = []
    for name in common:
        try:
            is_same = cmp(os.path.join(a, name), os.path.join(b, name), shallow)
        except (OSError, ValueError):
            failed.append(name)
            continue
        (same if is_same else different).append(name)
    return same, different, failed

class dircmp:
    def __init__(
        self, a: str, b: str, ignore: list[str] | None = None, hide: list[str] | None = None, *, shallow: bool = True
    ) -> None:
        self.left = a
        self.right = b
        self.hide = [os.curdir, os.pardir] if hide is None else hide
        self.ignore = DEFAULT_IGNORES if ignore is None else ignore
        self.shallow = shallow
        self._lists: tuple[list[str], list[str]] | None = None
        self._kinds: tuple[list[str], list[str], list[str]] | None = None
        self._files: tuple[list[str], list[str], list[str]] | None = None
        self._subdirs: dict[str, dircmp] | None = None

    # Nothing is read before somebody asks for it.
    def _names(self) -> tuple[list[str], list[str]]:
        if self._lists is None:
            hidden = self.hide + self.ignore
            left = sorted([name for name in os.listdir(self.left) if name not in hidden])
            right = sorted([name for name in os.listdir(self.right) if name not in hidden])
            self._lists = left, right
        return self._lists

    @property
    def left_list(self) -> list[str]:
        return self._names()[0]

    @property
    def right_list(self) -> list[str]:
        return self._names()[1]

    @property
    def common(self) -> list[str]:
        left, right = self._names()
        others = set(right)
        return [name for name in left if name in others]

    @property
    def left_only(self) -> list[str]:
        left, right = self._names()
        others = set(right)
        return [name for name in left if name not in others]

    @property
    def right_only(self) -> list[str]:
        left, right = self._names()
        others = set(left)
        return [name for name in right if name not in others]

    def _by_kind(self) -> tuple[list[str], list[str], list[str]]:
        if self._kinds is None:
            folders: list[str] = []
            files: list[str] = []
            others: list[str] = []
            for name in self.common:
                (folders, files, others)[self._kind(name)].append(name)
            self._kinds = folders, files, others
        return self._kinds

    def _kind(self, name: str) -> int:
        try:
            left = os.stat(os.path.join(self.left, name)).st_mode
            right = os.stat(os.path.join(self.right, name)).st_mode
        except (OSError, ValueError):
            return 2
        if stat.S_IFMT(left) != stat.S_IFMT(right):
            return 2
        return 0 if stat.S_ISDIR(left) else 1 if stat.S_ISREG(left) else 2

    @property
    def common_dirs(self) -> list[str]:
        return self._by_kind()[0]

    @property
    def common_files(self) -> list[str]:
        return self._by_kind()[1]

    @property
    def common_funny(self) -> list[str]:
        return self._by_kind()[2]

    def _compared(self) -> tuple[list[str], list[str], list[str]]:
        if self._files is None:
            self._files = cmpfiles(self.left, self.right, self.common_files, self.shallow)
        return self._files

    @property
    def same_files(self) -> list[str]:
        return self._compared()[0]

    @property
    def diff_files(self) -> list[str]:
        return self._compared()[1]

    @property
    def funny_files(self) -> list[str]:
        return self._compared()[2]

    @property
    def subdirs(self) -> dict[str, dircmp]:
        if self._subdirs is None:
            self._subdirs = {
                name: dircmp(
                    os.path.join(self.left, name), os.path.join(self.right, name), self.ignore, self.hide,
                    shallow=self.shallow,
                )
                for name in self.common_dirs
            }
        return self._subdirs

    def report(self) -> None:
        print("diff", self.left, self.right)
        if self.left_only:
            print("Only in", self.left, ":", sorted(self.left_only))
        if self.right_only:
            print("Only in", self.right, ":", sorted(self.right_only))
        if self.same_files:
            print("Identical files :", sorted(self.same_files))
        if self.diff_files:
            print("Differing files :", sorted(self.diff_files))
        if self.funny_files:
            print("Trouble with common files :", sorted(self.funny_files))
        if self.common_dirs:
            print("Common subdirectories :", sorted(self.common_dirs))
        if self.common_funny:
            print("Common funny cases :", sorted(self.common_funny))

    def report_partial_closure(self) -> None:
        self.report()
        for below in self.subdirs.values():
            print()
            below.report()

    def report_full_closure(self) -> None:
        self.report()
        for below in self.subdirs.values():
            print()
            below.report_full_closure()
