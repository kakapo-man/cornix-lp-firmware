"""Check flash bounds, block metadata and Cortex-M vectors for Cornix LP UF2s."""

import argparse
import hashlib
import struct
from pathlib import Path

BLOCK_SIZE = 512
PAYLOAD_SIZE = 256
FLASH_START = 0x1000
STORAGE_START = 0xA0000
NRF52840_FAMILY = 0xADA52840


def verify(path):
    data = path.read_bytes()
    if not data or len(data) % BLOCK_SIZE:
        raise ValueError("invalid UF2 file length")

    block_count = len(data) // BLOCK_SIZE
    blocks = {}
    for offset in range(0, len(data), BLOCK_SIZE):
        magic, second_magic, flags, address, size, number, total, family = (
            struct.unpack_from("<8I", data, offset)
        )
        trailer, = struct.unpack_from("<I", data, offset + 508)
        if (magic, second_magic, trailer) != (0x0A324655, 0x9E5D5157, 0x0AB16F30):
            raise ValueError(f"invalid magic in block {number}")
        if (flags, family, size, total) != (0x2000, NRF52840_FAMILY, PAYLOAD_SIZE, block_count):
            raise ValueError(f"invalid metadata in block {number}")
        if number in blocks or address != FLASH_START + size * number or number >= total:
            raise ValueError(f"invalid flash address or duplicate block {number}")
        if address + size > STORAGE_START:
            raise ValueError("UF2 overlaps the settings or bootloader area")
        blocks[number] = data[offset + 32:offset + 32 + size]

    image = b"".join(blocks[number] for number in range(block_count))
    stack, reset = struct.unpack_from("<II", image)
    flash_end = FLASH_START + len(image)
    if not (0x20000000 < stack <= 0x20040000 and stack % 8 == 0):
        raise ValueError(f"invalid initial stack pointer 0x{stack:08x}")
    if not (reset & 1 and FLASH_START + 0x100 <= reset - 1 < flash_end):
        raise ValueError(f"invalid Thumb reset vector 0x{reset:08x}")

    print(f"{path.name}  0x{FLASH_START:05X}..0x{flash_end:05X}  {hashlib.sha256(data).hexdigest()}")
    return image


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("images", nargs="+", type=Path)
    parser.add_argument("--binary", type=Path, help="compare one UF2 with its linked binary")
    args = parser.parse_args()
    if args.binary and len(args.images) != 1:
        parser.error("--binary requires exactly one UF2")
    for path in args.images:
        try:
            image = verify(path)
            if args.binary:
                original = args.binary.read_bytes()
                if len(image) - len(original) not in range(PAYLOAD_SIZE) or original.ljust(len(image), bytes(1)) != image:
                    raise ValueError("UF2 payload differs from the linked binary")
        except (OSError, ValueError) as error:
            parser.exit(1, f"{path}: {error}\n")


if __name__ == "__main__":
    main()
