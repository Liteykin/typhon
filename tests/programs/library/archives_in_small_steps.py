"""Small functions and numbers of modules for archives, copies and pickles."""
import copy
import copyreg
import gzip
import tarfile
import zipfile
from tarfile import calc_chksums, itn, nti, nts, stn

print(tarfile.AREGTYPE, tarfile.BLOCKSIZE, tarfile.CONTTYPE, tarfile.GNUTYPE_LONGLINK, tarfile.GNUTYPE_LONGNAME,
      tarfile.GNUTYPE_SPARSE, tarfile.GNU_MAGIC, tarfile.GNU_TYPES, tarfile.LENGTH_LINK, tarfile.LENGTH_NAME,
      tarfile.LENGTH_PREFIX, tarfile.NUL, tarfile.PAX_FIELDS, sorted(tarfile.PAX_NAME_FIELDS), tarfile.POSIX_MAGIC,
      tarfile.RECORDSIZE, tarfile.REGULAR_TYPES, tarfile.SOLARIS_XHDTYPE, tarfile.SUPPORTED_TYPES, tarfile.XGLTYPE,
      tarfile.XHDTYPE)
print(zipfile.sizeCentralDir, zipfile.sizeEndCentDir, zipfile.sizeEndCentDir64, zipfile.sizeEndCentDir64Locator,
      zipfile.sizeFileHeader, zipfile.stringCentralDir, zipfile.stringEndArchive, zipfile.stringEndArchive64,
      zipfile.stringEndArchive64Locator, zipfile.stringFileHeader, zipfile.structCentralDir, zipfile.structEndArchive,
      zipfile.structEndArchive64, zipfile.structEndArchive64Locator, zipfile.structFileHeader)
print(gzip.FTEXT | gzip.FHCRC | gzip.FEXTRA | gzip.FNAME, gzip.FCOMMENT, gzip.READ, gzip.WRITE, gzip.READ_BUFFER_SIZE)

print(stn("äb", 6, "utf-8", "strict"), stn("long name", 4, "ascii", "strict"), nts(b"ab\0c", "ascii", "strict"),
      nts(b"abc", "ascii", "strict"))
for number in (0, 7, 8**7 - 1, 8**7, 2**40, -1, -5, -(256**7), 256**7 - 1):
    data = itn(number, 8, tarfile.GNU_FORMAT)
    print(data, nti(bytes(data)))
print(itn(5), itn(5, 12), nti(b"  17 \0x"), nti(b"\0"))
for attempt in (lambda: itn(8**7), lambda: itn(-1), lambda: itn(256**7, 8, tarfile.GNU_FORMAT),
                lambda: stn(None, 3, "ascii", "strict")):
    try:
        print(attempt())
    except ValueError as error:
        print(type(error).__name__, error)
for kind in (tarfile.EmptyHeaderError, tarfile.EOFHeaderError, tarfile.TruncatedHeaderError,
             tarfile.SubsequentHeaderError):
    print(kind.__name__, issubclass(kind, tarfile.HeaderError), kind("x"))
try:
    nti(b"zz\0")
except tarfile.InvalidHeaderError as error:
    print(type(error).__name__, error)
print(calc_chksums(bytes(range(256)) * 2), calc_chksums(b"\xff" * 512), calc_chksums(bytes(512)))

copyreg.clear_extension_cache()
try:
    copyreg.remove_extension("a", "b", 1)
except ValueError as error:
    print(error)
try:
    raise copy.Error("un(deep)copyable")
except copy.error as error:
    print(type(error).__name__, error, copy.Error is copy.error)
