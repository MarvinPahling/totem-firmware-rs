#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""Convert an ARM ELF32 firmware image to UF2 (stdlib only).

Usage: elf2uf2.py <input.elf> <output.uf2> [--family 0xADA52840]
"""

import argparse
import struct
import sys

UF2_MAGIC_START0 = 0x0A324655
UF2_MAGIC_START1 = 0x9E5D5157
UF2_MAGIC_END = 0x0AB16F30
UF2_FLAG_FAMILY_ID = 0x00002000
PAYLOAD = 256
PT_LOAD = 1
SHT_NOBITS = 8
SHF_ALLOC = 0x2


def load_segments(path: str) -> list[tuple[int, bytes]]:
    """Return (load address, bytes) for every allocated section with file contents.

    Sections are used instead of raw PT_LOAD segments because the linker may emit a
    segment that only holds the ELF/program headers, which must not be flashed.
    """
    with open(path, "rb") as f:
        data = f.read()
    if data[:4] != b"\x7fELF" or data[4] != 1 or data[5] != 1:
        sys.exit(f"{path}: not a little-endian ELF32 file")
    e_phoff, e_shoff = struct.unpack_from("<II", data, 0x1C)
    e_phentsize, e_phnum, e_shentsize, e_shnum = struct.unpack_from("<HHHH", data, 0x2A)

    loads = []
    for i in range(e_phnum):
        p_type, p_offset, _vaddr, p_paddr, p_filesz, *_ = struct.unpack_from("<8I", data, e_phoff + i * e_phentsize)
        if p_type == PT_LOAD and p_filesz > 0:
            loads.append((p_offset, p_filesz, p_paddr))

    segs = []
    for i in range(e_shnum):
        _name, sh_type, sh_flags, _addr, sh_offset, sh_size, *_ = struct.unpack_from(
            "<10I", data, e_shoff + i * e_shentsize
        )
        if sh_type == SHT_NOBITS or not sh_flags & SHF_ALLOC or sh_size == 0:
            continue
        for p_offset, p_filesz, p_paddr in loads:
            if p_offset <= sh_offset and sh_offset + sh_size <= p_offset + p_filesz:
                segs.append((p_paddr + sh_offset - p_offset, data[sh_offset : sh_offset + sh_size]))
                break
    return sorted(segs)


def to_uf2(segs: list[tuple[int, bytes]], family: int) -> bytes:
    # Flatten into 256-byte aligned pages, padding gaps inside a page with 0xFF.
    pages: dict[int, bytearray] = {}
    for addr, blob in segs:
        for i, b in enumerate(blob):
            a = addr + i
            page = pages.setdefault(a & ~(PAYLOAD - 1), bytearray(b"\xff" * PAYLOAD))
            page[a & (PAYLOAD - 1)] = b
    addrs = sorted(pages)
    out = bytearray()
    for n, a in enumerate(addrs):
        header = struct.pack(
            "<8I", UF2_MAGIC_START0, UF2_MAGIC_START1, UF2_FLAG_FAMILY_ID, a, PAYLOAD, n, len(addrs), family
        )
        block = header + bytes(pages[a])
        block += b"\x00" * (512 - 4 - len(block)) + struct.pack("<I", UF2_MAGIC_END)
        out += block
    return bytes(out)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("elf")
    ap.add_argument("uf2")
    ap.add_argument("--family", type=lambda s: int(s, 0), default=0xADA52840)
    args = ap.parse_args()
    segs = load_segments(args.elf)
    if not segs:
        sys.exit("no loadable segments")
    uf2 = to_uf2(segs, args.family)
    with open(args.uf2, "wb") as f:
        f.write(uf2)
    lo = segs[0][0]
    hi = max(a + len(b) for a, b in segs)
    print(f"{args.uf2}: {len(uf2) // 512} blocks, 0x{lo:08x}..0x{hi:08x}, family 0x{args.family:08x}")


if __name__ == "__main__":
    main()
