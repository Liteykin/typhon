# Later: AF_APPLETALK AF_DECnet AF_IPX AF_LINK AF_ROUTE AF_SNA AF_SYSTEM AI_DEFAULT AI_MASK AI_V4MAPPED_CFG AddressInfo CAPI CMSG_LEN CMSG_SPACE EAGAIN EAI_BADHINTS EAI_MAX EAI_PROTOCOL EBADF ETHERTYPE_ARP ETHERTYPE_IP ETHERTYPE_IPV6 ETHERTYPE_VLAN EWOULDBLOCK INADDR_ALLHOSTS_GROUP INADDR_MAX_LOCAL_GROUP INADDR_UNSPEC_GROUP IPPORT_RESERVED IPPORT_USERRESERVED IPPROTO_AH IPPROTO_DSTOPTS IPPROTO_EGP IPPROTO_EON IPPROTO_ESP IPPROTO_FRAGMENT IPPROTO_GGP IPPROTO_GRE IPPROTO_HELLO IPPROTO_HOPOPTS IPPROTO_IDP IPPROTO_IGMP IPPROTO_IPCOMP IPPROTO_IPIP IPPROTO_IPV4 IPPROTO_MAX IPPROTO_ND IPPROTO_NONE IPPROTO_PIM IPPROTO_PUP IPPROTO_ROUTING IPPROTO_RSVP IPPROTO_SCTP IPPROTO_TP IPPROTO_XTP IPV6_CHECKSUM IPV6_DONTFRAG IPV6_DSTOPTS IPV6_HOPLIMIT IPV6_HOPOPTS IPV6_NEXTHOP IPV6_PATHMTU IPV6_PKTINFO IPV6_RECVDSTOPTS IPV6_RECVHOPLIMIT IPV6_RECVHOPOPTS IPV6_RECVPATHMTU IPV6_RECVPKTINFO IPV6_RECVRTHDR IPV6_RECVTCLASS IPV6_RTHDR IPV6_RTHDRDSTOPTS IPV6_RTHDR_TYPE_0 IPV6_TCLASS IPV6_USE_MIN_MTU IP_ADD_SOURCE_MEMBERSHIP IP_BLOCK_SOURCE IP_DEFAULT_MULTICAST_LOOP IP_DEFAULT_MULTICAST_TTL IP_DROP_SOURCE_MEMBERSHIP IP_HDRINCL IP_MAX_MEMBERSHIPS IP_OPTIONS IP_PKTINFO IP_RECVDSTADDR IP_RECVOPTS IP_RECVRETOPTS IP_RECVTOS IP_RECVTTL IP_RETOPTS IP_UNBLOCK_SOURCE LOCAL_PEERCRED MSG_EOF MSG_NOSIGNAL MsgFlag PF_SYSTEM SCM_CREDS SCM_RIGHTS SO_BINDTODEVICE SO_USELOOPBACK SYSPROTO_CONTROL SocketIO TCP_CONNECTION_INFO TCP_FASTOPEN TCP_KEEPALIVE TCP_NOTSENT_LOWAT getfqdn gethostbyaddr gethostbyname_ex getprotobyname if_indextoname if_nameindex if_nametoindex recv_fds send_fds sethostname socket.get_inheritable socket.recvfrom_into socket.recvmsg socket.recvmsg_into socket.sendfile socket.sendmsg socket.set_inheritable
# Later on Windows: socket
# Connections to other programs and computers.
import os
import sys
from builtins.system import _failure, _goes_on, _poll
from errno import EAGAIN, EINPROGRESS
from enum import IntEnum
from io import BufferedIOBase, BufferedRandom, TextIOBase, _text_over
from time import monotonic
from typing import Any, Iterable, Literal

def FileAdopt(owner: BufferedRandom, handle: int) -> int: ...
def LastFailure() -> int: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def SystemCall(what: int, first: int, second: int) -> int: ...
def SystemControl(is_device: int, file: int, what: int, argument: int) -> int: ...
def SocketCall(what: int, first: int, second: int, third: int) -> int: ...
def SocketAddress(what: int, file: int, data: bytes) -> bytes: ...
def SocketOption(file: int, level: int, option: int, data: bytes, size: int) -> bytes: ...
def SocketSend(file: int, data: bytes, start: int, flags: int, address: bytes) -> int: ...
def SocketReceive(file: int, size: int, flags: int, address: int) -> bytes: ...
def SocketLookup(what: int, host: str, service: str, numbers: str) -> str: ...

