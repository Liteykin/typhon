"""What `shutil` can't do yet, and what a program can do instead."""
import shutil


def pack(base_name: str, base_dir: str) -> str:
    return base_name


shutil.register_archive_format("mine", pack)
raise shutil.ExecError("old")
