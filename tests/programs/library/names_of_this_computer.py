"""UUIDs with the address of a computer, and what `platform` says about other systems."""

import platform
import sys
import uuid

number = uuid.UUID(int=5, is_safe=uuid.SafeUUID.safe)
print(number, number.is_safe, uuid.uuid4().is_safe, number == uuid.UUID(int=5), repr(number))
print(uuid.getnode() == uuid.getnode(), 0 < uuid.getnode() < 2**48, uuid.uuid6().node == uuid.getnode())
print(uuid.SafeUUID(-1), uuid.SafeUUID.unknown.value)
sys.argv[1:] = ["-u", "uuid5", "-n", "@dns", "-N", "example.org", "-C", "2"]
uuid.main()
sys.argv[1:] = ["--uuid", "uuid3", "--namespace", str(uuid.NAMESPACE_URL), "--name", "x"]
uuid.main()

print(platform.android_ver(), platform.android_ver(api_level=3).api_level)
print(platform.ios_ver(model="x"), platform.win32_edition(), platform.win32_is_iot())
systems = [("SunOS", "5.8"), ("SunOS", "4.1"), ("SunOS", "x"), ("SunOS", "5"), ("Darwin", "1"), ("win32", "1")]
for name, release in systems:
    print(platform.system_alias(name, release, "v"))
