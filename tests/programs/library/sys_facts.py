"""What `sys` says about Python and the machine, and the limits that a program can set."""

import json
import sys


def big(size: int) -> str:
    return str(10**size)


def tries(size: int) -> None:
    for way in range(6):
        try:
            if way == 0:
                print(len(big(size)))
            elif way == 1:
                print(int("1" * (size + 1)) % 7)
            elif way == 2:
                print(len(f"{10**size}"))
            elif way == 3:
                print(len(json.dumps(10**size)))
            elif way == 4:
                print(len(f"{10**size:,}"))
            else:
                print(len("%d" % 10**size))
        except ValueError as error:
            print(way, error)


print(sys.get_int_max_str_digits())
tries(4299)
tries(4300)
sys.set_int_max_str_digits(640)
print(sys.get_int_max_str_digits())
tries(639)
tries(640)
sys.set_int_max_str_digits(0)
print(sys.get_int_max_str_digits())
tries(6000)
for limit in (-1, 639, 2**40, len(sys.argv) * 5000):
    try:
        sys.set_int_max_str_digits(maxdigits=limit)
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)
print(sys.get_int_max_str_digits())
print(len(repr([10**4999])), len(repr({"a": -(10**4999)})))

print(sys.version_info, sys.version_info.major, sys.version_info.minor, sys.version_info >= (3, 8))
print(sys.version_info[:2], sys.version_info[0], "%d.%d" % sys.version_info[:2], sys.version_info < (4,))
if sys.version_info >= (3, 11):
    print("new")
print("{0.major}.{0.minor}".format(sys.version_info), sys.version.split()[0], sys.hexversion, sys.api_version)
major, minor, micro, level, serial = sys.version_info
print(major, minor, micro, level, serial)
print(sys.version_info.releaselevel, sys.version_info.serial, sys.version_info.micro)
print(sys.float_info)
print(sys.float_info.epsilon, sys.float_info.max, sys.float_info.min, sys.float_info.dig, sys.float_info[0])
print(sys.int_info, sys.int_info.bits_per_digit)
print(sys.hash_info, sys.hash_info.modulus)
f = sys.flags
print(f.debug, f.optimize, f.interactive, f.utf8_mode, f.dev_mode, f.int_max_str_digits, f.gil, f.safe_path, len(f))
print(str(f).replace("dont_write_bytecode=1", "dont_write_bytecode=0"))
print(sys.implementation.name, sys.implementation.cache_tag, sys.implementation.version[:2])
print(sys.abi_info, sys.abi_info.pointer_bits)
print(repr(sys.abiflags), sys.float_repr_style, sys.platlibdir, sys.warnoptions, sys.pycache_prefix)
print(sys.copyright)

for limit in (5000, 0, -5, 2**31):
    try:
        sys.setrecursionlimit(limit)
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)
    print(sys.getrecursionlimit())
print(sys.getswitchinterval())
for interval in (0.25, 0, -1.5, 1e-7, 0.0123456789, 3, 1e30):
    try:
        sys.setswitchinterval(interval)
    except ValueError as error:
        print(error)
    print(sys.getswitchinterval())
print(sys.getdefaultencoding(), sys.getfilesystemencoding(), sys.getfilesystemencodeerrors())
print(sys.gettrace(), sys.getprofile(), sys.gettrace() is None)
sys.audit("a.program", 1, "two")
sys.audit("nothing")
a = "".join(["ab", str(len(sys.argv))])
b = "".join(["a", "b", str(len(sys.argv))])
print(sys.intern(a) == sys.intern(b), sys.intern(a) == a)
print(len(sys.stdlib_module_names), "json" in sys.stdlib_module_names, "numpy" in sys.stdlib_module_names)
print(sorted(sys.stdlib_module_names))
