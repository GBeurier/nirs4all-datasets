"""Transfer notices shared by origin and private service clients."""
from __future__ import annotations

import warnings


class LargeDownloadWarning(UserWarning):
    """The known volume of the requested originals reaches one GiB."""


def check_volume(size: int, limit: int | None = None) -> None:
    if limit is not None and size > limit:
        raise ValueError(f"Download of {size} bytes exceeds max_total_bytes={limit}")
    if size >= 2**30:
        warnings.warn(f"Large download ({size / 2**30:.2f} GiB). Allow extra space for preparation or set max_total_bytes.", LargeDownloadWarning, stacklevel=3)
