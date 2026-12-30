"""Parameters that Python has, and that aren't there yet."""
import argparse
import base64
import configparser
import csv
import io
import os
import pathlib

argparse.ArgumentParser(prefix_chars="+")
base64.b64encode(b"text", wrapcol=76)
configparser.ConfigParser(allow_unnamed_section=True)
csv.DictReader(io.StringIO("a,b"), restkey="more")
os.mkdir("folder", dir_fd=3)
for place in pathlib.Path("folder").walk(on_error=None):
    print(place)