_IS_MAC = sys.platform == "darwin"

class AddressFamily(IntEnum):
    AF_UNSPEC = 0
    AF_UNIX = 1
    AF_INET = 2
    AF_INET6 = 30 if _IS_MAC else 10

class SocketKind(IntEnum):
    SOCK_STREAM = 1
    SOCK_DGRAM = 2
    SOCK_RAW = 3
    SOCK_RDM = 4
    SOCK_SEQPACKET = 5

AF_UNSPEC = AddressFamily.AF_UNSPEC
AF_UNIX = AddressFamily.AF_UNIX
AF_INET = AddressFamily.AF_INET
AF_INET6 = AddressFamily.AF_INET6
SOCK_STREAM = SocketKind.SOCK_STREAM
SOCK_DGRAM = SocketKind.SOCK_DGRAM
SOCK_RAW = SocketKind.SOCK_RAW
SOCK_RDM = SocketKind.SOCK_RDM
SOCK_SEQPACKET = SocketKind.SOCK_SEQPACKET

SOL_SOCKET = 65535 if _IS_MAC else 1
SOL_IP = 0
SOL_TCP = 6
SOL_UDP = 17
SO_DEBUG = 1
SO_ACCEPTCONN = 2 if _IS_MAC else 30
SO_REUSEADDR = 4 if _IS_MAC else 2
SO_KEEPALIVE = 8 if _IS_MAC else 9
SO_DONTROUTE = 16 if _IS_MAC else 5
SO_BROADCAST = 32 if _IS_MAC else 6
SO_LINGER = 128 if _IS_MAC else 13
SO_OOBINLINE = 256 if _IS_MAC else 10
SO_REUSEPORT = 512 if _IS_MAC else 15
SO_SNDBUF = 4097 if _IS_MAC else 7
SO_RCVBUF = 4098 if _IS_MAC else 8
SO_SNDLOWAT = 4099 if _IS_MAC else 19
SO_RCVLOWAT = 4100 if _IS_MAC else 18
SO_SNDTIMEO = 4101 if _IS_MAC else 21
SO_RCVTIMEO = 4102 if _IS_MAC else 20
SO_ERROR = 4103 if _IS_MAC else 4
SO_TYPE = 4104 if _IS_MAC else 3
MSG_OOB = 1
MSG_PEEK = 2
MSG_DONTROUTE = 4
MSG_EOR = 8 if _IS_MAC else 128
MSG_TRUNC = 16 if _IS_MAC else 32
MSG_CTRUNC = 32 if _IS_MAC else 8
MSG_WAITALL = 64 if _IS_MAC else 256
MSG_DONTWAIT = 128 if _IS_MAC else 64
SHUT_RD = 0
SHUT_WR = 1
SHUT_RDWR = 2
SOMAXCONN = 128 if _IS_MAC else 4096
IPPROTO_IP = 0
IPPROTO_ICMP = 1
IPPROTO_TCP = 6
IPPROTO_UDP = 17
IPPROTO_IPV6 = 41
IPPROTO_ICMPV6 = 58
IPPROTO_RAW = 255
TCP_NODELAY = 1
TCP_MAXSEG = 2
TCP_KEEPINTVL = 257 if _IS_MAC else 5
TCP_KEEPCNT = 258 if _IS_MAC else 6
IP_TOS = 3 if _IS_MAC else 1
IP_TTL = 4 if _IS_MAC else 2
IP_MULTICAST_IF = 9 if _IS_MAC else 32
IP_MULTICAST_TTL = 10 if _IS_MAC else 33
IP_MULTICAST_LOOP = 11 if _IS_MAC else 34
IP_ADD_MEMBERSHIP = 12 if _IS_MAC else 35
IP_DROP_MEMBERSHIP = 13 if _IS_MAC else 36
IPV6_V6ONLY = 27 if _IS_MAC else 26
IPV6_UNICAST_HOPS = 4 if _IS_MAC else 16
IPV6_MULTICAST_HOPS = 10 if _IS_MAC else 18
IPV6_MULTICAST_IF = 9 if _IS_MAC else 17
IPV6_MULTICAST_LOOP = 11 if _IS_MAC else 19
IPV6_JOIN_GROUP = 12 if _IS_MAC else 20
IPV6_LEAVE_GROUP = 13 if _IS_MAC else 21
INADDR_ANY = 0
INADDR_BROADCAST = 4294967295
INADDR_LOOPBACK = 2130706433
INADDR_NONE = 4294967295
AI_PASSIVE = 1
AI_CANONNAME = 2
AI_NUMERICHOST = 4
AI_NUMERICSERV = 4096 if _IS_MAC else 1024
AI_ALL = 256 if _IS_MAC else 16
AI_ADDRCONFIG = 1024 if _IS_MAC else 32
AI_V4MAPPED = 2048 if _IS_MAC else 8
EAI_ADDRFAMILY = 1 if _IS_MAC else -9
EAI_AGAIN = 2 if _IS_MAC else -3
EAI_BADFLAGS = 3 if _IS_MAC else -1
EAI_FAIL = 4 if _IS_MAC else -4
EAI_FAMILY = 5 if _IS_MAC else -6
EAI_MEMORY = 6 if _IS_MAC else -10
EAI_NODATA = 7 if _IS_MAC else -5
EAI_NONAME = 8 if _IS_MAC else -2
EAI_SERVICE = 9 if _IS_MAC else -8
EAI_SOCKTYPE = 10 if _IS_MAC else -7
EAI_SYSTEM = 11 if _IS_MAC else -11
EAI_OVERFLOW = 14 if _IS_MAC else -12
NI_MAXHOST = 1025
NI_MAXSERV = 32
NI_NOFQDN = 1 if _IS_MAC else 4
NI_NUMERICHOST = 2 if _IS_MAC else 1
NI_NAMEREQD = 4 if _IS_MAC else 8
NI_NUMERICSERV = 8 if _IS_MAC else 2
NI_DGRAM = 16

