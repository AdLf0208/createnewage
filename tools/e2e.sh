#!/usr/bin/env bash
# In-game check for the Create New Age content this port ships.
#
# Against a launcher-built game carrying createnewage.hmod:
#   1. craft in a real crafting table (tools/craft_check.py):
#      4x copper_wire -> 1x copper_wire_block (wires consumed, block taken),
#      3x copper_wire -> empty result (control),
#      1x copper_wire_block -> 4x copper_wire (shapeless reverse recipe),
#      8x iron_nugget + 1x redstone_block -> 2x redstone_magnet (consumed),
#      7x iron_nugget -> empty result (control)
#   2. place copper_wire_block and redstone_magnet, read back the exact state
#   3. survival-break the placed copper block -> exactly 1 block item (loot)
#   4. the magnet interface the generator coil reads: `execute if block` and
#      `execute if items` match #createnewage:magnet for the magnet and not
#      for stone
#   5. survival-break a redstone_magnet with a pickaxe -> 1 item; bare-handed
#      the same block breaks and drops nothing (requires_tool is real)
#   6. unknown id createnewage:nope is refused
#
#   tools/e2e.sh             # GAME=<launcher-built export> CTL=<horizon-ctl>
#   SELFTEST=1 tools/e2e.sh  # inverts the craft assertion: MUST exit 1 naming
#                           # the observed counts.
#   EXPECT_MOD=0 tools/e2e.sh  # control leg on the unmodded shared game: the
#                           # mod's ids must be unknown.
#
# Screenshots are taken inside this same run (--offscreen), after the parsed
# assertions pass; the caller read-opens them and records verdict + sha256,
# then deletes the PNGs (they never ship).
set -uo pipefail

if [ "${REGFILTER_SELFTEST:-0}" = 1 ]; then
    SELFTEST=1
fi
SELFTEST=${SELFTEST:-0}
EXPECT_MOD=${EXPECT_MOD:-1}

PORT=$(cd "$(dirname "$0")/.." && pwd)
GAME=${GAME:-$HOME/.cache/horizon-e2e/7ec3f5b/createnewage/horizon-client}
CTL=${CTL:-/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports/_shared/bin/horizon-7ec3f5b/horizon-ctl}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/cna-e2e.sock}
SHOT_DIR=${SHOT_DIR:-}

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL"; echo "EXIT:1"; exit 1; }
[ -x "$GAME" ] || { echo "missing game: $GAME"; echo "EXIT:1"; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES"; echo "EXIT:1"; exit 1; }

SCRATCH=$(mktemp -d /tmp/opencode/cna-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"
[ -n "$SHOT_DIR" ] || SHOT_DIR=$SCRATCH/shots
mkdir -p "$SHOT_DIR"

ctl() { "$CTL" --socket "$SOCK" "$@"; }

cleanup() {
    rc=$?
    ctl quit >/dev/null 2>&1 || true
    rm -rf "$SCRATCH"
    echo "EXIT:$rc"
}
trap cleanup EXIT

fail() {
    echo "FAIL: $*" >&2
    ctl logs --lines 40 >&2 2>/dev/null || true
    exit 1
}

block_at() { ctl block "$1" "$2" "$3" | jq -r '.block // empty'; }
state_at() { ctl block "$1" "$2" "$3" | jq -r '.state // empty'; }

count_item() { ctl inventory | jq -r --arg id "$1" '.counts[$id] // 0'; }

setblock() { # args...
    ctl command "execute in minecraft:the_end run setblock $*" >/dev/null
}

cd "$SCRATCH"

echo "== launch (world CreateNewAgeE2E, expect_mod=$EXPECT_MOD selftest=$SELFTEST) =="
ctl launch --game "$GAME" --world CreateNewAgeE2E --seed 20261216 --creative --offscreen --wait \
    --resources "$RES" >/dev/null || fail "launch failed"
ctl wait-ready 120 >/dev/null || fail "world never became ready"

# Teleport first so The End is loaded, then lay the floor, then stand on it
# (filling before the tp races an unloaded dimension and the player falls).
ctl command "execute in minecraft:the_end run tp @s 0.5 100.0 0.5" >/dev/null
ctl wait 40 >/dev/null
ctl command "execute in minecraft:the_end run fill -12 99 -6 14 99 6 minecraft:stone" >/dev/null
ctl wait 10 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 0.5 100.0 0.5" >/dev/null
ctl wait 20 >/dev/null

if [ "$EXPECT_MOD" = 0 ]; then
    setblock "0 100 0 createnewage:copper_wire_block"
    setblock "0 100 1 createnewage:redstone_magnet"
    ctl wait 10 >/dev/null
    got_block=$(block_at 0 100 0)
    echo "control block at 0,100,0: '$got_block'"
    case "$got_block" in
        createnewage:*) fail "control game unexpectedly knows createnewage ids" ;;
    esac
    got_magnet=$(block_at 0 100 1)
    echo "control block at 0,100,1: '$got_magnet'"
    case "$got_magnet" in
        createnewage:*) fail "control game unexpectedly knows createnewage ids" ;;
    esac
    echo "PASS (control): createnewage ids unknown on the unmodded game"
    exit 0
