"""Base16 to Base85 with random data and options, also data that is wrong."""

import base64
import binascii

state = 7


def pick(count: int) -> int:
    global state
    state = (state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
    return (state >> 33) % count


def some(letters: bytes, most: int) -> bytes:
    return bytes([letters[pick(len(letters))] for _ in range(pick(most))])


for number in range(2500):
    data = some(b"\0\0\0\0    abc\xff\xfe\x80xyz" if pick(2) else bytes(range(256)), 40)
    wrap, pad, flag, other = pick(30) if pick(2) else 0, pick(2) == 1, pick(2) == 1, pick(2) == 1
    print(binascii.b2a_base64(data, padded=pad, wrapcol=wrap, newline=flag))
    print(binascii.b2a_base32(data, padded=pad, wrapcol=wrap), base64.b32hexencode(data, padded=pad))
    print(binascii.b2a_base85(data, pad=pad, wrapcol=wrap), base64.z85encode(data, pad, wrapcol=wrap))
    print(binascii.b2a_ascii85(data, foldspaces=flag, pad=pad, adobe=other, wrapcol=wrap))
    print(base64.b16encode(data, wrapcol=wrap), base64.encodebytes(data * 5),
          base64.urlsafe_b64encode(data, padded=pad))
    print(binascii.crc32(data, wrap), binascii.crc_hqx(data, wrap))
    kind = pick(9)
    ignored = (b"", b" ", b"= ", b"\n =z")[pick(4)]
    canonical, strict = pick(3) == 0, pick(2) == 1
    alphabet = [
        b"ABCZz09+/", b"ABCZz09-_+/", b"AEIM27QY", b"08GOV4", b"!!!abcstuzy", b"0Az~|", b"0aZ#$", b"09afAF", b"AQgw"
    ][kind]
    text = some(alphabet, 14)
    text += (b"", b"", b"=", b"==", b"===", b"====", b"======", b" ", b"=A", b" =")[pick(10)]
    if pick(4) == 0:
        text += some(alphabet, 9)
    if pick(4) == 0:
        cut = pick(len(text) + 1)
        text = text[:cut] + (b" ", b"\n", b"=", b"~", b"\x80", b".")[pick(6)] + text[cut:]
    if kind == 4 and pick(2):
        text = (b"<~" if pick(2) else b"") + text + b"~>"
    try:
        match kind:
            case 0 | 8:
                if pick(2):
                    result = binascii.a2b_base64(text, strict_mode=strict, padded=pad, canonical=canonical)
                else:
                    result = binascii.a2b_base64(text, padded=pad, canonical=canonical, ignorechars=ignored)
            case 1:
                if pick(2):
                    result = base64.b64decode(text, b"-_", padded=pad, ignorechars=ignored, canonical=canonical)
                else:
                    result = base64.b64decode(text.replace(b"+", b"").replace(b"/", b""), b"-_", strict)
            case 2:
                result = base64.b32decode(text, flag, padded=pad, ignorechars=ignored, canonical=canonical)
            case 3:
                result = base64.b32hexdecode(text.lower(), flag, padded=pad, ignorechars=ignored, canonical=canonical)
            case 4:
                result = base64.a85decode(text, foldspaces=flag, adobe=other, ignorechars=ignored, canonical=canonical)
            case 5:
                result = base64.b85decode(text, ignorechars=ignored, canonical=canonical)
            case 6:
                result = base64.z85decode(text, ignorechars=ignored, canonical=canonical)
            case _:
                result = base64.b16decode(text, flag, ignorechars=ignored)
        print(number, kind, text, result)
    except ValueError as error:
        print(number, kind, text, ignored, canonical, strict, pad, type(error).__name__, error)
