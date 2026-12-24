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
5. seven nuggets only -> empty result (the 3x3 magnet pattern is exact);
6. three `create_reborn:andesite_alloy` + three `minecraft:copper_nugget` in
   AC/CA/AC -> two `createnewage:electrical_connector` (upstream
   `recipe/shaped/electrical_connector.json`), with the ingredients consumed.
   The parent alloy is the harness fixture's item: the hosted game installs
   one native mod, so the real parent Create port is not present.
7. six `create_reborn:andesite_alloy` + two `minecraft:coal` + one
   `create_reborn:shaft` in AAA/CSC/AAA -> one `createnewage:carbon_brushes`
   (upstream `recipe/shaped/carbon_brushes.json`), ingredients consumed;
8. one alloy short -> empty result (the pattern is exact);
9. `create_reborn:andesite_casing` + `minecraft:lightning_rod` -> one
   `createnewage:basic_energiser` (upstream `recipe/shapeless/basic_energiser.json`),
   both consumed;
10. the casing alone -> empty result (the pair is exact);
11. six `minecraft:iron_nugget` + one `createnewage:magnetite_block` + one
    `create_reborn:andesite_casing` + one `create_reborn:shaft` in
    NNN/MCS/NNN -> one `createnewage:basic_motor` (upstream
    `recipe/shaped/basic_motor.json`), every ingredient consumed;
