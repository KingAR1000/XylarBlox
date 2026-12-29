import ctypes
import sys
from pathlib import Path


gtk = ctypes.CDLL(Path(sys.argv[1]) / "usr/lib/libgtk-4.so.1")
gtk.gtk_check_version.restype = ctypes.c_char_p
if gtk.gtk_check_version(4, 24, 2):
    version = (gtk.gtk_get_major_version(), gtk.gtk_get_minor_version(), gtk.gtk_get_micro_version())
    raise SystemExit(
        f"AppImage contains GTK {'.'.join(map(str, version))}. "
        "Switching video themes on Wayland requires GTK 4.24.2 or newer."
    )
