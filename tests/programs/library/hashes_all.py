"""`hashlib`: SHA-3, SHAKE, BLAKE2 with its parameters, and the hashes that only `new` knows."""

import hashlib
import io

data = bytes(range(256)) * 5
made = [hashlib.sha3_224, hashlib.sha3_256, hashlib.sha3_384, hashlib.sha3_512]
for make in made:
    h = make(b"abc")
    print(h.name, h.digest_size, h.block_size, h.hexdigest(), str(h).split(" object")[0])
    for size in (0, 1, h.block_size - 1, h.block_size, h.block_size + 1, 1000):
        h.update(data[:size])
        print(size, make(data[:size]).hexdigest(), h.copy().hexdigest())
for name in ("blake2b", "blake2s", "md5"):
    h = hashlib.new(name)
    print(h.name, h.digest_size, h.block_size, h.hexdigest())
    for size in (1, 55, 56, 63, 64, 65, 111, 112, 127, 128, 129, 1280):
        h.update(data[:size])
        print(size, hashlib.new(name, data[:size]).hexdigest(), h.hexdigest())


def is_known(name: str, shown: str, digests: str) -> bool:
    """Whether a hash has the right name and digests. CPython lacks it if the library of the system does."""
    try:
        found = hashlib.new(name)
    except ValueError:
        return True
    sizes = (0, 1, 55, 56, 63, 64, 65, 111, 112, 127, 128, 129, 1280)
    parts = "".join([hashlib.new(name, data[:size]).hexdigest() for size in sizes])
    return f"{found.name} {found.digest_size} {found.block_size}" == shown and (
        hashlib.sha256(parts.encode()).hexdigest().startswith(digests))


print(is_known("sha512_224", "sha512_224 28 128", "4a13f10e384df95935e03fadd67dc9f6"))
print(is_known("sha512_256", "sha512_256 32 128", "a341c6926575bec8d99cc4c6682ed34c"))
print(is_known("SHA-512/256", "sha512_256 32 128", "a341c6926575bec8d99cc4c6682ed34c"))
print(is_known("SHA2-256", "sha256 32 64", "3a167269f21e4176c6e830d5fc4d697e"))
print(is_known("sha3-256", "sha3_256 32 136", "b64c9263baa2800e3a3730d85ee74426"))
print(is_known("sm3", "sm3 32 64", "1e61acbf6f6b9e78ca03775077856219"))
print(is_known("ripemd160", "ripemd160 20 64", "0609129e6be2fbc22db306d1e44c1904"))
print(is_known("md5-sha1", "md5-sha1 36 64", "f337901e8ba89119ee8aef43deadd82f"))

for shake in (hashlib.shake_128(b"abc"), hashlib.shake_256(), hashlib.new("shake_128", b"x"), hashlib.new("shake_256")):
    print(shake.name, shake.digest_size, shake.block_size, str(shake).split(" object")[0])
    other = shake.copy()
    other.update(data)
    print(shake.digest(0), shake.hexdigest(5), other.hexdigest(400), other.digest(168) == other.digest(169)[:168])
    other.update(bytearray(b"y"))
    print(other.hexdigest(8))
    try:
        shake.digest(-1)
    except ValueError as error:
        print(error)

big = hashlib.blake2b(data, digest_size=20, key=b"key", salt=b"salt", person=b"person")
small = hashlib.blake2s(data, digest_size=9, key=b"key", salt=b"salt", person=b"person")
print(big.name, big.digest_size, big.block_size, big.hexdigest(), small.hexdigest(), small.block_size)
other_big, other_small = big.copy(), small.copy()
other_big.update(b"more")
other_small.update(bytearray(b"more"))
print(other_big.hexdigest(), other_small.hexdigest(), big.hexdigest(), small.digest())
tree = hashlib.blake2b(b"x", fanout=2, depth=3, leaf_size=4000, node_offset=1 << 63, node_depth=2, inner_size=9)
print(tree.hexdigest())
print(hashlib.blake2b(b"x", fanout=0, depth=255, leaf_size=(1 << 32) - 1, last_node=True, inner_size=64).hexdigest())
print(hashlib.blake2s(b"x", fanout=2, node_offset=(1 << 48) - 1, node_depth=255, last_node=True).hexdigest())
print(hashlib.blake2b.SALT_SIZE, hashlib.blake2b.PERSON_SIZE, hashlib.blake2b.MAX_KEY_SIZE)
print(hashlib.blake2s.SALT_SIZE, hashlib.blake2s.MAX_DIGEST_SIZE, hashlib.blake2b(key=bytes(64)).hexdigest())

for number in range(15):
    try:
        match number:
            case 0:
                hashlib.blake2b(digest_size=0)
            case 1:
                hashlib.blake2s(digest_size=33)
            case 2:
                hashlib.blake2b(key=bytes(65))
            case 3:
                hashlib.blake2s(salt=bytes(9))
            case 4:
                hashlib.blake2b(person=bytes(17))
            case 5:
                hashlib.blake2b(fanout=256)
            case 6:
                hashlib.blake2b(depth=0)
            case 7:
                hashlib.blake2b(leaf_size=-1)
            case 8:
                hashlib.blake2b(leaf_size=1 << 32)
            case 9:
                hashlib.blake2b(node_offset=-1)
            case 10:
                hashlib.blake2b(node_offset=1 << 64)
            case 11:
                hashlib.blake2s(node_offset=1 << 48)
            case 12:
                hashlib.blake2b(node_depth=256)
            case 13:
                hashlib.blake2s(inner_size=33)
            case _:
                hashlib.new("SHAKE_128")
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)

print(sorted(hashlib.algorithms_guaranteed))
print(hashlib.algorithms_guaranteed <= hashlib.algorithms_available)
file = io.BytesIO(data * 300)
print(hashlib.file_digest(file, "sha256").hexdigest(), hashlib.sha256(data * 300).hexdigest())
file.seek(1)
print(hashlib.file_digest(file, hashlib.sha3_256).hexdigest())
print(hashlib.file_digest(io.BytesIO(data), "blake2b").hexdigest())
print(hashlib.file_digest(io.BytesIO(data), lambda: hashlib.blake2b(digest_size=5)).hexdigest())
print(hashlib.file_digest(io.BytesIO(data), hashlib.blake2s).hexdigest())
print(hashlib.file_digest(io.BytesIO(data), hashlib.shake_128).hexdigest(8))
view = memoryview(data)[3:700]
h = hashlib.md5()
h.update(view)
shake = hashlib.shake_128()
try:
    shake.update(view[::2])
except BufferError as error:
    print(error)
print(h.hexdigest(), shake.hexdigest(4))