has_ipv6 = True

error = OSError
timeout = TimeoutError

class gaierror(OSError):
    __module__ = "socket"

class herror(OSError):
    __module__ = "socket"

def _raise_last() -> None:
    raise _failure(LastFailure())

# The first two bytes say what kind of address it is.
def _head(family: int, size: int) -> bytes:
    return bytes([size, family]) if _IS_MAC else family.to_bytes(2, "little")

def _port(value: Any, who: str) -> int:
    if not isinstance(value, int):
        raise TypeError(f"'{type(value).__name__}' object cannot be interpreted as an integer")
    if not 0 <= int(value) <= 65535:
        raise OverflowError(f"{who}(): port must be 0-65535.")
    return int(value)

# What is in a tuple, whichever kind it is.
def _parts(address: Any) -> list[Any]:
    return [address[at] for at in range(len(address))]

def _of_host(host: str, family: int) -> bytes:
    if not host:
        return bytes(16 if family == AF_INET6 else 4)
    if host == "<broadcast>" and family == AF_INET:
        return b"\xff\xff\xff\xff"
    found = SocketAddress(5, family, host.encode())
    if found:
        return found
    # The first way to it counts.
    data = bytes.fromhex(_ways(host, None, family, 0, 0, 0)[0].split(" ")[3])
    return data[8:24] if family == AF_INET6 else data[4:8]

# The bytes for the system.
def _packed(family: int, address: Any, who: str) -> bytes:
    if family == AF_UNIX:
        if not isinstance(address, str):
            raise TypeError(f"a bytes-like object is required, not '{type(address).__name__}'")
        path = str(address).encode()
        if len(path) >= (104 if _IS_MAC else 108):
            raise OSError("AF_UNIX path too long")
        return _head(family, len(path) + 2) + path + b"\0"
    name = "AF_INET6" if family == AF_INET6 else "AF_INET"
    RefuseLater(family == AF_INET or family == AF_INET6, "addresses of this family are not supported yet")
    if not isinstance(address, tuple):
        raise TypeError(f"{who}(): {name} address must be tuple, not {type(address).__name__}")
    parts = _parts(address)
    if family == AF_INET and len(parts) != 2:
        raise TypeError("AF_INET address must be a pair (host, port)")
    if family == AF_INET6 and not 2 <= len(parts) <= 4:
        raise TypeError("AF_INET6 address must be a tuple (host, port[, flowinfo[, scopeid]])")
    host = parts[0]
    if not isinstance(host, str):
        raise TypeError(f"str, bytes or bytearray expected, not {type(host).__name__}")
    port = _port(parts[1], who).to_bytes(2)
    if family == AF_INET:
        return _head(family, 16) + port + _of_host(str(host), family) + bytes(8)
    flow = int(parts[2]) if len(parts) > 2 else 0
    scope = int(parts[3]) if len(parts) > 3 else 0
    if not 0 <= flow <= 0xFFFFF:
        raise OverflowError(f"{who}(): flowinfo must be 0-1048575.")
    return _head(family, 28) + port + flow.to_bytes(4) + _of_host(str(host), family) + scope.to_bytes(4, "little")

