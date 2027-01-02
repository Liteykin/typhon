# Only on Unix: sockets are not available on Windows yet.
"""Empty reads, EOF, a failed read and an empty datagram are different outcomes."""

import socket

left, right = socket.socketpair()
left.sendall(b"hello")
print(right.recv(0), right.recv(2, socket.MSG_PEEK), right.recv(5))
right.setblocking(False)
try:
    right.recv(8)
except BlockingIOError:
    print("would block")
left.close()
print(right.recv(8), right.recv(8))
right.close()
print(right.recv(0))

with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as receiver:
    receiver.bind(("127.0.0.1", 0))
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sender:
        for message in (b"", b"", b"next"):
            sender.sendto(message, receiver.getsockname())
        print(receiver.recv(0), receiver.recv(8))
        data, address = receiver.recvfrom(8)
        print(data, address[1] == sender.getsockname()[1], receiver.recv(8))