12. five nuggets only -> empty result (the 3x3 motor pattern is exact).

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
CONNECTOR = "createnewage:electrical_connector"
ALLOY = "create_reborn:andesite_alloy"
COPPER_NUGGET = "minecraft:copper_nugget"
SHAFT = "create_reborn:shaft"
CASING = "create_reborn:andesite_casing"
COAL = "minecraft:coal"
LIGHTNING_ROD = "minecraft:lightning_rod"
BRUSHES = "createnewage:carbon_brushes"
ENERGISER = "createnewage:basic_energiser"
MAGNETITE = "createnewage:magnetite_block"
MOTOR = "createnewage:basic_motor"
GRID_2X2 = [100, 101, 103, 104]
# The 3x3 grid is row-major 100..108; the magnet pattern is NNN/NRN/NNN.
MAGNET_NUGGET_SLOTS = [100, 101, 102, 103, 105, 106, 107, 108]
MAGNET_CENTRE = 104
# The connector pattern is AC/CA/AC (upstream recipe/shaped/electrical_connector).
CONNECTOR_ALLOY_SLOTS = [100, 104, 106]
CONNECTOR_NUGGET_SLOTS = [101, 103, 107]
# The carbon brushes pattern is AAA/CSC/AAA (upstream
# recipe/shaped/carbon_brushes): six alloy, two coal, one shaft in the centre.
BRUSHES_ALLOY_SLOTS = [100, 101, 102, 106, 107, 108]
BRUSHES_COAL_SLOTS = [103, 105]
BRUSHES_SHAFT_SLOT = 104
# The basic motor pattern is NNN/MCS/NNN (upstream
# recipe/shaped/basic_motor): six iron nuggets around magnetite, casing, shaft.
MOTOR_NUGGET_SLOTS = [100, 101, 102, 106, 107, 108]
MOTOR_MAGNETITE_SLOT = 103
MOTOR_CASING_SLOT = 104
MOTOR_SHAFT_SLOT = 105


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

    # 6. Three andesite alloy + three copper nuggets make two electrical connectors.
    setup([(ALLOY, 3), (COPPER_NUGGET, 3)])
    place(ALLOY, [str(s) for s in CONNECTOR_ALLOY_SLOTS])
    place(COPPER_NUGGET, [str(s) for s in CONNECTOR_NUGGET_SLOTS])
    got = result()
    print("3 andesite_alloy + 3 copper_nugget ->", json.dumps(got))
    if not got or got.get("item") != CONNECTOR or got.get("count") != 2:
        failures.append(f"the connector recipe did not craft 2 {CONNECTOR}, got {got}")
    else:
        run("click-slot", "200")
        wait(5)
        run("click-slot", "9")
        wait(3)
        counts = run("inventory")["counts"]
        made = counts.get(CONNECTOR, 0)
        alloy = counts.get(ALLOY, 0)
        nuggets = counts.get(COPPER_NUGGET, 0)
        print(f"after take: electrical_connector={made} andesite_alloy={alloy} copper_nugget={nuggets}")
        if made != 2 or alloy != 0 or nuggets != 0:
            failures.append(
                f"connector craft in inventory={made} (want 2), alloy left={alloy} (want 0), "
                f"copper nuggets left={nuggets} (want 0)"
            )

    # 7. Six andesite alloy + two coal + one shaft make one carbon brushes.
    setup([(ALLOY, 6), (COAL, 2), (SHAFT, 1)])
    place(ALLOY, [str(s) for s in BRUSHES_ALLOY_SLOTS])
    place(COAL, [str(s) for s in BRUSHES_COAL_SLOTS])
    place(SHAFT, [str(BRUSHES_SHAFT_SLOT)])
    got = result()
    print("6 andesite_alloy + 2 coal + 1 shaft ->", json.dumps(got))
    if not got or got.get("item") != BRUSHES or got.get("count") != 1:
        failures.append(f"the carbon brushes recipe did not craft 1 {BRUSHES}, got {got}")
    else:
        run("click-slot", "200")
        wait(5)
        run("click-slot", "9")
        wait(3)
        counts = run("inventory")["counts"]
        made = counts.get(BRUSHES, 0)
        alloy = counts.get(ALLOY, 0)
        coal = counts.get(COAL, 0)
        shaft = counts.get(SHAFT, 0)
        print(
            f"after take: carbon_brushes={made} andesite_alloy={alloy} coal={coal} shaft={shaft}"
        )
        if made != 1 or alloy or coal or shaft:
            failures.append(
                f"brushes craft in inventory={made} (want 1), alloy left={alloy} (want 0), "
                f"coal left={coal} (want 0), shaft left={shaft} (want 0)"
            )

    # 8. One alloy short: empty result control for the exact 3x3 pattern.
    setup([(ALLOY, 5), (COAL, 2), (SHAFT, 1)])
    place(ALLOY, [str(s) for s in BRUSHES_ALLOY_SLOTS[:5]])
    place(COAL, [str(s) for s in BRUSHES_COAL_SLOTS])
    place(SHAFT, [str(BRUSHES_SHAFT_SLOT)])
    got = result()
    print("5 andesite_alloy + 2 coal + 1 shaft ->", json.dumps(got))
    if got is not None:
        failures.append(f"an incomplete brushes pattern crafted {got['item']} x{got['count']}, want empty")

    # 9. Andesite casing + lightning rod make one basic energiser (shapeless).
    setup([(CASING, 1), (LIGHTNING_ROD, 1)])
    place(CASING, ["100"])
    place(LIGHTNING_ROD, ["101"])
    got = result()
    print("1 andesite_casing + 1 lightning_rod ->", json.dumps(got))
    if not got or got.get("item") != ENERGISER or got.get("count") != 1:
        failures.append(f"the basic energiser recipe did not craft 1 {ENERGISER}, got {got}")
    else:
        run("click-slot", "200")
        wait(5)
        run("click-slot", "9")
        wait(3)
        counts = run("inventory")["counts"]
        made = counts.get(ENERGISER, 0)
        casing = counts.get(CASING, 0)
        rod = counts.get(LIGHTNING_ROD, 0)
        print(f"after take: basic_energiser={made} andesite_casing={casing} lightning_rod={rod}")
        if made != 1 or casing or rod:
            failures.append(
                f"energiser craft in inventory={made} (want 1), casing left={casing} (want 0), "
                f"rod left={rod} (want 0)"
            )

    # 10. Only the casing: empty result control for the shapeless pair.
    setup([(CASING, 1)])
    place(CASING, ["100"])
    got = result()
    print("1 andesite_casing only ->", json.dumps(got))
    if got is not None:
        failures.append(f"a lone casing crafted {got['item']} x{got['count']}, want empty")

    # 11. Six iron nuggets + magnetite + casing + shaft make one basic motor.
    setup([(NUGGET, 6), (MAGNETITE, 1), (CASING, 1), (SHAFT, 1)])
    place(NUGGET, [str(s) for s in MOTOR_NUGGET_SLOTS])
    place(MAGNETITE, [str(MOTOR_MAGNETITE_SLOT)])
    place(CASING, [str(MOTOR_CASING_SLOT)])
    place(SHAFT, [str(MOTOR_SHAFT_SLOT)])
    got = result()
    print("6 iron_nugget + 1 magnetite + 1 casing + 1 shaft ->", json.dumps(got))
    if not got or got.get("item") != MOTOR or got.get("count") != 1:
        failures.append(f"the basic motor recipe did not craft 1 {MOTOR}, got {got}")
    else:
        run("click-slot", "200")
        wait(5)
        run("click-slot", "9")
        wait(3)
        counts = run("inventory")["counts"]
        made = counts.get(MOTOR, 0)
        nuggets = counts.get(NUGGET, 0)
        magnetite = counts.get(MAGNETITE, 0)
        casing = counts.get(CASING, 0)
        shaft = counts.get(SHAFT, 0)
        print(
            f"after take: basic_motor={made} iron_nugget={nuggets} magnetite={magnetite} "
            f"andesite_casing={casing} shaft={shaft}"
        )
        if made != 1 or nuggets or magnetite or casing or shaft:
            failures.append(
                f"motor craft in inventory={made} (want 1), nuggets left={nuggets} (want 0), "
                f"magnetite left={magnetite} (want 0), casing left={casing} (want 0), "
                f"shaft left={shaft} (want 0)"
            )

    # 12. One nugget short: empty result control for the exact 3x3 pattern.
    setup([(NUGGET, 5), (MAGNETITE, 1), (CASING, 1), (SHAFT, 1)])
    place(NUGGET, [str(s) for s in MOTOR_NUGGET_SLOTS[:5]])
    place(MAGNETITE, [str(MOTOR_MAGNETITE_SLOT)])
    place(CASING, [str(MOTOR_CASING_SLOT)])
    place(SHAFT, [str(MOTOR_SHAFT_SLOT)])
    got = result()
    print("5 iron_nugget + 1 magnetite + 1 casing + 1 shaft ->", json.dumps(got))
    if got is not None:
        failures.append(f"an incomplete motor pattern crafted {got['item']} x{got['count']}, want empty")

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
