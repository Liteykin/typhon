"""Data that `xz` has packed, whole, cut and damaged: it ends with an error or with other bytes, but always ends."""
import base64
import hashlib
import lzma
import random

PACKED = {
    "CRC64": (
        "/Td6WFoAAATm1rRGAgAhARYAAAB0L+Wj4AD+AFNdADJoFbVXNlOTpDIc/n69JQb5Rh63XuTReF1EML9JUcJ4MgUxSBfYTP7qCbVD"
        "LX62ZLZqY6mXccHY0bVdiHHiWkSwD7tykkFp8PzddagcipTFfT5gAABZGV77RV8lwAABb/8BAAAAu8kvSLHEZ/sCAAAAAARZWg=="
    ),
    "NONE": (
        "/Td6WFoAAAD/EtlBAgAhARYAAAB0L+Wj4AD+AFNdADJoFbVXNlOTpDIc/n69JQb5Rh63XuTReF1EML9JUcJ4MgUxSBfYTP7qCbVD"
        "LX62ZLZqY6mXccHY0bVdiHHiWkSwD7tykkFp8PzddagcipTFfT5gAAAAAWf/AQAAANZLfKSoAAr8AgAAAAAAWVo="
    ),
    "SHA256": (
        "/Td6WFoAAArh+wyhAgAhARYAAAB0L+Wj4AD+AFNdADJoFbVXNlOTpDIc/n69JQb5Rh63XuTReF1EML9JUcJ4MgUxSBfYTP7qCbVD"
        "LX62ZLZqY6mXccHY0bVdiHHiWkSwD7tykkFp8PzddagcipTFfT5gAABMzHahtea5xUhl5digcG2kVl7s4kqq/xUwNF3K6aI6zwAB"
        "hwH/AQAAy7VHIrbp3xwCAAAAAApZWg=="
    ),
    "ALONE": (
        "XQAAgAD//////////wAyaBW1VzZTk6QyHP5+vSUG+UYet17k0XhdRDC/SVHCeDIFMUgX2Ez+6gm1Qy1+tmS2amOpl3HB2NG1XYhx"
        "4lpEsA+7cpJBafD83XWoHIqUyFvtR3/+MWYg"
    ),
    "DELTA": (
        "/Td6WFoAAAFpIt42AgEDAQIhARby6M1E4AD+AH9dADJn/LQAGwzuqssGqQrUA6IKtRBA+uVk6tC1oiwHSKaiYaiuE3ZJ63KmuUnK"
        "XYS8K8q4RrHM6qWHtLLNERjf30MFIebzbLyPMWl4v/1/VyVeW55rNRWzFelCvCzp4cO1qsbEnRfHbdntuq5r42qzoYBw1Vi89mJG"
        "wm+zUY9aFAAAABLP6SwAAZcB/wEAAFC3kSE+MA2LAgAAAAABWVo="
    ),
}

random.seed(5)
for kind, text in PACKED.items():
    packed = base64.b64decode(text)
    data = lzma.decompress(packed)
    print(kind, len(packed), len(data), hashlib.sha256(data).hexdigest()[:16])
    found: list[str] = []
    for at in range(len(packed)):
        damaged = bytearray(packed)
        damaged[at] ^= 1 << random.randrange(8)
        reader = lzma.LZMADecompressor(memlimit=1 << 27)
        try:
            result = reader.decompress(bytes(damaged), 20000)
            answer = f"{len(result)}{'e' if reader.eof else 'n'}{sum(result) % 1000}"
            if reader.eof and kind not in ("NONE", "ALONE") and result != data:
                print("wrong in spite of its sum", at)
        except lzma.LZMAError as error:
            answer = str(error)[:1]
        # What is wrong between the head and the index isn't noticed by every version of the library.
        if at < 24 or at >= len(packed) - 20:
            found.append(answer)
    print(" ".join(found))
    for size in range(len(packed)):
        reader = lzma.LZMADecompressor()
        part = reader.decompress(packed[:size])
        if not data.startswith(part) or reader.eof:
            print("wrong at", size)
        part += reader.decompress(packed[size:] + b"rest")
        if part != data or reader.unused_data != b"rest":
            print("wrong from", size)