fi

# Unknown-id refusal inside the modded game.
setblock "0 100 5 createnewage:nope"
ctl wait 5 >/dev/null
got_block=$(block_at 0 100 5)
echo "unknown-id block at 0,100,5: '$got_block'"
case "$got_block" in
    createnewage:nope*) fail "unknown id createnewage:nope was accepted" ;;
esac
echo "OK unknown id refused"

echo "== craft in a real crafting table (tools/craft_check.py) =="
setblock "2 100 0 minecraft:crafting_table"
ctl wait 5 >/dev/null
SELFTEST=$SELFTEST python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" 2 100 0 \
    || fail "craft_check failed (see its FAIL line above naming the observed result)"
echo "OK craft phases (pack + consume, controls, uncraft, magnet + consume)"

echo "== place + exact readback =="
setblock "0 100 0 createnewage:copper_wire_block"
setblock "1 100 0 createnewage:redstone_magnet"
ctl wait 10 >/dev/null
got_state=$(state_at 0 100 0)
echo "block at 0,100,0: '$got_state'"
case "$got_state" in
    "createnewage:copper_wire_block"*) echo "OK placed wire block state" ;;
    *) fail "expected createnewage:copper_wire_block at 0,100,0, got: '$got_state'" ;;
esac
got_state=$(state_at 1 100 0)
echo "block at 1,100,0: '$got_state'"
case "$got_state" in
    "createnewage:redstone_magnet"*) echo "OK placed magnet state" ;;
    *) fail "expected createnewage:redstone_magnet at 1,100,0, got: '$got_state'" ;;
esac

echo "== loot: survival-break the placed copper block =="
ctl command "clear @s" >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl command "gamemode survival" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 0.5 101.0 0.5" >/dev/null
ctl wait 5 >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl look-at-block 0 100 0 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 0 100 0 2>/dev/null || true)
echo "break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
ctl wait 40 >/dev/null
blocks=$(count_item createnewage:copper_wire_block)
echo "copper_wire_block items after survival break (cleared + loot): $blocks"
[ "$blocks" = "1" ] || fail "expected exactly 1 copper_wire_block from the loot table after clear, observed=$blocks"

