"""What `sys` says about numbers, versions and texts."""

import sys

print(sys.version_info, sys.version_info >= (3, 8), sys.version_info[:2] == (3, 15), sys.version_info[0])
print(sys.version_info.major, sys.version_info.releaselevel, sys.version_info < (4,), len(sys.version_info))
print("%d.%d" % sys.version_info[:2], ".".join(map(str, sys.version_info[:3])), hex(sys.hexversion))
major, minor = sys.version_info[:2]
print(major, minor)
if sys.version_info >= (3, 11):
    print("new enough")
print(sys.float_info, sys.float_info.epsilon, sys.float_info.max)
print(sys.int_info, sys.hash_info, sys.hash_info.modulus, sys.api_version)
print(sys.getdefaultencoding(), sys.getfilesystemencoding(), sys.getfilesystemencodeerrors())
print(sys.float_repr_style, sys.getswitchinterval(), sys.is_finalizing(), sys.intern("ab"), repr(sys.abiflags))

n = len(sys.argv)
big = 10 ** (1000 * n)
for limit in (1000, 640, 0, 4300, 639, -1, 5000, 2**31):
    try:
        sys.set_int_max_str_digits(limit)
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)
    print(limit, sys.get_int_max_str_digits())
    for number in (big, -big * 10**3500, 7**n):
        try:
            print(len(str(number)), len(f"{number:,}"), len("%d" % number), len(f"{number}"))
        except ValueError as error:
            print(error)
    try:
        print(int("7" * (700 * n)) % 1000, int("0x" + "f" * 6000, 16) % 1000)
    except ValueError as error:
        print(error)
sys.set_int_max_str_digits(0)
print(len(str(3**100000)))


def more_flags() -> None:
    print(sys.flags.thread_inherit_context, sys.flags.context_aware_warnings, sys.flags.gil, sys.flags.lazy_imports)
    kind, error, trace = sys.exc_info()
    print(kind is None, error, trace is None, sys.exception())
    try:
        raise ValueError("a")
    except ValueError:
        kind, error, trace = sys.exc_info()
        print(kind, repr(error), trace is None, sys.exception() is error)


more_flags()
