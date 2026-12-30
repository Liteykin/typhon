"""The hosts and parts of networks whose version is open, in loops and in variables."""

import ipaddress

for text in ("10.0.0.0/29", "2001:db8::/126"):
    network = ipaddress.ip_network(text)
    for host in network.hosts():
        print(host, host in network)
    print([str(part) for part in network.subnets(new_prefix=network.prefixlen + 1)], len(list(network.hosts())))

hosts = ipaddress.IPv4Network("10.0.0.0/29").hosts()
print(next(hosts), next(hosts), list(hosts), next(hosts, None))