echo "== magnet interface: #createnewage:magnet matches the magnet, not stone =="
ctl command "gamemode creative" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
setblock "0 100 1 createnewage:redstone_magnet"
setblock "0 100 2 minecraft:stone"
ctl wait 10 >/dev/null
ctl command "execute if block 0 100 1 #createnewage:magnet run say CNA_BLOCK_TAG_MAGNET" >/dev/null
ctl command "execute if block 0 100 2 #createnewage:magnet run say CNA_BLOCK_TAG_STONE" >/dev/null
ctl command "clear @s" >/dev/null 2>&1 || true
ctl give createnewage:redstone_magnet 1 >/dev/null
ctl wait 3 >/dev/null
ctl command "execute as @p if items entity @s hotbar.0 #createnewage:magnet run say CNA_ITEM_TAG_MAGNET" >/dev/null
ctl command "clear @s" >/dev/null 2>&1 || true
ctl give minecraft:stone 1 >/dev/null
ctl wait 3 >/dev/null
ctl command "execute as @p if items entity @s hotbar.0 #createnewage:magnet run say CNA_ITEM_TAG_STONE" >/dev/null
ctl wait 5 >/dev/null
messages=$(ctl messages 40 | jq -r '.chat[]')
echo "$messages" | grep -q CNA_BLOCK_TAG_MAGNET || fail "#createnewage:magnet does not match createnewage:redstone_magnet"
if echo "$messages" | grep -q CNA_BLOCK_TAG_STONE; then fail "#createnewage:magnet matched minecraft:stone"; fi
echo "$messages" | grep -q CNA_ITEM_TAG_MAGNET || fail "#createnewage:magnet does not match the redstone_magnet item"
if echo "$messages" | grep -q CNA_ITEM_TAG_STONE; then fail "#createnewage:magnet matched the minecraft:stone item"; fi
echo "OK magnet tags: the magnet matches (block and item), stone does not"
ctl command "clear @s" >/dev/null 2>&1 || true

echo "== magnet loot: pickaxe drops it, a bare hand breaks it without a drop =="
ctl command "gamemode survival" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
setblock "0 100 0 createnewage:redstone_magnet"
ctl command "execute in minecraft:the_end run tp @s 0.5 101.0 0.5" >/dev/null
ctl wait 5 >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl look-at-block 0 100 0 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 0 100 0 2>/dev/null || true)
echo "magnet pickaxe break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
ctl wait 40 >/dev/null
magnets=$(count_item createnewage:redstone_magnet)
echo "redstone_magnet items after pickaxe break (cleared + loot): $magnets"
[ "$magnets" = "1" ] || fail "expected exactly 1 redstone_magnet after the pickaxe break, observed=$magnets"

# Bare-handed control: the block requires a tool, so it breaks and drops nothing.
ctl command "clear @s" >/dev/null 2>&1 || true
setblock "0 100 2 createnewage:redstone_magnet"
ctl command "execute in minecraft:the_end run tp @s 0.5 101.0 2.5" >/dev/null
ctl wait 5 >/dev/null
ctl look-at-block 0 100 2 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
bare=$(ctl break 0 100 2 --timeout 120 2>/dev/null || true)
echo "magnet bare-hand break reply: $(echo "$bare" | jq -c '{block, drops} // .' 2>/dev/null || echo "$bare")"
ctl wait 40 >/dev/null
left=$(count_item createnewage:redstone_magnet)
after=$(block_at 0 100 2)
echo "after bare-hand break: block='$after' redstone_magnet items=$left"
[ "$after" = "minecraft:air" ] || fail "the bare-hand control did not break the magnet (block=$after)"
[ "$left" = "0" ] || fail "a bare hand dropped a redstone_magnet ($left), but the block requires a tool"
ctl command "gamemode creative" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null

echo "== screenshot (same run, offscreen) =="
setblock "0 100 0 createnewage:redstone_magnet"
setblock "1 100 0 createnewage:copper_wire_block"
ctl command "execute in minecraft:the_end run tp @s 2.5 101.0 2.5" >/dev/null
ctl look-at-block 0 100 0 >/dev/null 2>&1 || true
ctl wait 10 >/dev/null
ctl screenshot "$SHOT_DIR/magnet-and-wire.png" >/dev/null 2>&1 || echo "screenshot command failed (parsed states above remain primary)"
if [ -f "$SHOT_DIR/magnet-and-wire.png" ]; then
    sha256sum "$SHOT_DIR/magnet-and-wire.png"
    echo "SHOT:$SHOT_DIR/magnet-and-wire.png"
fi

echo "PASS: createnewage content (craft + consume, place+readback, magnet tags, loot, requires_tool, unknown refused)"
exit 0
