"""Quoted-printable and uuencoded bytes, and the module that is made of them."""

import binascii
import io
import quopri

for d in (b"a b \n", b"a \r\nb\t\r\n", b".\n", b".a", b"=_ x", b"\xff"*30, b"x"*80, b"x"*75+b"\n", b"x"*76+b"\n", b"x"*76, b"a\rb", b"a\nb\r\n", b" ", b"a\t", b"\0"):
    print(d[:12], len(d), binascii.b2a_qp(d), binascii.b2a_qp(d, quotetabs=True, istext=False, header=True))
for d in (b"=", b"=4", b"=41", b"=4G", b"==41", b"a=\nb", b"a=\r\nb", b"a= \nb", b"a_b", b"=\rxx\ny", b"a \n"):
    print(d, binascii.a2b_qp(d), binascii.a2b_qp(d, header=True))
for d in (b"", b"abc", b"x"*45, b"\0\0\0"): print(binascii.b2a_uu(d), binascii.b2a_uu(d, backtick=True), binascii.a2b_uu(binascii.b2a_uu(d)))
for d in (b"x"*46,):
    try: binascii.b2a_uu(d)
    except Exception as e: print(type(e).__name__, e)
for d in (b"", b" ", b"#86)C\n", b"#86)Cxx\n", b"#8\n", b"\x01abc", b"#86)C  \n", "#86)C", b"!\xff"):
    try: print(d, binascii.a2b_uu(d))
    except Exception as e: print(d, type(e).__name__, e)
print(binascii.crc_hqx(b"123456789", 0), binascii.crc_hqx(b"a", 0xffff), binascii.crc_hqx(b"a", 0x12345))
text = "Grüße = 1_2 \t\n.\nend ".encode()
print(quopri.encodestring(text), quopri.decodestring(quopri.encodestring(text, quotetabs=True)) == text)
print(quopri.encodestring(b"a b_c", header=True), quopri.decodestring("a_b=3D", header=True))
source, coded, back = io.BytesIO(text * 3), io.BytesIO(), io.BytesIO()
quopri.encode(source, coded, quotetabs=False)
coded.seek(0)
quopri.decode(coded, back)
print(coded.getvalue(), back.getvalue() == text * 3)
