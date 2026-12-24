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
CONNECTOR_BASE = (170, 100, 62, 255)
CONNECTOR_DARK = (96, 56, 34, 255)
CONNECTOR_SOCKET = (44, 44, 50, 255)
CONNECTOR_PIN = (228, 178, 118, 255)
CONNECTOR_PULL = (196, 48, 40, 255)
CARBON = (38, 38, 42, 255)
CARBON_LIGHT = (72, 72, 78, 255)
CARBON_SPARK = (226, 150, 90, 255)
CASING_BASE = (128, 124, 120, 255)
CASING_DARK = (86, 82, 78, 255)
CASING_COIL = (196, 132, 60, 255)
CASING_GLOW = (244, 232, 160, 255)
MAGNETITE_BASE = (74, 72, 80, 255)
MAGNETITE_DARK = (48, 46, 52, 255)
MAGNETITE_LIGHT = (116, 112, 124, 255)
LAYERED_BASE = (96, 96, 104, 255)
LAYERED_DARK = (60, 60, 68, 255)
LAYERED_RED = (176, 42, 38, 255)
LAYERED_RED_LIGHT = (222, 74, 60, 255)
FLUX_BASE = (58, 82, 96, 255)
FLUX_DARK = (36, 52, 64, 255)
FLUX_GLOW = (96, 200, 220, 255)
NETHERITE_BASE = (54, 44, 42, 255)
NETHERITE_DARK = (32, 26, 26, 255)
NETHERITE_HOT = (196, 120, 80, 255)
ORE_STONE = (128, 128, 128, 255)
ORE_STONE_DARK = (104, 104, 104, 255)
THORIUM_GREEN = (86, 196, 118, 255)
THORIUM_GREEN_LIGHT = (150, 232, 170, 255)
MOTOR_BASE = (118, 118, 128, 255)
MOTOR_DARK = (78, 78, 86, 255)
MOTOR_SHAFT = (196, 132, 60, 255)
MOTOR_GLOW = (244, 232, 160, 255)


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


