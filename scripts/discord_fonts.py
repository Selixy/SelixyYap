"""Discord's own typefaces, fetched by `fetch-logos` and unpacked for the window."""
import ctypes
import ctypes.util

FACES = {
    "ginto-nord-bold-italic": "404896f5b47121de.woff2",
}
FINAL_SIZE = "_ZN5woff221ComputeWOFF2FinalSizeEPKhm"
CONVERT = "_ZN5woff217ConvertWOFF2ToTTFEPhmPKhm"


def unpacked(packed):
    found = ctypes.util.find_library("woff2dec") or "libwoff2dec.so.1.0.2"
    library = ctypes.CDLL(found)
    final_size = getattr(library, FINAL_SIZE)
    final_size.restype = ctypes.c_size_t
    final_size.argtypes = [ctypes.c_char_p, ctypes.c_size_t]
    convert = getattr(library, CONVERT)
    convert.restype = ctypes.c_bool
    convert.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_char_p, ctypes.c_size_t]
    size = final_size(packed, len(packed))
    face = ctypes.create_string_buffer(size)
    if not convert(face, size, packed, len(packed)):
        raise SystemExit("woff2: the typeface did not unpack")
    return face.raw


def fetch_fonts(folder, fetch, base):
    for name, asset in FACES.items():
        target = folder / f"{name}.otf"
        try:
            face = unpacked(fetch(f"{base}/{asset}"))
        except OSError as error:
            print(f"{target}: skipped, libwoff2dec is missing ({error})")
            continue
        folder.mkdir(parents=True, exist_ok=True)
        target.write_bytes(face)
        print(target)
