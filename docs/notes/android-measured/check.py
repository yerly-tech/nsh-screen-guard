import argparse
import struct
import zlib
from pathlib import Path


def pixels(path):
    data = Path(path).read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    chunks = []
    offset = 8
    while offset < len(data):
        length = struct.unpack_from(">I", data, offset)[0]
        kind = data[offset + 4 : offset + 8]
        body = data[offset + 8 : offset + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", body)
            assert depth == 8 and color in (2, 6) and interlace == 0
        elif kind == b"IDAT":
            chunks.append(body)
        offset += length + 12
    bpp = 3 if color == 2 else 4
    stride = width * bpp
    raw = zlib.decompress(b"".join(chunks))
    rows = []
    previous = bytearray(stride)
    for y in range(height):
        start = y * (stride + 1)
        filter_type = raw[start]
        row = bytearray(raw[start + 1 : start + 1 + stride])
        for x in range(stride):
            left = row[x - bpp] if x >= bpp else 0
            up = previous[x]
            upper_left = previous[x - bpp] if x >= bpp else 0
            if filter_type == 1:
                row[x] = (row[x] + left) & 255
            elif filter_type == 2:
                row[x] = (row[x] + up) & 255
            elif filter_type == 3:
                row[x] = (row[x] + (left + up) // 2) & 255
            elif filter_type == 4:
                estimate = left + up - upper_left
                distances = abs(estimate - left), abs(estimate - up), abs(estimate - upper_left)
                row[x] = (row[x] + (left, up, upper_left)[distances.index(min(distances))]) & 255
            else:
                assert filter_type == 0
        rows.append(row)
        previous = row
    return width, height, bpp, rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("path")
    parser.add_argument("--crop", help="x,y,width,height")
    args = parser.parse_args()
    width, height, bpp, rows = pixels(args.path)
    x, y, crop_width, crop_height = (0, 0, width, height)
    if args.crop:
        x, y, crop_width, crop_height = map(int, args.crop.split(","))
    colors = {
        tuple(rows[py][px * bpp : px * bpp + 3])
        for py in range(y, y + crop_height)
        for px in range(x, x + crop_width)
    }
    print(
        f"{args.path}: image={width}x{height}; crop={x},{y},{crop_width},{crop_height}; "
        f"pixels={crop_width * crop_height}; unique_rgb={len(colors)}; "
        f"all_black={colors == {(0, 0, 0)}}; all_same={len(colors) == 1}"
    )


if __name__ == "__main__":
    main()