def connector_face(pull):
    px = blank(CONNECTOR_BASE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = CONNECTOR_DARK
            elif x in (3, 12) or y in (3, 12):
                px[y][x] = CONNECTOR_DARK
            elif 6 <= x <= 9 and 6 <= y <= 9:
                px[y][x] = CONNECTOR_SOCKET
            elif 7 <= x <= 8 and 7 <= y <= 8:
                px[y][x] = CONNECTOR_PIN
            elif pull and (x in (1, 14) or y in (1, 14)):
                px[y][x] = CONNECTOR_PULL
    return px


def connector_model(texture):
    return {
        "textures": {"all": texture},
        "elements": [
            {"from": [4, 4, 4], "to": [12, 12, 12], "faces": all_faces("all")},
            {"from": [6, 12, 6], "to": [10, 16, 10], "faces": all_faces("all")},
        ],
    }


def connector_blockstate():
    # The jar's own variant table: one model per mode, rotated by facing.
    rotations = {
        "down": {"x": 180},
        "up": {},
        "north": {"x": 90},
        "south": {"x": 90, "y": 180},
        "east": {"x": 90, "y": 90},
        "west": {"x": 90, "y": 270},
    }
    models = {"inert": "electrical_connector", "pull": "electrical_connector_pull"}
    variants = {}
    for facing, rotation in rotations.items():
        for mode, model in models.items():
            variant = {"model": f"createnewage:block/{model}"}
            variant.update(rotation)
            variants[f"facing={facing},mode={mode}"] = variant
    return {"variants": variants}


def brushes_face():
    px = blank(CARBON)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = CARBON_LIGHT
            elif (x + y) % 4 == 0 and 2 <= x <= 13 and 2 <= y <= 13:
                px[y][x] = CARBON_SPARK
            elif x % 5 == 0 or y % 5 == 0:
                px[y][x] = CARBON_LIGHT
    return px


def energiser_face():
    px = blank(CASING_BASE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = CASING_DARK
            elif x in (3, 12) or y in (3, 12):
                px[y][x] = CASING_DARK
            elif 5 <= x <= 10 and 5 <= y <= 10:
                px[y][x] = CASING_COIL
            elif 7 <= x <= 8 and 7 <= y <= 8:
                px[y][x] = CASING_GLOW
    return px


def magnetite_face():
    px = blank(MAGNETITE_BASE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = MAGNETITE_DARK
            elif (x + y) % 5 == 0:
                px[y][x] = MAGNETITE_LIGHT
            elif x % 5 == 2 and y % 5 == 2:
                px[y][x] = MAGNETITE_DARK
    return px


def layered_magnet_face():
    px = blank(LAYERED_BASE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = LAYERED_DARK
            elif y in (3, 4, 7, 8, 11, 12) and 2 <= x <= 13:
                px[y][x] = LAYERED_RED if y % 2 else LAYERED_RED_LIGHT
            elif x in (5, 10) and 2 <= y <= 13:
                px[y][x] = LAYERED_DARK
    return px


def fluxuated_magnetite_face():
    px = blank(FLUX_BASE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = FLUX_DARK
            elif (x + y) % 6 == 0 or (x - y) % 6 == 0:
                px[y][x] = FLUX_GLOW
            elif x % 5 == 0 and y % 5 == 0:
                px[y][x] = FLUX_DARK
    return px


def netherite_magnet_face():
    px = blank(NETHERITE_BASE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = NETHERITE_DARK
            elif 4 <= x <= 11 and 4 <= y <= 11 and (x in (4, 11) or y in (4, 11)):
                px[y][x] = NETHERITE_HOT
            elif (x * 3 + y * 5) % 11 == 0:
                px[y][x] = NETHERITE_DARK
    return px


def thorium_ore_face():
    px = blank(ORE_STONE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = ORE_STONE_DARK
            elif (x * 7 + y * 11) % 13 == 0:
                px[y][x] = ORE_STONE_DARK
    for x, y in [(3, 4), (4, 3), (4, 5), (5, 4), (10, 3), (11, 4), (10, 5),
                 (9, 4), (7, 9), (8, 10), (7, 11), (6, 10), (12, 11), (13, 12),
                 (12, 13), (11, 12)]:
        px[y][x] = THORIUM_GREEN
    for x, y in [(4, 4), (10, 4), (7, 10), (12, 12)]:
        px[y][x] = THORIUM_GREEN_LIGHT
    return px


def thorium_item():
    px = blank((0, 0, 0, 0))
    for y in range(16):
        for x in range(16):
            if 4 <= y <= 11 and 4 <= x <= 11:
                if x in (4, 11) or y in (4, 11):
                    px[y][x] = THORIUM_GREEN_LIGHT if (x + y) % 3 == 0 else THORIUM_GREEN
                else:
                    px[y][x] = THORIUM_GREEN
    return px


def motor_face():
    px = blank(MOTOR_BASE)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[y][x] = MOTOR_DARK
            elif x in (3, 12) or y in (3, 12):
                px[y][x] = MOTOR_DARK
            elif 6 <= x <= 9 and 6 <= y <= 9:
                px[y][x] = MOTOR_SHAFT
            elif (x in (5, 10) and 5 <= y <= 10) or (y in (5, 10) and 5 <= x <= 10):
                px[y][x] = MOTOR_GLOW
    return px


def motor_model(texture):
    # A body cube around a shaft that runs the block's full height on the
    # facing axis (upstream's Y_AXIS_AABB is 2..14 across, 0..16 along).
    return {
        "textures": {"all": texture},
        "elements": [
            {"from": [2, 2, 2], "to": [14, 14, 14], "faces": all_faces("all")},
            {"from": [6, 0, 6], "to": [10, 16, 10], "faces": all_faces("all")},
        ],
    }


def motor_blockstate():
    # The jar's own variant table: one model, rotated by facing (the same
    # rotation table vanilla's end_rod uses for a Y-axis model).
    rotations = {
        "down": {"x": 180},
        "up": {},
        "north": {"x": 90},
        "south": {"x": 90, "y": 180},
        "east": {"x": 90, "y": 90},
        "west": {"x": 90, "y": 270},
    }
    variants = {}
    for facing, rotation in rotations.items():
        variant = {"model": "createnewage:block/basic_motor"}
        variant.update(rotation)
        variants[f"facing={facing}"] = variant
    return {"variants": variants}

def brushes_blockstate():
    rotations = {
        "down": {"x": 180},
        "up": {},
        "north": {"x": 90},
        "south": {"x": 90, "y": 180},
        "east": {"x": 90, "y": 90},
        "west": {"x": 90, "y": 270},
    }
    variants = {}
    for facing, rotation in rotations.items():
        variant = {"model": "createnewage:block/carbon_brushes"}
        variant.update(rotation)
        variants[f"facing={facing}"] = variant
    return {"variants": variants}


def energiser_blockstate():
    rotations = {"north": {}, "south": {"y": 180}, "east": {"y": 90}, "west": {"y": 270}}
    variants = {}
    for facing, rotation in rotations.items():
        variant = {"model": "createnewage:block/basic_energiser"}
        variant.update(rotation)
        variants[f"facing={facing}"] = variant
    return {"variants": variants}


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
    put(
        "textures/block/electrical_connector.png",
        png_rgba(16, 16, connector_face(False)),
    )
    put(
        "textures/block/electrical_connector_pull.png",
        png_rgba(16, 16, connector_face(True)),
    )
    put("textures/block/carbon_brushes.png", png_rgba(16, 16, brushes_face()))
    put("textures/block/basic_energiser.png", png_rgba(16, 16, energiser_face()))
    put("textures/block/magnetite_block.png", png_rgba(16, 16, magnetite_face()))
    put("textures/block/layered_magnet.png", png_rgba(16, 16, layered_magnet_face()))
    put("textures/block/fluxuated_magnetite.png", png_rgba(16, 16, fluxuated_magnetite_face()))
    put("textures/block/netherite_magnet.png", png_rgba(16, 16, netherite_magnet_face()))
    put("textures/block/thorium_ore.png", png_rgba(16, 16, thorium_ore_face()))
    put("textures/item/thorium.png", png_rgba(16, 16, thorium_item()))
    put("textures/block/basic_motor.png", png_rgba(16, 16, motor_face()))

    put("models/block/copper_wire_block.json", {
        "textures": {"all": "createnewage:block/copper_wire_block"},
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": all_faces("all")}],
    })
    put("models/block/redstone_magnet.json", {
        "textures": {"all": "createnewage:block/redstone_magnet"},
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": all_faces("all")}],
    })
    put(
        "models/block/electrical_connector.json",
        connector_model("createnewage:block/electrical_connector"),
    )
    put(
        "models/block/electrical_connector_pull.json",
        connector_model("createnewage:block/electrical_connector_pull"),
    )
    put("models/block/carbon_brushes.json", {
        "textures": {"all": "createnewage:block/carbon_brushes"},
        "elements": [
            {"from": [1, 0, 1], "to": [15, 2, 15], "faces": all_faces("all")},
            {"from": [1, 14, 1], "to": [15, 16, 15], "faces": all_faces("all")},
            {"from": [0, 0, 0], "to": [16, 16, 2], "faces": all_faces("all")},
            {"from": [0, 0, 14], "to": [16, 16, 16], "faces": all_faces("all")},
            {"from": [6, 2, 6], "to": [10, 14, 10], "faces": all_faces("all")},
        ],
    })
    put("models/block/basic_energiser.json", {
        "textures": {"all": "createnewage:block/basic_energiser"},
        "elements": [
            {"from": [1, 0, 1], "to": [15, 14, 15], "faces": all_faces("all")},
            {"from": [7, 14, 7], "to": [9, 16, 9], "faces": all_faces("all")},
        ],
    })
    put("models/block/magnetite_block.json", {
        "textures": {"all": "createnewage:block/magnetite_block"},
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": all_faces("all")}],
    })
    for magnet in ("layered_magnet", "fluxuated_magnetite", "netherite_magnet"):
        put(f"models/block/{magnet}.json", {
            "textures": {"all": f"createnewage:block/{magnet}"},
            "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": all_faces("all")}],
        })
    put("models/block/thorium_ore.json", {
        "textures": {"all": "createnewage:block/thorium_ore"},
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": all_faces("all")}],
    })
    put(
        "models/block/basic_motor.json",
        motor_model("createnewage:block/basic_motor"),
    )
    put("models/item/copper_wire.json", {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": "createnewage:item/copper_wire"},
    })
    put("models/item/thorium.json", {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": "createnewage:item/thorium"},
    })
    put("blockstates/copper_wire_block.json", {
        "variants": {"": {"model": "createnewage:block/copper_wire_block"}}
    })
    put("blockstates/redstone_magnet.json", {
        "variants": {"": {"model": "createnewage:block/redstone_magnet"}}
    })
    put("blockstates/electrical_connector.json", connector_blockstate())
    put("blockstates/carbon_brushes.json", brushes_blockstate())
    put("blockstates/basic_energiser.json", energiser_blockstate())
    put("blockstates/magnetite_block.json", {
        "variants": {"": {"model": "createnewage:block/magnetite_block"}}
    })
    for magnet in ("layered_magnet", "fluxuated_magnetite", "netherite_magnet"):
        put(f"blockstates/{magnet}.json", {"variants": {"": {"model": f"createnewage:block/{magnet}"}}})
    put("blockstates/thorium_ore.json", {
        "variants": {"": {"model": "createnewage:block/thorium_ore"}}
    })
    put("blockstates/basic_motor.json", motor_blockstate())
    put("items/copper_wire_block.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/copper_wire_block"}
    })
    put("items/redstone_magnet.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/redstone_magnet"}
    })
    put("items/electrical_connector.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/electrical_connector"}
    })
    put("items/carbon_brushes.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/carbon_brushes"}
    })
    put("items/basic_energiser.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/basic_energiser"}
    })
    put("items/copper_wire.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:item/copper_wire"}
    })
    put("items/magnetite_block.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/magnetite_block"}
    })
    for magnet in ("layered_magnet", "fluxuated_magnetite", "netherite_magnet"):
        put(f"items/{magnet}.json", {"model": {"type": "minecraft:model", "model": f"createnewage:block/{magnet}"}})
    put("items/thorium_ore.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/thorium_ore"}
    })
    put("items/thorium.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:item/thorium"}
    })
    put("items/basic_motor.json", {
        "model": {"type": "minecraft:model", "model": "createnewage:block/basic_motor"}
    })
    put("lang/en_us.json", {
        "block.createnewage.copper_wire_block": "Copper Wire Block",
        "block.createnewage.redstone_magnet": "Redstone Magnet",
        "block.createnewage.electrical_connector": "Electrical Connector",
        "block.createnewage.carbon_brushes": "Carbon Brushes",
        "block.createnewage.basic_energiser": "Basic Energiser",
        "block.createnewage.magnetite_block": "Magnetite Block",
        "block.createnewage.layered_magnet": "Layered Magnet",
        "block.createnewage.fluxuated_magnetite": "Fluxuated Magnetite",
        "block.createnewage.netherite_magnet": "Netherite Magnet",
        "block.createnewage.thorium_ore": "Thorium Ore",
        "block.createnewage.basic_motor": "Basic Motor",
        "item.createnewage.copper_wire": "Copper Wire",
        "item.createnewage.thorium": "Thorium",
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
