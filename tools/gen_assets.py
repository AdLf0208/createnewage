#!/usr/bin/env python3
"""Regenerate every Create New Age asset from code constants — no jar reads.

Run:  python3 tools/gen_assets.py          # write assets/ + icon.png
      python3 tools/gen_assets.py --check  # exit 1 if files differ from generated

The upstream is BSD-3-Clause, which permits carrying its assets with notice;
this port regenerates every texture/model/lang anyway (0 jar-derived bytes),
so the provenance proof compares generated PNGs against the jar's textures.
"""
import json
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets" / "createnewage"


def png_rgba(width, height, pixels):
    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    raw = b"".join(b"\x00" + b"".join(struct.pack("4B", *px) for px in row) for row in pixels)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")


COPPER = (181, 107, 70, 255)
COPPER_DARK = (140, 78, 48, 255)
COPPER_LIGHT = (210, 140, 95, 255)
WIRE_SHINE = (232, 170, 120, 255)
MAGNET_BASE = (92, 92, 100, 255)
MAGNET_DARK = (58, 58, 64, 255)
MAGNET_RED = (176, 42, 38, 255)
MAGNET_RED_LIGHT = (222, 74, 60, 255)


def blank(color):
    return [[color] * 16 for _ in range(16)]


def wire_block_face():
    px = blank(COPPER)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = COPPER_DARK
            elif y % 4 == 0 and 2 <= x <= 13:
                px[y][x] = COPPER_LIGHT
            elif x in (3, 12) and 2 <= y <= 13:
                px[y][x] = COPPER_DARK
    return px


def wire_item():
    px = blank((0, 0, 0, 0))
    for y in range(16):
        for x in range(16):
            if 3 <= y - x <= 5 and 2 <= x <= 13:
                px[y][x] = COPPER if (x + y) % 3 else COPPER_DARK
            if y - x == 3 and 2 <= x <= 13:
                px[y][x] = WIRE_SHINE
    return px


def magnet_face():
    px = blank(MAGNET_BASE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = MAGNET_DARK
            elif 4 <= y <= 11 and x in (4, 5, 10, 11):
                px[y][x] = MAGNET_RED
            elif y in (10, 11) and 4 <= x <= 11:
                px[y][x] = MAGNET_RED_LIGHT
            elif 5 <= y <= 8 and 6 <= x <= 9:
                px[y][x] = MAGNET_DARK
    return px


def icon_pixels(size=64):
    px = [[(0, 0, 0, 0)] * size for _ in range(size)]
    for y in range(size):
        for x in range(size):
            edge = x < 4 or y < 4 or x >= size - 4 or y >= size - 4
            band = y % 16 < 3 and 8 <= x < size - 8
            if band:
                px[y][x] = COPPER_LIGHT
            elif edge:
                px[y][x] = COPPER_DARK
            else:
                px[y][x] = COPPER
    return px


def all_faces(tex):
    return {k: {"texture": tex} for k in ("down", "up", "north", "south", "west", "east")}


def generated_files():
    files = {}

    def put(rel, data):
        files[rel] = data if isinstance(data, bytes) else (json.dumps(data, indent=2) + "\n").encode()

    put("textures/block/copper_wire_block.png", png_rgba(16, 16, wire_block_face()))
    put("textures/item/copper_wire.png", png_rgba(16, 16, wire_item()))
    put("textures/block/redstone_magnet.png", png_rgba(16, 16, magnet_face()))

    put("models/block/copper_wire_block.json", {
        "textures": {"all": "createnewage:block/copper_wire_block"},
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": all_faces("all")}],
    })
    put("models/block/redstone_magnet.json", {
        "textures": {"all": "createnewage:block/redstone_magnet"},
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": all_faces("all")}],
    })
    put("models/item/copper_wire.json", {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": "createnewage:item/copper_wire"},
    })
    put("blockstates/copper_wire_block.json", {
        "variants": {"": {"model": "createnewage:block/copper_wire_block"}}
    })
    put("blockstates/redstone_magnet.json", {
        "variants": {"": {"model": "createnewage:block/redstone_magnet"}}
    })
    put("items/copper_wire_block.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/copper_wire_block"}
    })
    put("items/redstone_magnet.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/redstone_magnet"}
    })
    put("items/copper_wire.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:item/copper_wire"}
    })
    put("lang/en_us.json", {
        "block.createnewage.copper_wire_block": "Copper Wire Block",
        "block.createnewage.redstone_magnet": "Redstone Magnet",
        "item.createnewage.copper_wire": "Copper Wire",
        "itemGroup.createnewage.main": "Create New Age",
    })
    return files


def main():
    check = "--check" in sys.argv[1:]
    files = generated_files()
    files["../icon.png"] = png_rgba(64, 64, icon_pixels())

    bad = []
    for rel, data in sorted(files.items()):
        if rel == "../icon.png":
            path = ROOT / "icon.png"
        else:
            path = ASSETS / rel
        if check:
            if not path.exists() or path.read_bytes() != data:
                bad.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            print(f"wrote {path.relative_to(ROOT)} ({len(data)} B)")

    if check:
        if bad:
            print("STALE (regenerate with tools/gen_assets.py):")
            for path in bad:
                print(f"  {path}")
            return 1
        print(f"assets up to date ({len(files)} files, all generated by this script)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