def _family_of(data: bytes) -> int:
    return data[1] if _IS_MAC else data[0]

def _unpacked(data: bytes) -> Any:
    if len(data) < 2:
        return None
    family = _family_of(data)
    port = int.from_bytes(data[2:4])
    if family == AF_INET:
        return inet_ntoa(data[4:8]), port
    if family == AF_INET6:
        host = SocketAddress(6, family, data[8:24]).decode()
        return host, port, int.from_bytes(data[4:8]), int.from_bytes(data[24:28], "little")
    return data[2:].partition(b"\0")[0].decode()

# The other side of a connection. Some of them have no address.
def _other(data: bytes) -> Any:
    return _unpacked(data) if data else None

class socket:
    __module__ = "socket"

    def __init__(self, family: int = -1, type: int = -1, proto: int = -1, fileno: int | None = None) -> None:
        self._family = int(AF_INET) if family == -1 else int(family)
        self._kind = int(SOCK_STREAM) if type == -1 else int(type)
        self._protocol = 0 if proto == -1 else proto
        self._timeout: float | None = None
        self._readers = 0
        self._is_closed = False
        # The file gives the connection back when nobody holds this object any more.
        self._file = BufferedRandom(-1, "", "rb+")
        self._handle = -1
        if fileno is None:
            number = SocketCall(0, self._family, self._kind, self._protocol)
            if number < 0:
                _raise_last()
        else:
            number = fileno
            if number < 0:
                raise ValueError("negative file descriptor")
            if family == -1:
                self._family = _family_of(_named(2, number))
            if type == -1:
                self._kind = int.from_bytes(_option(number, SOL_SOCKET, SO_TYPE, 4), "little")
        self._file._number = FileAdopt(self._file, number)
        self._handle = number
        if _defaults.timeout is not None:
            self.settimeout(_defaults.timeout)

    def __enter__(self) -> "socket":
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        if not self._is_closed:
            self.close()

    def __repr__(self) -> str:
        text = f"<socket.socket{' [closed]' if self._is_closed else ''} fd={self.fileno()}"
        text += f", family={self._family}, type={self._kind}, proto={self._protocol}"
        if not self._is_closed:
            for what, name in ((2, "laddr"), (3, "raddr")):
                address = _unpacked(SocketAddress(what, self._handle, b""))
                if address:
                    text += f", {name}={address}"
        return text + ">"

    @property
    def family(self) -> AddressFamily:
        return AddressFamily(self._family)

    @property
    def type(self) -> SocketKind:
        return SocketKind(self._kind)

    @property
    def proto(self) -> int:
        return self._protocol

    @property
    def timeout(self) -> float | None:
        return self._timeout

    def fileno(self) -> int:
        return -1 if self._is_closed else self._handle

    def close(self) -> None:
        self._is_closed = True
        if self._readers <= 0:
            self._end()

    def _end(self) -> None:
        if self._handle >= 0:
            self._handle = -1
            self._file.close()

    # Gives the number away, which stays open.
    def detach(self) -> int:
        self._is_closed = True
        number = self._handle
        if number >= 0:
            copy = SystemCall(1, number, 0)
            self._end()
            SystemCall(2, copy, number)
            SystemCall(0, copy, 0)
        return number

    def dup(self) -> "socket":
        copy = SystemCall(1, self.fileno(), 0)
        if copy < 0:
            _raise_last()
        new = socket(self._family, self._kind, self._protocol, copy)
        new.settimeout(self._timeout)
        return new

    # ---- How long to wait ----

    def settimeout(self, value: float | None) -> None:
        if value is not None and value < 0:
            raise ValueError("Timeout value out of range")
        self._timeout = value
        self._wait_never(value is not None)

    def gettimeout(self) -> float | None:
        return self._timeout

    def setblocking(self, flag: bool) -> None:
        self.settimeout(None if flag else 0.0)

    def getblocking(self) -> bool:
        return self._timeout != 0.0

    # Whether the system says at once that nothing is there yet.
    def _wait_never(self, is_set: bool) -> None:
        flags = SystemCall(20, self._handle, 3)
        if flags < 0:
            _raise_last()
        flag = 4 if _IS_MAC else 2048
        SystemControl(0, self._handle, 4, flags | flag if is_set else flags & ~flag)

    def _until(self) -> float:
        return monotonic() + (self._timeout or 0.0)

    # Waits until something can come (1) or go (4), if there is a time for it.
    def _wait(self, event: int, end: float) -> None:
        if self._handle < 0:
            raise _failure(9)
        if self._timeout is None or self._timeout == 0.0:
            return
        while True:
            left = end - monotonic()
            if left < 0:
                raise TimeoutError("timed out")
            if _poll(f"{self._handle} {event}", int(left * 1000) + 1):
                return

    # After a call that failed: it is made again after a signal, or if there is time left.
    def _again(self) -> None:
        if not _goes_on() and not (self._timeout and LastFailure() == EAGAIN):
            _raise_last()

    # ---- Addresses ----

    def bind(self, address: Any, /) -> None:
        if not SocketAddress(0, self._handle, _packed(self._family, address, "bind")):
            _raise_last()

    def listen(self, backlog: int = 128, /) -> None:
        if SocketCall(1, self._handle, max(backlog, 0), 0) < 0:
            _raise_last()

    def accept(self) -> tuple["socket", Any]:
        end = self._until()
        while True:
            self._wait(1, end)
            found = SocketAddress(4, self._handle, b"")
            if found:
                break
            self._again()
        new = socket(self._family, self._kind, self._protocol, int.from_bytes(found[:4], "little"))
        # A new connection waits, even if this one doesn't.
        new._wait_never(new._timeout is not None)
        return new, _unpacked(found[4:]) if len(found) > 5 else ""

    # The number of what went wrong, or 0.
    def _connect(self, address: Any) -> int:
        data = _packed(self._family, address, "connect")
        if self._handle < 0:
            return 9
        if SocketAddress(1, self._handle, data):
            return 0
        failure = LastFailure()
        if failure == 4:
            _goes_on()
        elif failure != EINPROGRESS or self._timeout is None or self._timeout == 0.0:
            return failure
        if self._timeout is None:
            while not _poll(f"{self._handle} 4", 1000000):
                pass
        else:
            self._wait(4, self._until())
        return self.getsockopt(SOL_SOCKET, SO_ERROR)

    def connect(self, address: Any, /) -> None:
        failure = self._connect(address)
        if failure:
            raise _failure(failure)

    def connect_ex(self, address: Any, /) -> int:
        try:
            return self._connect(address)
        except TimeoutError:
            return EAGAIN

    def getsockname(self) -> Any:
        return _unpacked(_named(2, self._handle))

    def getpeername(self) -> Any:
        return _unpacked(_named(3, self._handle))

    def shutdown(self, how: int, /) -> None:
        if SocketCall(2, self._handle, how, 0) < 0:
            _raise_last()

    def getsockopt(self, level: int, optname: int, /) -> int:
        return int.from_bytes(_option(self._handle, level, optname, 4), "little", signed=True)

    def getsockopt(self, level: int, optname: int, buflen: int, /) -> bytes:
        if not 0 < buflen <= 1024:
            raise OSError("getsockopt buflen out of range")
        return _option(self._handle, level, optname, buflen)

    def setsockopt(self, level: int, optname: int, value: int | bytes, /) -> None:
        data = value if isinstance(value, bytes) else int(value).to_bytes(4, "little", signed=True)
        if not SocketOption(self._handle, level, optname, data, 0):
            _raise_last()

    # ---- Data ----

    # Only recvfrom needs an address in front of the data. A successful read may be empty.
    def _receive(self, size: int, flags: int, who: str) -> bytes:
        if size < 0:
            raise ValueError(f"negative buffersize in {who}")
        end = self._until()
        while True:
            self._wait(1, end)
            found = SocketReceive(self._handle, size, flags, int(who == "recvfrom"))
            if found or LastFailure() == 0:
                return found
            self._again()

    def recv(self, bufsize: int, flags: int = 0, /) -> bytes:
        # A zero-length recv never checks the descriptor or consumes a datagram.
        if bufsize == 0:
            return b""
        return self._receive(bufsize, flags, "recv")

    def recvfrom(self, bufsize: int, flags: int = 0, /) -> tuple[bytes, Any]:
        found = self._receive(bufsize, flags, "recvfrom")
        start = 1 + found[0]
        return found[start:], _other(found[1:start])

    def recv_into(self, buffer: bytearray, nbytes: int = 0, flags: int = 0) -> int:
        if nbytes < 0:
            raise ValueError("negative buffersize in recv_into")
        if nbytes > len(buffer):
            raise ValueError("buffer too small for requested bytes")
        data = self.recv(nbytes or len(buffer), flags)
        buffer[:len(data)] = data
        return len(data)

    def _send(self, data: bytes, start: int, flags: int, address: bytes, end: float) -> int:
        while True:
            self._wait(4, end)
            count = SocketSend(self._handle, data, start, flags, address)
            if count >= 0:
                return count
            self._again()

    def send(self, data: bytes | bytearray, flags: int = 0, /) -> int:
        return self._send(bytes(data), 0, flags, b"", self._until())

    def sendall(self, data: bytes | bytearray, flags: int = 0, /) -> None:
        whole = bytes(data)
        end = self._until()
        start = self._send(whole, 0, flags, b"", end)
        while start < len(whole):
            start += self._send(whole, start, flags, b"", end)

    def sendto(self, data: bytes | bytearray, address: Any, /) -> int:
        return self._send(bytes(data), 0, 0, _packed(self._family, address, "sendto"), self._until())

    def sendto(self, data: bytes | bytearray, flags: int, address: Any, /) -> int:
        return self._send(bytes(data), 0, flags, _packed(self._family, address, "sendto"), self._until())

    def makefile(self, mode: Literal["rb", "br", "wb", "bw", "rwb", "rbw", "wrb", "wbr", "brw", "bwr"], buffering: int | None = None) -> BufferedIOBase:
        return _Stream(self, "r" in mode, "w" in mode, buffering != 0)

    def makefile(
        self, mode: str = "r", buffering: int | None = None, *, encoding: str | None = None,
        errors: str | None = None, newline: str | None = None,
    ) -> TextIOBase:
        for letter in mode:
            if letter not in "rwb":
                raise ValueError(f"invalid mode {mode!r} (only r, w, b allowed)")
        RefuseLater("b" not in mode, "a mode for bytes that is only known while the program runs is not supported yet")
        file = _Stream(self, "r" in mode or "w" not in mode, "w" in mode, True)
        text = _text_over(file, str(self._handle), encoding, errors, newline)
        text._mode = mode
        return text

