"""Minimal PNG decoder + pixel-diff for screenshot baselines (stdlib only)."""
import struct
import zlib


class PngError(RuntimeError):
    pass


def _paeth(a, b, c):
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def decode_png(data):
    if not data.startswith(b"\x89PNG\r\n\x1a\n"):
        raise PngError("not a PNG")
    pos = 8
    width = height = bit_depth = color_type = None
    idat = bytearray()
    while pos < len(data):
        if pos + 8 > len(data):
            raise PngError("truncated chunk header")
        length, ctype = struct.unpack(">I4s", data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            width, height, bit_depth, color_type, comp, filt, interlace = struct.unpack(">IIBBBBB", chunk)
            if bit_depth != 8 or interlace != 0 or comp != 0 or filt != 0:
                raise PngError(f"unsupported PNG format depth={bit_depth} interlace={interlace}")
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break
    if width is None:
        raise PngError("missing IHDR")
    if color_type == 2:
        bpp = 3
    elif color_type == 6:
        bpp = 4
    else:
        raise PngError(f"unsupported PNG color type {color_type}")
    raw = zlib.decompress(bytes(idat))
    stride = width * bpp
    rows = []
    prev = bytearray(stride)
    off = 0
    for _ in range(height):
        ftype = raw[off]
        off += 1
        line = bytearray(raw[off:off + stride])
        off += stride
        if ftype == 1:
            for i in range(bpp, stride):
                line[i] = (line[i] + line[i - bpp]) & 0xFF
        elif ftype == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif ftype == 3:
            for i in range(stride):
                left = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + ((left + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:
            for i in range(stride):
                left = line[i - bpp] if i >= bpp else 0
                up = prev[i]
                upleft = prev[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + _paeth(left, up, upleft)) & 0xFF
        elif ftype != 0:
            raise PngError(f"unsupported PNG filter {ftype}")
        rows.append(bytes(line))
        prev = line
    return width, height, bpp, b"".join(rows)


def diff_png(path_a, path_b):
    with open(path_a, "rb") as handle:
        data_a = handle.read()
    with open(path_b, "rb") as handle:
        data_b = handle.read()
    if data_a == data_b:
        w, h, bpp, _ = decode_png(data_a)
        return {"width": w, "height": h, "channels": bpp, "changed_pixels": 0, "max_channel_delta": 0}
    wa, ha, bpa, pix_a = decode_png(data_a)
    wb, hb, bpb, pix_b = decode_png(data_b)
    if (wa, ha, bpa) != (wb, hb, bpb):
        raise PngError(f"dimension/channel mismatch: {(wa, ha, bpa)} vs {(wb, hb, bpb)}")
    changed = 0
    max_delta = 0
    for i in range(0, len(pix_a), bpa):
        pa = pix_a[i:i + bpa]
        pb = pix_b[i:i + bpa]
        if pa != pb:
            changed += 1
            delta = max(abs(x - y) for x, y in zip(pa, pb))
            if delta > max_delta:
                max_delta = delta
    return {"width": wa, "height": ha, "channels": bpa, "changed_pixels": changed, "max_channel_delta": max_delta}
