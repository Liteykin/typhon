# Only on Unix: there are no sockets on Windows yet.
"""Connections inside of this computer."""

import errno
import socket
import sys
from collections.abc import Callable
from typing import Any


def attempt(what: Callable[[], Any]) -> None:
    try:
        print(repr(what()))
    except (OSError, ValueError, TypeError, OverflowError) as error:
        print(type(error).__name__, error)


def shown(one: socket.socket) -> str:
    return repr(one).replace(f"fd={one.fileno()}", "fd=N").split(", laddr")[0]


HOST = "127.0.0.1"
n = len(sys.argv)

# A server and a client.
server = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
print(shown(server), server.family, server.type, server.proto, repr(server.family), server.timeout, server.getblocking())
print(server.getsockname(), server.getsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR))
server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, n)
print(server.getsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR) != 0)
print(len(server.getsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 8)))
server.bind((HOST, 0))
server.listen(5)
address = server.getsockname()
print(address[0], address[1] > 0, socket.SO_REUSEADDR in (2, 4))
client = socket.socket()
client.connect(address)
connection, other = server.accept()
print(other == client.getsockname(), connection.getsockname() == address, client.getpeername() == address)
print(shown(connection), connection.gettimeout(), repr(client).count("raddr"))
print(client.send(b"hello you"), connection.recv(3), connection.recv(100), client.sendall(b"!"))
client.shutdown(socket.SHUT_WR)
print(connection.recv(10), connection.recv(10))
connection.sendall(b"x" * 10)
print(client.recv(4, socket.MSG_PEEK), client.recv(4), client.recv(99))
data = bytearray(4)
connection.sendall(b"abcdef")
print(client.recv_into(data), data, client.recv_into(data, 1), data, client.recv_into(data), data)
attempt(lambda: client.recv(-n))
attempt(lambda: client.send(b"x"))
connection.close()
print(client.recv(5))
client.close()
client.close()
print(repr(client), client.fileno())
attempt(lambda: client.recv(1))
attempt(lambda: client.getsockname())
attempt(lambda: client.send(b""))
attempt(lambda: client.connect(address))

# Much data at once.
client = socket.create_connection(address, timeout=5)
connection, _ = server.accept()
connection.settimeout(5)
whole = bytes(range(256)) * 200
sent = 0
came = bytearray()
while len(came) < len(whole):
    if sent < len(whole):
        sent += client.send(whole[sent : sent + 8192])
    came += connection.recv(65536)
print(sent, bytes(came) == whole, client.gettimeout(), connection.timeout)

# Connections as files.
client.sendall(b"first line\nsecond\r\nthird with more\nrest")
client.shutdown(socket.SHUT_WR)
with connection.makefile("rb") as file:
    print(file.readline(), file.readline(3), file.readline(), file.read(5), file.readline(), file.read(), file.read())
with connection.makefile("w", encoding="utf-8") as words:
    words.write("ä one\ntwo\n")
    print("three", file=words)
connection.close()
for line in client.makefile("r", encoding="utf-8"):
    print(repr(line))
client.close()

# Not waiting, or not for long.
server.settimeout(0.01)
attempt(lambda: server.accept())
server.setblocking(False)
print(server.getblocking(), server.gettimeout())
try:
    server.accept()
except BlockingIOError as error:
    print(error.errno == errno.EAGAIN, error)
server.settimeout(None)
print(server.getblocking(), server.gettimeout())
attempt(lambda: server.settimeout(-n))
closed = server.getsockname()
server.close()
attempt(lambda: socket.create_connection(closed, timeout=2))
with socket.socket() as trial:
    print(trial.connect_ex(closed) == errno.ECONNREFUSED)
    attempt(lambda: trial.recv(1))
print(trial.fileno())