SocketType = socket

def _named(what: int, number: int) -> bytes:
    data = SocketAddress(what, number, b"")
    if not data:
        _raise_last()
    return data

def _option(number: int, level: int, option: int, size: int) -> bytes:
    data = SocketOption(number, level, option, b"", size)
    if not data:
        _raise_last()
    return data

# A connection as a file. It stays open until both are closed.
class _Stream(BufferedIOBase):
    __module__ = "_io"

    def __init__(self, connection: socket, reads: bool, writes: bool, waits: bool) -> None:
        self._connection = connection
        self._reads = reads
        self._writes = writes
        self._waits = waits
        self._data = b""
        self._at = 0
        self._left = bytearray()
        self._is_closed = False
        self.name = connection.fileno()
        connection._readers += 1

    @property
    def closed(self) -> bool:
        return self._is_closed

    def __enter__(self) -> "_Stream":
        self._open()
        return self

    def _open(self) -> None:
        if self._is_closed:
            raise ValueError("I/O operation on closed file.")

    def readable(self) -> bool:
        return self._reads

    def writable(self) -> bool:
        return self._writes

    def fileno(self) -> int:
        self._open()
        return self._connection.fileno()

    # Whether something new came in.
    def _more(self) -> bool:
        data = self._connection.recv(65536)
        self._data = self._data[self._at:] + data
        self._at = 0
        return len(data) > 0

    def _taken(self, end: int) -> bytes:
        data = self._data[self._at:end]
        self._at += len(data)
        return data

    def read(self, size: int | None = -1) -> bytes:
        self._open()
        if not self._reads:
            raise OSError("not readable")
        if size is None or size < 0:
            parts = [self._taken(len(self._data))]
            while data := self._connection.recv(65536):
                parts.append(data)
            return b"".join(parts)
        while len(self._data) - self._at < size and self._more():
            pass
        return self._taken(self._at + size)

    def readline(self, size: int | None = -1) -> bytes:
        self._open()
        if not self._reads:
            raise OSError("not readable")
        most = -1 if size is None else size
        seen = 0
        while (end := self._data.find(b"\n", self._at + seen)) < 0:
            seen = len(self._data) - self._at
            if 0 <= most <= seen or not self._more():
                end = len(self._data) - 1
                break
        end += 1
        return self._taken(end if most < 0 else min(end, self._at + most))

    def write(self, buffer: bytes | bytearray) -> int:
        self._open()
        if not self._writes:
            raise OSError("not writable")
        if not self._waits:
            return self._connection.send(buffer)
        self._left += bytes(buffer)
        if len(self._left) >= 8192:
            self.flush()
        return len(buffer)

    def flush(self) -> None:
        self._open()
        if self._left:
            data = bytes(self._left)
            self._left = bytearray()
            self._connection.sendall(data)

    def close(self) -> None:
        if self._is_closed:
            return
        try:
            self.flush()
        finally:
            self._is_closed = True
            self._connection._readers -= 1
            if self._connection._is_closed:
                self._connection.close()

