"""Data that `zstd` has packed, whole, cut and damaged: it ends with an error or with other bytes, but always ends."""
import base64
import hashlib
import random
from compression import zstd

PACKED = {
    "LEVEL 19": (
        "KLUv/WQCAk0HADKGEhGwPbCtFLKIDq0pJTtJUpOpCKtjvxj9+ZlXx37TxzNyT11+O5kiFwUD27qO/hIrs3jf7JvlJS72zXb5XdId2DfrurzvYw"
        "qepZVTWqhxi5J6LXMghCDEcA8gAk0sMDUsY9fMNXPXkLciGxmgZU/9B0GJRuoTyWOKxtfTwu7RnfZ6sznTDzqKc/miGF0ZBSbebkGAdrUw2Ur4"
        "mKcMPxqg9nxxrwf8JxWCQoIyVqwUVwUN2PQVxaoh/T+0fpsYSagTnTBLmpsHZ+Cql/CW4TG03okwwewf2ASIojrqYnBusBjgD+9fRE0VBVRRCA"
        "=="
    ),
    "LEVEL 1": (
        "KLUv/WACApUIAOLJGxigJc0BjRqx3OR/WrvtF9kr9+f//1f/swbn1KWewUhwWyZdJmqZ3Fo8Dn/4G36ZFA8jCjv8Mlkm59Ql2/pcJreBbYrHmc"
        "ShA4AsDBSd8uGTMUIe67PPWonCTItHnz18z2Ak6LPo8G4SIBQCShRmAleo0Q7lJPvsGSBCpJBaDxA6y2iMDcnVK7fZWR9AG15a/rMLRcQ75gBs"
        "hpHSh33ANFLYViH5TmjZJM5BI1cw9i3XEpb76gvQp7/ZAjJ1ejxMaMErw/N05kNqZwnreOMCVyyAjNZbylC1aaEr7EeAVjQMTlJ/QKPdmFw6h2"
        "XJAXKf84yvNYMASyHlJ1UoD5Vapy/QCupdIIOVJxeetsT+VQE="
    ),
    "BLOCKS": (
        "KLUv/QRYzAQAokYUFqC1OU3dOgn5n7tle1m70j7//7/6nzV2Lptlgw45ZT0um1thJ+HhEk/SAoDHoOkQ37lKMxBZjz3WqiyWJTz02DsvSpyEHp"
        "vu3FUC4whUWSwDGwCvAVIMMNgBaBvgZnmSGMAJeWwGJH9BHqUcc2HTwPgYDHHACgNYDwzRqGQYCJGNhx18RUGUwINPWwZ2w/NgwBEkdhUUPAUA"
        "6HRoZWFkb2dmb3hhdHRoZXRoZWF0Zm94Zm94YXR6OCAgAkIMcvYBhMN10QnY4wBJg/Ur1HgmUgWOCzQHaF3wjAvPAEQGSO4APAEMkG7AjAH+QK"
        "Mu0NrB3gyYebLP0GCAwwwV9rEsAbkAtcHKEASGwCOChQLQuCdMbpgF3ghMGuA5A+KApwfoA/DLxgs/oDu+B4AIAVIFZAZUITA/wOUF+RYA8FEQ"
        "GQhlAAAAAgD0Gu1UaDLjAAG/qOxq"
    ),
    "PLAIN": (
        "KLUv/WC4C1UIABQQAAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8gISIjJCUmJygpKissLS4vMDEyMzQ1Njc4OTo7PD0+P0BBQkNERU"
        "ZHSElKS0xNTk9QUVJTVFVWV1hZWltcXV5fYGFiY2RlZmdoaWprbG1ub3BxcnN0dXZ3eHl6e3x9fn+AgYKDhIWGh4iJiouMjY6PkJGSk5SVlpeY"
        "mZqbnJ2en6ChoqOkpaanqKmqq6ytrq+wsbKztLW2t7i5uru8vb6/wMHCw8TFxsfIycrLzM3Oz9DR0tPU1dbX2Nna29zd3t/g4eLj5OXm5+jp6u"
        "vs7e7v8PHy8/T19vf4+fr7/P3+/2EBAAG088EU"
    ),
}

random.seed(5)
for kind, text in PACKED.items():
    packed = base64.b64decode(text)
    data = zstd.decompress(packed)
    print(kind, len(packed), len(data), hashlib.sha256(data).hexdigest()[:16])
    found: list[str] = []
    has_sum = packed[4] & 4 != 0
    for at in range(len(packed)):
        damaged = bytearray(packed)
        damaged[at] ^= 1 << random.randrange(8)
        reader = zstd.ZstdDecompressor(options={zstd.DecompressionParameter.window_log_max: 23})
        try:
            result = reader.decompress(bytes(damaged), 20000)
            answer = f"{len(result)}{'e' if reader.eof else 'n'}{sum(result) % 1000}"
            if has_sum and reader.eof and result != data:
                print("wrong in spite of its sum", at)
        except zstd.ZstdError:
            answer = "-"
        # What is wrong between the head and the sum isn't noticed by every version of the library.
        if at < 9 or has_sum and at >= len(packed) - 4:
            found.append(answer)
    print(" ".join(found))
    for size in range(len(packed)):
        reader = zstd.ZstdDecompressor()
        part = reader.decompress(packed[:size])
        if not data.startswith(part) or reader.eof:
            print("wrong at", size)
        part += reader.decompress(packed[size:] + b"rest")
        if part != data or reader.unused_data != b"rest":
            print("wrong from", size)
