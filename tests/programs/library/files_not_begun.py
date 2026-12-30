"""Files of the library whose making fails: nothing of them is left to finish."""

import bz2
import gzip
import io
import sys
import tarfile
import wave
import zipfile

missing = "/nofolder/file" * len(sys.argv)
for number in range(9):
    try:
        if number == 0:
            gzip.GzipFile(missing, "wb")
        elif number == 1:
            gzip.open(missing)
        elif number == 2:
            bz2.BZ2File(missing, "w")
        elif number == 3:
            bz2.BZ2File(missing, "w", compresslevel=10 * len(sys.argv))
        elif number == 4:
            wave.open(missing, "wb")
        elif number == 5:
            zipfile.ZipFile(missing)
        elif number == 6:
            zipfile.ZipFile(io.BytesIO(b"abc"))
        elif number == 7:
            tarfile.open(missing, "w:gz")
        else:
            tarfile.open(fileobj=io.BytesIO(b"abc"), mode="r:")
        print("no exception")
    except (OSError, ValueError, zipfile.BadZipFile, tarfile.TarError) as error:
        print(type(error).__name__, error)