class _Defaults:
    def __init__(self) -> None:
        self.timeout: float | None = None

_defaults: _Defaults = _Defaults()

# Stands for the usual time, because `None` means that there is no limit.
class _Usual:
    def __repr__(self) -> str:
        return "<object object>"

_usual: _Usual = _Usual()

def getdefaulttimeout() -> float | None:
    return _defaults.timeout

def setdefaulttimeout(timeout: float | None, /) -> None:
    if timeout is not None and timeout < 0:
        raise ValueError("Timeout value out of range")
    _defaults.timeout = timeout

def fromfd(fd: int, family: int, type: int, proto: int = 0) -> socket:
    copy = SystemCall(1, fd, 0)
    if copy < 0:
        _raise_last()
    return socket(family, type, proto, copy)

def dup(fd: int, /) -> int:
    copy = SystemCall(1, fd, 0)
    if copy < 0:
        _raise_last()
    return copy

def close(fd: int, /) -> None:
    if SystemCall(0, fd, 0) < 0:
        _raise_last()

def socketpair(family: int | None = None, type: int = 1, proto: int = 0) -> tuple[socket, socket]:
    kind = int(AF_UNIX) if family is None else family
    both = SocketCall(3, kind, type, proto)
    if both < 0:
        _raise_last()
    return socket(kind, type, proto, both % 4294967296), socket(kind, type, proto, both // 4294967296)

def create_connection(
    address: Any, timeout: int | float | _Usual | None = _usual, source_address: Any = None,
    *, all_errors: bool = False,
) -> socket:
    RefuseLater(not all_errors, "`all_errors=True` is not supported yet")
    if not isinstance(address, tuple):
        raise TypeError(f"cannot unpack non-iterable {type(address).__name__} object")
    parts = _parts(address)
    if len(parts) != 2:
        problem_is = "too many" if len(parts) > 2 else "not enough"
        raise ValueError(f"{problem_is} values to unpack (expected 2, got {len(parts)})")
    host = parts[0] if parts[0] is None else str(parts[0])
    port = parts[1] if parts[1] is None else str(parts[1])
    problem: OSError = OSError("getaddrinfo returns an empty list")
    for family, kind, protocol, _, target in getaddrinfo(host, port, 0, SOCK_STREAM):
        new: socket | None = None
        try:
            new = socket(family, kind, protocol)
            if not isinstance(timeout, _Usual):
                new.settimeout(timeout)
            if source_address is not None:
                new.bind(source_address)
            new.connect(target)
            return new
        except OSError as failure:
            problem = failure
            if new is not None:
                new.close()
    raise problem

def create_server(
    address: Any, *, family: int = 2, backlog: int | None = None, reuse_port: bool = False,
    dualstack_ipv6: bool = False,
) -> socket:
    if dualstack_ipv6 and family != AF_INET6:
        raise ValueError("dualstack_ipv6 requires AF_INET6 family")
    new = socket(family, SOCK_STREAM)
    try:
        new.setsockopt(SOL_SOCKET, SO_REUSEADDR, 1)
        if reuse_port:
            new.setsockopt(SOL_SOCKET, SO_REUSEPORT, 1)
        if family == AF_INET6:
            new.setsockopt(IPPROTO_IPV6, IPV6_V6ONLY, 0 if dualstack_ipv6 else 1)
        try:
            new.bind(address)
        except OSError as problem:
            number = LastFailure()
            text = f"{_failure(number).strerror} (while attempting to bind on address {address!r})"
            raise _failure(number, "", text) from None
        new.listen(128 if backlog is None else backlog)
        return new
    except OSError:
        new.close()
        raise

def has_dualstack_ipv6() -> bool:
    try:
        with socket(AF_INET6, SOCK_STREAM) as trial:
            trial.setsockopt(IPPROTO_IPV6, IPV6_V6ONLY, 0)
            return True
    except OSError:
        return False

def _look_up(what: int, host: str, service: str, numbers: str) -> list[str]:
    first, *lines = SocketLookup(what, host, service, numbers).split("\n")
    number = int(first)
    if number == 0 or what > 1:
        return [first] + lines
    if number == EAI_SYSTEM:
        _raise_last()
    problem = gaierror(f"[Errno {number}] {lines[0]}")
    problem._args = f"{number}, {lines[0]!r}"
    raise problem

def _ways(host: str | None, port: str | None, family: int, kind: int, protocol: int, flags: int) -> list[str]:
    numbers = f"{int(family)} {int(kind)} {protocol} {flags}"
    return _look_up(0, "\0" if host is None else host, "\0" if port is None else port, numbers)[1:]

def getaddrinfo(
    host: str | None, port: int | str | None, family: int = 0, type: int = 0, proto: int = 0, flags: int = 0
) -> list[tuple[AddressFamily, SocketKind, int, str, Any]]:
    service = port if port is None or isinstance(port, str) else str(int(port))
    found: list[tuple[AddressFamily, SocketKind, int, str, Any]] = []
    for line in _ways(host, service, family, type, proto, flags):
        its_family, kind, protocol, address, name = line.split(" ", 4)
        parts = _unpacked(bytes.fromhex(address))
        found.append((AddressFamily(int(its_family)), SocketKind(int(kind)), int(protocol), name, parts))
    return found

def getnameinfo(sockaddr: Any, flags: int, /) -> tuple[str, str]:
    if not isinstance(sockaddr, tuple):
        raise TypeError("getnameinfo() argument 1 must be a tuple")
    parts = _parts(sockaddr)
    family = AF_INET6 if ":" in str(parts[0]) else AF_INET
    data = _packed(family, sockaddr, "getnameinfo")
    lines = _look_up(1, " ".join([str(byte) for byte in data]), "", str(flags))
    return lines[1], lines[2]

def gethostname() -> str:
    lines = SocketLookup(2, "", "", "").split("\n")
    if lines[0] != "0":
        _raise_last()
    return lines[1]

def gethostbyname(hostname: str, /) -> str:
    return inet_ntoa(_of_host(hostname, AF_INET))

def getservbyname(servicename: str, protocolname: str | None = None, /) -> int:
    lines = SocketLookup(3, servicename, "\0" if protocolname is None else protocolname, "").split("\n")
    if lines[0] != "0":
        raise OSError("service/proto not found")
    return int(lines[1].split(" ")[0])

def getservbyport(port: int, protocolname: str | None = None, /) -> str:
    if not 0 <= port <= 65535:
        raise OverflowError("getservbyport: port must be 0-65535.")
    lines = SocketLookup(4, "\0", "\0" if protocolname is None else protocolname, str(port)).split("\n")
    if lines[0] != "0":
        raise OSError("port/proto not found")
    return lines[1].split(" ")[1]

def inet_aton(ip_addr: str, /) -> bytes:
    found = SocketAddress(7, 0, ip_addr.encode())
    if not found:
        raise OSError("illegal IP address string passed to inet_aton")
    return found

def inet_ntoa(packed_ip: bytes, /) -> str:
    if len(packed_ip) != 4:
        raise OSError("packed IP wrong length for inet_ntoa")
    return ".".join([str(byte) for byte in packed_ip])

def inet_pton(address_family: int, ip_string: str, /) -> bytes:
    found = SocketAddress(5, address_family, ip_string.encode())
    if not found:
        if address_family != AF_INET and address_family != AF_INET6:
            _raise_last()
        raise OSError("illegal IP address string passed to inet_pton")
    return found

def inet_ntop(address_family: int, packed_ip: bytes, /) -> str:
    if address_family != AF_INET and address_family != AF_INET6:
        raise ValueError(f"unknown address family {address_family}")
    if len(packed_ip) != (4 if address_family == AF_INET else 16):
        raise ValueError("invalid length of packed IP address string")
    return SocketAddress(6, address_family, packed_ip).decode()

def _swapped(number: int, size: int) -> int:
    if number < 0:
        raise ValueError("Cannot convert negative int")
    if number >> size * 8:
        raise OverflowError(f"Python int too large for C uint{size * 8}_t")
    return int.from_bytes(number.to_bytes(size, "little"))

def htons(x: int, /) -> int:
    return _swapped(x, 2)

def ntohs(x: int, /) -> int:
    return _swapped(x, 2)

def htonl(x: int, /) -> int:
    return _swapped(x, 4)

def ntohl(x: int, /) -> int:
    return _swapped(x, 4)
