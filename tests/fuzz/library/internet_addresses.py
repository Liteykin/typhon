import ipaddress
import sys
from random import Random

numbers = Random(int(sys.argv[1]))
PIECES = ["0", "1", "10", "ff", "ffff", "255", "256", "01", "2001", "db8", "fe80", "a", "", "g", "12345", "::", ":", ".", "1.2.3.4", "%eth", "/24", "/", "%"]
FOUR = ["10", "127", "169.254", "172.16", "192.168", "192.0.0", "192.0.2", "100.64", "224", "240", "255.255", "198.18", "0", "8.8", "192.0.0.9"]
SIX = ["::", "::1", "fe80::", "fc00::", "fec0::", "ff02::", "2001:db8::", "2002:", "64:ff9b::", "2001::", "100::", "3fff::", "::ffff:", "2001:30::", "4000::"]


def four() -> str:
    start = numbers.choice(FOUR) if numbers.random() < 0.7 else str(numbers.randrange(256))
    while start.count(".") < 3:
        start += f".{numbers.choice([0, 1, 255, numbers.randrange(256)])}"
    return start


def six() -> str:
    if numbers.random() < 0.4:
        parts = [f"{numbers.choice([0, 0, 0, 1, 0xFFFF, numbers.randrange(65536)]):x}" for _ in range(8)]
        if numbers.random() < 0.3:
            at = numbers.randrange(6)
            parts[at:at + numbers.randrange(1, 4)] = [""]
        return ":".join(parts)
    start = numbers.choice(SIX)
    if start.endswith("ffff:"):
        return start + four()
    if start == "2002:":
        return start + f"{numbers.randrange(65536):x}:{numbers.randrange(65536):x}::"
    return start + (f"{numbers.randrange(65536):x}" if start.endswith("::") else "") + numbers.choice(["", "", "%e"])


def show(text: str) -> None:
    try:
        a = ipaddress.ip_address(text)
        print(repr(a), a.exploded, a.compressed, int(a), a.packed, a.reverse_pointer, a.is_private, a.is_global, a.is_reserved)
        print(a.is_multicast, a.is_loopback, a.is_link_local, a.is_unspecified, a.version, f"{a:x} {a:#b} {a:_X} {a:n}")
        if isinstance(a, ipaddress.IPv6Address):
            print(a.ipv4_mapped, a.sixtofour, a.teredo, a.is_site_local, a.scope_id)
    except ValueError as error:
        print(text, error)
    for kind in (4, 6):
        try:
            print(ipaddress.IPv4Address(text) if kind == 4 else ipaddress.IPv6Address(text))
        except ipaddress.AddressValueError as error:
            print(error)


for _ in range(150):
    show("".join([numbers.choice(PIECES) for _ in range(numbers.randrange(1, 9))]))
    show(four())
    show(six())
    for text, bits in ((four(), 32), (six(), 128)):
        mask = str(numbers.randrange(bits + 2)) if numbers.random() < 0.8 or bits == 128 else four()
        try:
            n = ipaddress.ip_network(f"{text}/{mask}", strict=numbers.random() < 0.3)
            print(repr(n), n.network_address, n.broadcast_address, n.with_netmask, n.with_hostmask, n.num_addresses, n.exploded)
            print(n.is_private, n.is_global, n.is_multicast, n.is_reserved, n.is_link_local, n.is_loopback, n.is_unspecified)
            i = ipaddress.ip_interface(f"{text}/{mask}")
            print(repr(i), i.ip, i.network, i.with_netmask, i.is_private, i.exploded, i.netmask, i.hostmask, i.with_prefixlen)
            print(i.with_hostmask, i.reverse_pointer, n.reverse_pointer)
            print(ipaddress.ip_address(four()) in n, ipaddress.ip_address(six()) in n)
            if isinstance(n, ipaddress.IPv6Network):
                print(n[0], n[-1], n.supernet(), [str(part) for part in n.subnets()], n.is_site_local)
            else:
                print(n[0], n[-1], n.supernet(), [str(part) for part in n.subnets()])
                first = numbers.randrange(int(n.network_address), int(n.broadcast_address) + 1)
                part = ipaddress.IPv4Network((first, numbers.randrange(n.prefixlen, 33)), strict=False)
                print(part, list(n.address_exclude(part)), n.overlaps(part), part.subnet_of(n), n < part, n.compare_networks(part))
        except ValueError as error:
            print(text, mask, error)
    a, b = numbers.randrange(1 << 32), numbers.randrange(1 << 32)
    print(list(ipaddress.summarize_address_range(ipaddress.IPv4Address(min(a, b)), ipaddress.IPv4Address(max(a, b)))))
    parts = [ipaddress.IPv4Network((numbers.randrange(1 << 9) << 23, numbers.randrange(6, 10)), strict=False) for _ in range(6)]
    print(sorted(parts), list(ipaddress.collapse_addresses(parts)))
    print(list(ipaddress.collapse_addresses([ipaddress.IPv6Address(numbers.randrange(40)) for _ in range(20)])))
