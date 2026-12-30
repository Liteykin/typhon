"""`ipaddress`: addresses, networks and interfaces, what they contain, and wrong ones."""

import ipaddress
import sys
from ipaddress import IPv4Address, IPv4Interface, IPv4Network, IPv6Address, IPv6Interface, IPv6Network, ip_address, ip_interface, ip_network

a = IPv4Address("192.168.1.10")
print(a, repr(a), int(a), a.packed, a + 5, a - 11, a.version, a.max_prefixlen, a.reverse_pointer, a.ipv6_mapped, a.is_private, a.is_global)
print(a == IPv4Address(3232235786), a < IPv4Address("192.168.1.9"), a >= a, {a: "x"}[a], sorted([a, a - 1, a + 1]), a == IPv6Address(1))
print(f"{a}|{a:>16s}|{a:*^20s}|{a:b}|{a:#x}|{a:_n}|{a:X}")
b = IPv6Address("2001:db8::8:800:200c:417a%eth0")
print(b, repr(b), b.exploded, b.scope_id, b + 1, b.is_private, b.is_reserved, b.is_link_local, b.reverse_pointer, sep="\n")
print(IPv6Address("::ffff:1.2.3.4").ipv4_mapped, IPv6Address("2002:102:304::").sixtofour, IPv6Address("2001:0:4136:e378:8000:63bf:3fff:fdd2").teredo)
print([str(IPv6Address(n)) for n in (0, 1, 1 << 112, 1 << 64 | 1, (1 << 128) - 1)])

n = IPv4Network("10.1.0.0/22")
print(n, n.network_address, n.broadcast_address, n.netmask, n.hostmask, n.num_addresses, n.with_netmask, n.with_hostmask, n.prefixlen)
print(IPv4Address("10.1.3.255") in n, IPv4Address("10.1.4.0") in n, n[5], n[-1], len(list(n.hosts())), [str(h) for h in n.hosts()][:3])
print(list(n.subnets()), list(n.subnets(new_prefix=24)), n.supernet(), n.supernet(new_prefix=8), list(n.subnets(prefixlen_diff=2))[-1])
other = IPv4Network("10.1.2.0/24")
print(n.overlaps(other), other.subnet_of(n), n.supernet_of(other), n.compare_networks(other), sorted([other, n]), list(n.address_exclude(other)))
print(sum(1 for _ in IPv4Network("10.0.0.0/20")), list(IPv4Network("1.2.3.4/31").hosts()), list(IPv6Network("fe80::/126")))
print(list(ipaddress.summarize_address_range(IPv4Address("1.0.0.1"), IPv4Address("1.0.1.9"))))
print(list(ipaddress.collapse_addresses([IPv4Network("1.0.0.0/25"), IPv4Network("1.0.0.128/25"), IPv4Network("9.0.0.0/8")])))
print(list(ipaddress.collapse_addresses([IPv6Address(4), IPv6Address(5), IPv6Address(7)])))
i = IPv4Interface("1.2.3.4/24")
print(i, repr(i), i.ip, i.network, i.with_netmask, i.with_hostmask, i.netmask, i == IPv4Interface("1.2.3.4/255.255.255.0"), i < IPv4Interface("1.2.3.4/25"))
print(IPv6Interface("1::2%x/64"), IPv6Interface("1::2/64").network, ip_interface("::1/8").network, ipaddress.v4_int_to_packed(5), ipaddress.v6_int_to_packed(7))
mixed: list[IPv4Address | IPv6Address] = [ip_address("::1"), ip_address("4.4.4.4"), ip_address(7)]
print(mixed, [x.version for x in mixed], [x.is_loopback for x in mixed])
net = ip_network("192.168.0.0/30")
if isinstance(net, IPv4Network):
    print([str(host) for host in net.hosts()], ip_network("10.0.0.7/8", strict=False))


def problem(kind: str, text: str) -> None:
    try:
        match kind:
            case "4":
                print(IPv4Address(text))
            case "6":
                print(IPv6Address(text))
            case "n":
                print(IPv4Network(text))
            case "N":
                print(IPv6Network(text))
            case "i":
                print(IPv4Interface(text))
            case _:
                print(ip_address(text), ip_network(text))
    except ValueError as error:
        print(kind, type(error).__name__, error)


for text in ["", "1.2.3", "1.2.3.256", "1.2.3.a", "1..2.3", "01.2.3.4", "1.2.3.4444", "1.2.3.4/8", *sys.argv[1:]]:
    problem("4", text)
for text in ["", "1::2::3", "1:2", ":1:2:3:4:5:6:7", "1:2:3:4:5:6:7:", "12345::", "g::", "::1.2.3", "1::%", "1:2:3:4:5:6:7:8:9", "1:" * 9 + "1", "1" * 50, "1" * 200]:
    problem("6", text)
for text in ["1.2.3.4/24", "1.2.3.0/33", "1.2.3.0/a", "1.2.3.0/255.0.255.0", "1/2/3", "1.2.3.0/0.0.0.255"]:
    problem("n", text)
    problem("i", text)
for text in ["1::/129", "1::1/64", "1::/255.0.0.0"]:
    problem("N", text)
problem("any", "x")
for call in range(9):
    try:
        match call:
            case 0:
                print(n[1024])
            case 1:
                print(list(n.subnets(prefixlen_diff=11)))
            case 2:
                print(n.supernet(prefixlen_diff=23))
            case 3:
                print(list(n.subnets(new_prefix=20)))
            case 4:
                print(IPv4Address(-1))
            case 5:
                print(IPv4Address(1 << 32))
            case 6:
                print(a < b)
            case 7:
                print(list(other.address_exclude(n)))
            case _:
                print(IPv6Address(b"123"))
    except (ValueError, IndexError, TypeError) as error:
        print(type(error).__name__, error)


def same_networks() -> None:
    four, six = ipaddress.ip_network("10.0.0.0/8"), ipaddress.ip_network("::/8")
    print(
        four == ipaddress.ip_network("10.0.0.0/8"), four != ipaddress.ip_network("10.0.0.0/9"),
        four == ipaddress.IPv4Interface("10.0.0.0/8").network,
    )
    print(ipaddress.IPv4Network("0.0.0.0/8") == ipaddress.IPv6Network("::/8"), {four: 1, six: 2}[six])


same_networks()