# Wrong addresses.
trial = socket.socket()
attempt(lambda: trial.bind((HOST, 65535 + n)))
attempt(lambda: trial.bind((HOST,)))
attempt(lambda: trial.bind(HOST))
attempt(lambda: trial.bind((HOST, "a")))
attempt(lambda: trial.getpeername())
trial.close()

# Pairs, copies and objects that nobody holds any more.
left, right = socket.socketpair()
print(repr(left.family), left.getsockname(), shown(left))
copy = left.dup()
copy.sendall(b"from the copy")
left.close()
print(right.recv(99))
copy.close()
print(right.recv(99))
attempt(lambda: right.sendall(b"x"))


def only_once() -> socket.socket:
    mine, its = socket.socketpair()
    mine.sendall(b"short")
    return its


kept = only_once()
print(kept.recv(99), kept.recv(99))
number = kept.detach()
again = socket.socket(fileno=number)
print(number > 2, kept.fileno(), again.fileno() == number, repr(again.family), repr(again.type))
again.close()

# Messages.
first = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
first.bind((HOST, 0))
second = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
print(second.sendto(b"hey", first.getsockname()), second.sendto(b"there", 0, first.getsockname()))
message, sender = first.recvfrom(10)
print(message, sender[1] == second.getsockname()[1], first.recv(2))
attempt(lambda: second.send(b"q"))
second.close()
first.close()

# Names and numbers.
print(socket.gethostbyname(HOST), socket.gethostbyname(""), socket.gethostname() == socket.gethostname())
print(socket.getaddrinfo(HOST, 80, type=socket.SOCK_STREAM), socket.getaddrinfo("::1", 80, socket.AF_INET6, socket.SOCK_STREAM))
print(socket.getaddrinfo(None, 8080, socket.AF_INET, socket.SOCK_STREAM, 0, socket.AI_PASSIVE))
print(socket.getnameinfo((HOST, 80), socket.NI_NUMERICHOST | socket.NI_NUMERICSERV))
print(socket.getservbyname("http"), socket.getservbyname("domain", "udp"), socket.getservbyport(443))
attempt(lambda: socket.getservbyname("no such service"))
attempt(lambda: socket.getservbyport(65535 + n))
print(socket.inet_aton("1.2.3.4"), socket.inet_aton("1.2"), socket.inet_ntoa(b"abcd"))
print(socket.inet_pton(socket.AF_INET6, "::1"), socket.inet_ntop(socket.AF_INET6, bytes(15) + b"\1"))
attempt(lambda: socket.inet_aton("x" * n))
attempt(lambda: socket.inet_ntoa(b"abc"))
attempt(lambda: socket.inet_pton(socket.AF_INET, "1.2"))
attempt(lambda: socket.inet_ntop(socket.AF_INET, b"a"))
print(socket.htons(80), socket.ntohs(20480), socket.htonl(n), socket.ntohl(16777216))
attempt(lambda: socket.htons(65535 + n))
attempt(lambda: socket.htonl(-n))
print(socket.getdefaulttimeout(), socket.has_ipv6, socket.AF_INET.name, socket.SocketKind.SOCK_DGRAM)
socket.setdefaulttimeout(1.5)
with socket.create_server((HOST, 0)) as last:
    print(last.gettimeout(), last.getsockname()[0])
    try:
        socket.create_server(last.getsockname())
    except OSError as error:
        print(error.errno == errno.EADDRINUSE, str(error).split("(")[1])
attempt(lambda: socket.create_connection((HOST,)))
print([kind.name for kind in socket.SocketKind][:n], socket.has_dualstack_ipv6())


def talk(one: socket.socket) -> bytes:
    """Whoever calls this keeps the connection."""
    number = one.fileno()
    one.sendall(str(number > 2).encode())
    return b"sent"


# A connection stays open for as long as a variable has it.
for turn in range(n + 1):
    left, right = socket.socketpair()
    if turn:
        other_left, other_right = socket.socketpair()
        other_left.sendall(b"inner")
        print(other_right.recv(9))
    print(talk(left), right.recv(9))
