# What computer and what system this is.
import subprocess
import sys
from io import TextIOWrapper, open
from builtins.system import SystemText
from typing import Iterator, NamedTuple

def RefuseLater(allowed: bool, text: str) -> None: ...

_IS_MAC = sys.platform == "darwin"
_IS_WINDOWS = sys.platform == "win32"

class uname_result:
    def __init__(self, system: str, node: str, release: str, version: str, machine: str) -> None:
        self.system = system
        self.node = node
        self.release = release
        self.version = version
        self.machine = machine

    @property
    def processor(self) -> str:
        return processor()

    def _all(self) -> list[str]:
        return [self.system, self.node, self.release, self.version, self.machine, self.processor]

    def __iter__(self) -> Iterator[str]:
        return iter(self._all())

    def __len__(self) -> int:
        return 6

    def __getitem__(self, index: int) -> str:
        return self._all()[index]

    def __eq__(self, other: object) -> bool:
        return isinstance(other, uname_result) and self._all() == other._all()

    def __hash__(self) -> int:
        return hash(tuple(self._all()))

    def __repr__(self) -> str:
        return (
            f"uname_result(system={self.system!r}, node={self.node!r}, release={self.release!r}, "
            f"version={self.version!r}, machine={self.machine!r})"
        )

def uname() -> uname_result:
    if _IS_WINDOWS:
        release, version, _, _ = win32_ver()
        return uname_result("Windows", SystemText(4, 0), release, version, SystemText(5, 0))
    system, node, release, version, machine = SystemText(4, 0).split("\0")
    return uname_result(system, node, release, version, machine)

def system() -> str:
    return uname().system

def node() -> str:
    return uname().node

def release() -> str:
    return uname().release

def version() -> str:
    return uname().version

def machine() -> str:
    return uname().machine

def processor() -> str:
    if _IS_MAC:
        return "arm" if uname().machine == "arm64" else "i386"
    if _IS_WINDOWS:
        return SystemText(8, 0)
    try:
        name = subprocess.check_output(["uname", "-p"], stderr=subprocess.DEVNULL, text=True).strip()
    except (OSError, subprocess.CalledProcessError):
        return ""
    return "" if name == "unknown" else name

# What is given for the parts only counts if nothing is known about the program.
def architecture(executable: str | None = None, bits: str = "", linkage: str = "") -> tuple[str, str]:
    if executable is None:
        if _IS_WINDOWS:
            return bits or "64bit", "WindowsPE"
        return "64bit", "Mach-O" if _IS_MAC else "ELF"
    RefuseLater(not executable, "asking for the architecture of another program is not supported yet")
    return bits or "64bit", linkage

def mac_ver(
    release: str = "", versioninfo: tuple[str, str, str] = ("", "", ""), machine: str = ""
) -> tuple[str, tuple[str, str, str], str]:
    if not _IS_MAC:
        return release, versioninfo, machine
    with open("/System/Library/CoreServices/SystemVersion.plist") as file:
        text = file.read()
    found = text.partition("<key>ProductVersion</key>")[2].partition("<string>")[2].partition("</string>")[0]
    return found, ("", "", ""), uname().machine

def libc_ver(executable: str | None = None, lib: str = "", version: str = "", chunksize: int = 16384) -> tuple[str, str]:
    RefuseLater(sys.platform != "linux" and executable is None, "asking for the C library is not supported on this system yet")
    return lib, version

# The first build of each version of Windows that people know by another name.
_CLIENTS = ((22000, "11"), (0, "10"))
_SERVERS = ((26100, "2025Server"), (20348, "2022Server"), (17763, "2019Server"), (0, "2016Server"))

def win32_ver(release: str = "", version: str = "", csd: str = "", ptype: str = "") -> tuple[str, str, str, str]:
    if not _IS_WINDOWS:
        return release, version, csd, ptype
    found = sys.getwindowsversion()
    RefuseLater((found.major, found.minor) == (10, 0), "this version of Windows is not supported yet")
    release = [name for first, name in (_CLIENTS if found.product_type == 1 else _SERVERS) if first <= found.build][0]
    pack = f"SP{found.service_pack_major}" + (f".{found.service_pack_minor}" if found.service_pack_minor else "")
    return release, f"10.0.{found.build}", pack, SystemText(6, 0)

def platform(aliased: bool = False, terse: bool = False) -> str:
    if _IS_WINDOWS:
        release, version, pack, _ = win32_ver()
        return f"Windows-{release}" if terse else f"Windows-{release}-{version}-{pack}"
    RefuseLater(_IS_MAC, "the name of the whole platform is not supported on this system yet")
    parts = ["macOS", mac_ver()[0]]
    if not terse:
        parts += [machine(), processor(), *architecture()]
    return "-".join(parts)

def python_version() -> str:
    return sys.version.split()[0]

def python_version_tuple() -> tuple[str, str, str]:
    major, minor, level = python_version().split(".")
    return major, minor, level

def python_implementation() -> str:
    return "CPython"

def python_branch() -> str:
    return ""

def python_revision() -> str:
    return ""

# No C compiler has built this.
def python_build() -> tuple[str, str]:
    return "", ""

def python_compiler() -> str:
    return "Typhon"

def invalidate_caches() -> None:
    pass

class AndroidVer(NamedTuple):
    release: str
    api_level: int
    manufacturer: str
    model: str
    device: str
    is_emulator: bool

# What is given is for a system that isn't Android, or iOS.
def android_ver(
    release: str = "", api_level: int = 0, manufacturer: str = "", model: str = "", device: str = "",
    is_emulator: bool = False,
) -> AndroidVer:
    return AndroidVer(release, api_level, manufacturer, model, device, is_emulator)

class IOSVersionInfo(NamedTuple):
    system: str
    release: str
    model: str
    is_simulator: bool

def ios_ver(system: str = "", release: str = "", model: str = "", is_simulator: bool = False) -> IOSVersionInfo:
    return IOSVersionInfo(system, release, model, is_simulator)

def win32_edition() -> str | None:
    return SystemText(7, 0) or None if _IS_WINDOWS else None

def win32_is_iot() -> bool:
    return win32_edition() in ("IoTUAP", "NanoServer", "WindowsCoreHeadless", "IoTEdgeOS")

# The names that some systems are sold under.
def system_alias(system: str, release: str, version: str) -> tuple[str, str, str]:
    if system == "SunOS" and release >= "5":
        major, dot, rest = release.partition(".")
        if major.isdecimal():
            release = f"{int(major) - 3}{dot}{rest}"
        return "Solaris", release, version
    if system in ("win32", "win16"):
        system = "Windows"
    return system, release, version

def freedesktop_os_release() -> dict[str, str]:
    names = ("/etc/os-release", "/usr/lib/os-release")
    for name in names:
        try:
            with open(name, encoding="utf-8") as file:
                lines = file.readlines()
        except OSError:
            continue
        found = {"NAME": "Linux", "ID": "linux", "PRETTY_NAME": "Linux"}
        for line in lines:
            key, sign, value = line.rstrip("\n").partition("=")
            if sign and key.replace("_", "A").isalnum() and key[0].isupper():
                if len(value) > 1 and value[0] in "'\"" and value[-1] == value[0]:
                    value = value[1:-1]
                for special in "\\\"$`'":
                    value = value.replace("\\" + special, special)
                found[key] = value
        return found
    error = FileNotFoundError(f"[Errno 2] Unable to read files {', '.join(names)}")
    error._args = f"2, 'Unable to read files {', '.join(names)}'"
    raise error
