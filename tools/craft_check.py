#!/usr/bin/env python3
"""Craft the Create New Age recipes in a real crafting table.

Called by tools/e2e.sh with the open game's control socket and the table's
coordinates. Uses the harness crafting grid (`ctl screen`: slots 100-108
row-major, result 200) and asserts, with parsed replies:

1. four `createnewage:copper_wire` in a 2x2 -> one `createnewage:copper_wire_block`
   (upstream `recipe/shaped/copper_wire_block.json`), and the crafted block
   reaches the inventory with the four wires consumed;
2. three wires only -> empty result (the shaped pattern needs all four cells);
3. one `createnewage:copper_wire_block` -> four `createnewage:copper_wire`
   (upstream shapeless reverse `recipe/shapeless/copper_wire.json`);
4. eight `minecraft:iron_nugget` around one `minecraft:redstone_block` ->
   two `createnewage:redstone_magnet` (upstream
   `recipe/shaped/redstone_magnet.json`), with the ingredients consumed;
5. seven nuggets only -> empty result (the 3x3 magnet pattern is exact).

With SELFTEST=1 in the environment, case 1 is inverted (it expects an empty
result) so the caller must fail naming the observed result.
"""
import json
import os
import subprocess
import sys

SELFTEST = os.environ.get("SELFTEST", "0") == "1"
WIRE = "createnewage:copper_wire"
BLOCK = "createnewage:copper_wire_block"
MAGNET = "createnewage:redstone_magnet"
NUGGET = "minecraft:iron_nugget"
REDSTONE_BLOCK = "minecraft:redstone_block"
GRID_2X2 = [100, 101, 103, 104]
# The 3x3 grid is row-major 100..108; the magnet pattern is NNN/NRN/NNN.
MAGNET_NUGGET_SLOTS = [100, 101, 102, 103, 105, 106, 107, 108]
MAGNET_CENTRE = 104


def main():
    sock, ctl, x, y, z = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]

    def run(*args):
        out = subprocess.run([ctl, "--socket", sock, *args], text=True, capture_output=True)
        try:
            return json.loads(out.stdout)
        except json.JSONDecodeError:
            raise SystemExit(f"ctl {' '.join(args)}: {out.stdout}{out.stderr}")

    def wait(ticks=4):
        run("wait", str(ticks))

    def slots():
        screen = run("screen")
        if "slots" not in screen:
            raise SystemExit(f"no menu is open: {screen}")
        return screen["slots"]

    def find(item):
        for slot in slots():
            if slot.get("item") == item:
                return slot["slot"]
        raise SystemExit(f"missing ingredient {item} in the menu/inventory")

    def result():
        stack = [s for s in slots() if s["slot"] == 200]
        if not stack or not stack[0].get("item"):
            return None
        return stack[0]

    def place(item, targets):
        slot = find(item)
        run("click-slot", str(slot))
        wait(1)
        for target in targets:
            run("click-slot", str(target), "right")
            wait(1)
        run("click-slot", str(slot))
        wait(2)

    def setup(items):
        try:
            run("close")
        except SystemExit:
            pass
        wait(5)
        run("setblock", x, y, z, "minecraft:air")
        run("setblock", x, y, z, "minecraft:crafting_table")
        wait(2)
        run("command", f"tp @s {float(x) - 0.5} {y} {float(z) + 0.5}")
        wait(3)
        run("command", "clear @s")
        for item, count in items:
            run("give", item, str(count))
        wait(3)
        print("debug interact:", run("interact", x, y, z))
        wait(5)
        print("debug screen:", json.dumps(run("screen"))[:300])

    failures = []

    # 1. Four wires pack into one block; the block reaches the inventory.
    setup([(WIRE, 4)])
    place(WIRE, [str(s) for s in GRID_2X2])
    got = result()
    print("4 copper_wire ->", json.dumps(got))
    if SELFTEST:
        if got is not None:
            print(
                f"FAIL: SELFTEST inverted craft assertion (selftest, must fail): expected empty result, "
                f"observed {got.get('count')} {got.get('item')} (copper_wire_block craft happened)",
                file=sys.stderr,
            )
            raise SystemExit(1)
        print("SELFTEST unexpectedly passed (no craft happened)")
        raise SystemExit(1)
    if not got or got.get("item") != BLOCK or got.get("count") != 1:
        failures.append(f"4 copper_wire did not craft 1 copper_wire_block, got {got}")
    else:
        run("click-slot", "200")
        wait(5)
        run("click-slot", "9")
        wait(3)
        counts = run("inventory")["counts"]
        made = counts.get(BLOCK, 0)
        left = counts.get(WIRE, 0)
        print(f"after take: copper_wire_block={made} copper_wire={left}")
        if made != 1 or left != 0:
            failures.append(f"crafted block in inventory={made} (want 1), wires left={left} (want 0)")

    # 2. Three wires: empty result control.
    setup([(WIRE, 3)])
    place(WIRE, [str(s) for s in GRID_2X2[:3]])
    got = result()
    print("3 copper_wire ->", json.dumps(got))
    if got is not None:
        failures.append(f"3 copper_wire crafted {got['item']} x{got['count']}, want empty")

    # 3. One block uncrafts to four wires.
    setup([(BLOCK, 1)])
    place(BLOCK, ["100"])
    got = result()
    print("1 copper_wire_block ->", json.dumps(got))
    if not got or got.get("item") != WIRE or got.get("count") != 4:
        failures.append(f"1 copper_wire_block did not uncraft to 4 copper_wire, got {got}")

    # 4. Eight nuggets around a redstone block make two redstone magnets.
    setup([(NUGGET, 8), (REDSTONE_BLOCK, 1)])
    place(NUGGET, [str(s) for s in MAGNET_NUGGET_SLOTS])
    place(REDSTONE_BLOCK, [str(MAGNET_CENTRE)])
    got = result()
    print("8 iron_nugget + 1 redstone_block ->", json.dumps(got))
    if not got or got.get("item") != MAGNET or got.get("count") != 2:
        failures.append(f"magnet recipe did not craft 2 {MAGNET}, got {got}")
    else:
        run("click-slot", "200")
        wait(5)
        run("click-slot", "9")
        wait(3)
        counts = run("inventory")["counts"]
        made = counts.get(MAGNET, 0)
        nuggets = counts.get(NUGGET, 0)
        redstone = counts.get(REDSTONE_BLOCK, 0)
        print(f"after take: redstone_magnet={made} iron_nugget={nuggets} redstone_block={redstone}")
        if made != 2 or nuggets != 0 or redstone != 0:
            failures.append(
                f"magnet craft in inventory={made} (want 2), nuggets left={nuggets} (want 0), "
                f"redstone blocks left={redstone} (want 0)"
            )

    # 5. One missing nugget: empty result control for the exact 3x3 pattern.
    setup([(NUGGET, 7), (REDSTONE_BLOCK, 1)])
    place(NUGGET, [str(s) for s in MAGNET_NUGGET_SLOTS[:7]])
    place(REDSTONE_BLOCK, [str(MAGNET_CENTRE)])
    got = result()
    print("7 iron_nugget + 1 redstone_block ->", json.dumps(got))
    if got is not None:
        failures.append(f"an incomplete magnet pattern crafted {got['item']} x{got['count']}, want empty")

    run("close")
    wait(3)
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "recipe PASS: 4 wires -> 1 block (consumed), 3 wires empty, 1 block -> 4 wires, "
        "8 nuggets + block -> 2 magnets (consumed), 7 nuggets empty"
    )


if __name__ == "__main__":
    main()
