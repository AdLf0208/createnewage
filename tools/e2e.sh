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
#   7. the wire block's tool tags: #minecraft:mineable/axe, mineable/pickaxe and
#      needs_stone_tool match createnewage:copper_wire_block; stone (axe,
#      needs_stone_tool) and dirt (pickaxe) controls do not
#   8. the three carried recipe advancements load and grant (a second grant
#      answers "already have it"), an unknown id is refused, and the
#      copper_wire_block advancement's criteria trigger from gameplay
#   9. electrical_connector places with the exact state facing=up,mode=inert,
#      and the wrench (the parent fixture's create_reborn:wrench) cycles the
#      mode inert -> pull -> inert
#  10. a pickaxe breaks the connector and exactly one connector item drops
#  11. two connectors joined with a copper wire report one path
#      (/createnewage connector paths, conductivity 1024 both directions); an
#      unlinked pair reports none
#  12. magnetite_block and thorium_ore place and read back, join
#      #createnewage:magnet / #minecraft:mineable/pickaxe (and the ore
#      #minecraft:needs_iron_tool, the magnetite not), and drop upstream's loot:
#      the magnetite block itself, thorium from the ore, the ore block under
#      silk touch; dirt is the pickaxe control
#  13. the remaining magnets (layered_magnet, fluxuated_magnetite,
#      netherite_magnet) place and read back, join #createnewage:magnet (block
#      and item tags) and #minecraft:mineable/pickaxe, and drop exactly one of
#      themselves to a diamond pickaxe; stone is the magnet-tag control
#  14. basic_motor places with facing=up and facing=north and reads back
#      exactly, joins #minecraft:mineable/pickaxe and not the axe tag, drops
#      exactly one of itself to a diamond pickaxe and nothing to a bare hand
#      (requiresCorrectToolForDrops); its recipe crafts with every ingredient
#      consumed (tools/craft_check.py) and its advancement grants
#  15. basic motor kinetic source (the pin's horizon:kinetic capability):
#      two stacked motors form one network; unpowered it reads
#      kinetic_speed_at=0.0, the charged upper motor is a 16 rpm source and
#      the lower one reads 16.0 through the network
#      (/createnewage motor charge|readout). In SELFTEST the charged
#      expectation is inverted, so the leg must fail naming the observed value
#
#   The launch also loads a harness-only parent fixture (a minimal content mod
#   registering create_reborn:andesite_alloy and create_reborn:wrench on
#   vanilla templates), because one native mod per game means the real parent
#   Create port is not installed on the runner. It ships nothing.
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
GAME=${GAME:-$HOME/.cache/horizon-e2e/ee172b7/createnewage/horizon-client}
CTL=${CTL:-/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports/_shared/bin/horizon-ee172b7/horizon-ctl}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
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

# The parent fixture: the connector's recipe and the wrench's mode cycle name
# parent Create ids (`create_reborn:andesite_alloy`, `create_reborn:wrench`)
# that the hosted e2e game does not install (one native mod per game; a parent
# port is not on this runner). This minimal content mod registers exactly
# those two items on vanilla templates, so the slice proves the recipe's exact
# ingredient id and consumption and the wrench path. It is harness-only: it
# ships nothing and owns no id the real parent would own in a pack.
PARENT_FIXTURE=$SCRATCH/create-reborn-fixture
mkdir -p "$PARENT_FIXTURE/data/create_reborn/horizon/item" \
    "$PARENT_FIXTURE/data/create_reborn/horizon/block" \
    "$PARENT_FIXTURE/assets/create_reborn/items" \
    "$PARENT_FIXTURE/assets/create_reborn/blockstates"
cat > "$PARENT_FIXTURE/horizon-mod.toml" <<'FIXTURE'
id = "create_reborn"
name = "Create Reborn (createnewage e2e fixture)"
version = "0.0.0"
description = "Harness fixture: only the parent items and casing the createnewage e2e clicks with."
authors = ["createnewage e2e"]
api = "0.2"
side = "both"
capabilities = ["registries"]
FIXTURE
printf '%s\n' '{ "template": "minecraft:iron_ingot" }' \
    > "$PARENT_FIXTURE/data/create_reborn/horizon/item/andesite_alloy.json"
printf '%s\n' '{ "template": "minecraft:golden_hoe" }' \
    > "$PARENT_FIXTURE/data/create_reborn/horizon/item/wrench.json"
printf '%s\n' '{ "template": "minecraft:stick" }' \
    > "$PARENT_FIXTURE/data/create_reborn/horizon/item/shaft.json"
printf '%s\n' '{ "template": "minecraft:stone", "item": true }' \
    > "$PARENT_FIXTURE/data/create_reborn/horizon/block/andesite_casing.json"
printf '%s\n' '{ "model": { "type": "minecraft:model", "model": "minecraft:item/iron_ingot" } }' \
    > "$PARENT_FIXTURE/assets/create_reborn/items/andesite_alloy.json"
printf '%s\n' '{ "model": { "type": "minecraft:model", "model": "minecraft:item/golden_hoe" } }' \
    > "$PARENT_FIXTURE/assets/create_reborn/items/wrench.json"
printf '%s\n' '{ "model": { "type": "minecraft:model", "model": "minecraft:item/stick" } }' \
    > "$PARENT_FIXTURE/assets/create_reborn/items/shaft.json"
printf '%s\n' '{ "model": { "type": "minecraft:model", "model": "minecraft:block/stone" } }' \
    > "$PARENT_FIXTURE/assets/create_reborn/items/andesite_casing.json"
printf '%s\n' '{ "variants": { "": { "model": "minecraft:block/stone" } } }' \
    > "$PARENT_FIXTURE/assets/create_reborn/blockstates/andesite_casing.json"

ctl() { "$CTL" --socket "$SOCK" "$@"; }

cleanup() {
    rc=$?
    ctl quit >/dev/null 2>&1 || true
    rm -rf "$SCRATCH" 2>/dev/null || true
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

# Command replies come back as chat events, as the game's own command feedback
# does; the sequence file keeps each ask reading only what it caused.
CHAT_SEQ=$SCRATCH/chat-seq
echo 0 > "$CHAT_SEQ"
ask() { # <needle> <command line> -> the chat lines it produced
    local needle=$1 line=$2 before got attempt last
    before=$(cat "$CHAT_SEQ")
    ctl chat "/$line" >/dev/null 2>&1 || true
    got=""
    for attempt in $(seq 1 20); do
        ctl wait 3 >/dev/null 2>&1 || true
        got=$(ctl events --since "$before" 2>/dev/null || true)
        case "$got" in *"$needle"*) break ;; esac
    done
    last=$(jq -r '.last // 0' <<<"$got")
    printf '%s' "$last" > "$CHAT_SEQ"
    jq -r '[.events[]? | select(.event == "chat") | .text] | join(" / ")' <<<"$got"
}

assert_chat() { # <needle> <command line>
    local out
    out=$(ask "$1" "$2")
    echo "command [$2] -> $out"
    case "$out" in
        *"$1"*) ;;
        *) fail "command [$2] did not answer '$1': $out" ;;
    esac
}

# The basic motor's kinetic source: the pin's horizon:kinetic capability
# answered by the port's own block entity. Two stacked motors on the same
# shaft axis form one network: uncharged it resolves 0.0, charging the upper
# one makes it a source at the 16 rpm default, and the lower one reads the same
# speed through the network. SELFTEST inverts the expected charged speed, so
# this assertion must fail naming the observed value.
motor_kinetic_phase() { # <expected speed at the driven motor>
    local expected=$1 got out
    echo "== basic motor kinetic source: 0.0 unpowered, 16.0 charged (expected=$expected) =="
    setblock "6 100 5 createnewage:basic_motor[facing=up]"
    setblock "6 101 5 createnewage:basic_motor[facing=up]"
    ctl wait 10 >/dev/null
    out=$(ask "kinetic_speed_at=" "createnewage motor readout 6 101 5")
    echo "command [motor readout 6 101 5 unpowered] -> $out"
    got=$(sed -n 's/.*kinetic_speed_at=\([0-9.]*\).*/\1/p' <<<"$out" | tail -1)
    [ "$got" = "0.0" ] || fail "the unpowered motor network read kinetic_speed_at=$got, want 0.0: $out"
    out=$(ask "energy=" "createnewage motor charge 6 101 5 1000")
    echo "command [motor charge 6 101 5 1000] -> $out"
    case "$out" in
        *"energy=1000"*) ;;
        *) fail "the charge command did not answer energy=1000: $out" ;;
    esac
    out=$(ask "kinetic_speed_at=" "createnewage motor readout 6 101 5")
    echo "command [motor readout 6 101 5 charged] -> $out"
    got=$(sed -n 's/.*kinetic_speed_at=\([0-9.]*\).*/\1/p' <<<"$out" | tail -1)
    [ "$got" = "16.0" ] || fail "the charged motor read kinetic_speed_at=$got, want 16.0: $out"
    out=$(ask "kinetic_speed_at=" "createnewage motor readout 6 100 5")
    echo "command [motor readout 6 100 5 driven] -> $out"
    got=$(sed -n 's/.*kinetic_speed_at=\([0-9.]*\).*/\1/p' <<<"$out" | tail -1)
    if [ "$got" != "$expected" ]; then
        if [ "$SELFTEST" = 1 ]; then
            fail "SELFTEST inverted motor speed assertion (selftest, must fail): expected kinetic_speed_at=$expected at the driven motor, observed kinetic_speed_at=$got"
        fi
        fail "the driven motor read kinetic_speed_at=$got, want $expected: $out"
    fi
    echo "OK motor kinetic: dry network 0.0, charged source 16.0, neighbour reads 16.0 through the network"
}

cd "$SCRATCH"

echo "== launch (world CreateNewAgeE2E, expect_mod=$EXPECT_MOD selftest=$SELFTEST) =="
ctl launch --game "$GAME" --world CreateNewAgeE2E --seed 20261216 --creative --offscreen --wait \
    --resources "$RES" --dev-mod "$PARENT_FIXTURE" >/dev/null || fail "launch failed"
ctl wait-ready 120 >/dev/null || fail "world never became ready"

# Teleport first so The End is loaded, then lay the floor, then stand on it
# (filling before the tp races an unloaded dimension and the player falls).
ctl command "execute in minecraft:the_end run tp @s 0.5 100.0 0.5" >/dev/null
ctl wait 40 >/dev/null
ctl command "execute in minecraft:the_end run fill -12 99 -6 14 99 6 minecraft:stone" >/dev/null
ctl wait 10 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 0.5 100.0 0.5" >/dev/null
ctl wait 20 >/dev/null

# The End scratch world is ours: remove the dragon and keep resistance on, so
# its breath cannot kill the player during the survival loot phases
# (measured: "killed by Ender Dragon using magic" aborted run 50770798107).
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:ender_dragon]" >/dev/null 2>&1 || true
ctl command "effect give @s minecraft:resistance 1200 4 true" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null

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

if [ "$SELFTEST" = 1 ]; then
    # The inverted assertion runs first so its FAIL line (carrying the marker
    # the hosted selftest step greps for) is the one that ends the leg.
    motor_kinetic_phase 0.0
fi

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

echo "== wire block tool tags: axe and pickaxe mine it, stone tool for drops =="
setblock "0 100 0 createnewage:copper_wire_block"
setblock "0 100 1 minecraft:stone"
setblock "0 100 3 minecraft:dirt"
setblock "0 100 4 createnewage:electrical_connector[facing=up,mode=inert]"
ctl wait 10 >/dev/null
# stone is itself in #minecraft:mineable/pickaxe, so the pickaxe control is dirt
# (measured from the pin's vanilla tag data), not the brief's stone.
for probe in \
    "mineable/axe 0 100 0 CNA_TAG_AXE_WIRE" \
    "mineable/axe 0 100 1 CNA_TAG_AXE_STONE" \
    "mineable/pickaxe 0 100 0 CNA_TAG_PICK_WIRE" \
    "mineable/pickaxe 0 100 3 CNA_TAG_PICK_DIRT" \
    "mineable/pickaxe 0 100 4 CNA_TAG_PICK_CONNECTOR" \
    "needs_stone_tool 0 100 0 CNA_TAG_STONE_WIRE" \
    "needs_stone_tool 0 100 1 CNA_TAG_STONE_STONE"; do
    read -r tag x y z marker <<< "$probe"
    ctl command "execute if block $x $y $z #minecraft:$tag run say $marker" >/dev/null
done
ctl wait 5 >/dev/null
messages=$(ctl messages 60 | jq -r '.chat[]')
for marker in CNA_TAG_AXE_WIRE CNA_TAG_PICK_WIRE CNA_TAG_STONE_WIRE CNA_TAG_PICK_CONNECTOR; do
    echo "$messages" | grep -q "] $marker" || fail "createnewage:copper_wire_block does not match $marker"
done
for marker in CNA_TAG_AXE_STONE CNA_TAG_PICK_DIRT CNA_TAG_STONE_STONE; do
    if echo "$messages" | grep -q "] $marker"; then fail "$marker matched, but that block is not in the tag"; fi
done
echo "OK wire block tool tags: axe+pickaxe match it, needs_stone_tool matches it; stone/dirt controls do not"

echo "== recipe advancements: carried, grantable, criteria trigger =="
adv_reply() { # the full chat + error text of one command
    local out
    out=$(ctl command "$1" 2>&1) || true
    printf '%s' "$out" | jq -r '[(.chat[]? // empty), (.error? // empty)] | join(" | ")' 2>/dev/null \
        || printf '%s' "$out"
}
adv_marker() { # <marker> <command> -> 1 when the marker line appeared in the reply
    local reply
    reply=$(ctl command "$2" 2>&1) || true
    printf '%s' "$reply" | jq -r --arg m "$1" \
        '[.chat[]? | tostring | select(contains($m))] | length' 2>/dev/null || echo 0
}
for adv in createnewage:recipes/misc/copper_wire_block createnewage:recipes/misc/copper_wire createnewage:recipes/misc/redstone_magnet createnewage:recipes/misc/electrical_connector createnewage:recipes/misc/carbon_brushes createnewage:recipes/misc/basic_energiser createnewage:recipes/misc/basic_motor; do
    adv_reply "advancement revoke @s only $adv" >/dev/null
    R=$(adv_reply "advancement grant @s only $adv")
    echo "grant $adv -> $R"
    case "$R" in
        *"Granted the advancement"*"$adv"*) ;;
        *) fail "the game did not grant $adv: $R" ;;
    esac
    R=$(adv_reply "advancement grant @s only $adv")
    echo "grant again $adv -> $R"
    case "$R" in
        *"already have it"*) ;;
        *) fail "a second grant of $adv did not answer 'already have it': $R" ;;
    esac
done
UNKNOWN=$(adv_reply "advancement grant @s only createnewage:recipes/misc/not_an_advancement")
echo "grant unknown -> $UNKNOWN"
case "$UNKNOWN" in
    *"Unknown advancement"* | *"Can't find element"*) ;;
    *) fail "an unknown advancement id was not refused: $UNKNOWN" ;;
esac
if printf '%s' "$UNKNOWN" | grep -q "Granted the advancement"; then fail "the unknown advancement was granted: $UNKNOWN"; fi

# The criteria trigger from gameplay, not just exist: holding the ingredient
# completes inventory_changed; unlocking the recipe completes recipe_unlocked.
ADV=createnewage:recipes/misc/copper_wire_block
adv_reply "advancement revoke @s only $ADV" >/dev/null
ctl command "clear @s" >/dev/null; ctl wait 2 >/dev/null
adv_reply "recipe take @s createnewage:copper_wire_block" >/dev/null
ctl wait 2 >/dev/null
BEFORE_ITEM=$(adv_marker ADVCRIT-before-item "execute if entity @s[advancements={$ADV={criterion=true}}] run say ADVCRIT-before-item")
BEFORE_RECIPE=$(adv_marker ADVCRIT-before-recipe "execute if entity @s[advancements={$ADV={has_the_recipe=true}}] run say ADVCRIT-before-recipe")
echo "before: criterion=$BEFORE_ITEM has_the_recipe=$BEFORE_RECIPE (expected 0 0)"
[ "$BEFORE_ITEM" = 0 ] || fail "the advancement's criterion passed with an empty inventory"
[ "$BEFORE_RECIPE" = 0 ] || fail "has_the_recipe passed before the recipe was unlocked"
ctl give createnewage:copper_wire 1 >/dev/null; ctl wait 3 >/dev/null
AFTER_ITEM=$(adv_marker ADVCRIT-item "execute if entity @s[advancements={$ADV={criterion=true}}] run say ADVCRIT-item")
echo "after giving copper_wire: criterion=$AFTER_ITEM (expected 1)"
[ "$AFTER_ITEM" = 1 ] || fail "obtaining copper_wire did not complete the inventory_changed criterion"
adv_reply "advancement revoke @s only $ADV" >/dev/null
adv_reply "recipe take @s createnewage:copper_wire_block" >/dev/null
ctl wait 2 >/dev/null
adv_reply "recipe give @s createnewage:copper_wire_block" >/dev/null
ctl wait 3 >/dev/null
AFTER_RECIPE=$(adv_marker ADVCRIT-recipe "execute if entity @s[advancements={$ADV={has_the_recipe=true}}] run say ADVCRIT-recipe")
echo "after recipe give: has_the_recipe=$AFTER_RECIPE (expected 1)"
[ "$AFTER_RECIPE" = 1 ] || fail "unlocking the recipe did not complete has_the_recipe (26.3 reads 'recipes', not the jar's 'recipe')"
echo "OK recipe advancements: all three grant, an unknown id is refused, the criteria trigger"
ctl command "clear @s" >/dev/null 2>&1 || true

echo "== electrical connector: place, exact readback, wrench mode =="
cna_failures=0
note_fail() { echo "FAIL: $*" >&2; cna_failures=$((cna_failures + 1)); }
# The connector's outline is a short post (`shapes`, upstream's own boxes), so
# it is placed at eye level (y=101 over the floor at y=99): a block at the
# player's feet is below every ray from the eye, and ctl aims at outline faces.
setblock "3 101 0 createnewage:electrical_connector[facing=up,mode=inert]"
ctl wait 10 >/dev/null
got_state=$(state_at 3 101 0)
echo "connector at 3,101,0: '$got_state'"
[ "$got_state" = "createnewage:electrical_connector[facing=up,mode=inert]" ] \
    || note_fail "expected createnewage:electrical_connector[facing=up,mode=inert], got: '$got_state'"
ctl command "gamemode creative" >/dev/null 2>&1 || true
ctl command "clear @s" >/dev/null 2>&1 || true
ctl command "execute in minecraft:the_end run tp @s 3.5 100 1.5" >/dev/null
ctl wait 10 >/dev/null
ctl give create_reborn:wrench 1 >/dev/null
ctl select create_reborn:wrench >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
echo "inventory after select: $(ctl inventory 2>/dev/null | head -c 400)"
ctl look-at-block 3 101 0 >/dev/null 2>&1 || true
wrench_reply=$(ctl interact 3 101 0 2>&1 || true)
echo "wrench interact reply: $(echo "$wrench_reply" | head -c 400)"
ctl wait 5 >/dev/null
got_state=$(state_at 3 101 0)
echo "connector after wrench: '$got_state'"
if [ "$got_state" != "createnewage:electrical_connector[facing=up,mode=pull]" ]; then
    note_fail "the wrench did not cycle the mode to pull: '$got_state'"
    wrench_reply=$(ctl interact 3 101 0 --sneak 2>&1 || true)
    echo "sneak wrench interact reply: $(echo "$wrench_reply" | head -c 400)"
    ctl wait 5 >/dev/null
    got_state=$(state_at 3 101 0)
    echo "connector after sneak wrench: '$got_state'"
fi
if [ "$got_state" = "createnewage:electrical_connector[facing=up,mode=pull]" ]; then
    ctl interact 3 101 0 >/dev/null 2>&1 || true
    ctl wait 5 >/dev/null
    got_state=$(state_at 3 101 0)
    echo "connector after second wrench: '$got_state'"
    [ "$got_state" = "createnewage:electrical_connector[facing=up,mode=inert]" ] \
        || note_fail "the wrench did not cycle the mode back to inert: '$got_state'"
fi

echo "== connector loot: a pickaxe breaks it and drops exactly one =="
ctl command "gamemode survival" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
ctl command "clear @s" >/dev/null 2>&1 || true
setblock "3 101 0 minecraft:air"
setblock "3 101 0 createnewage:electrical_connector[facing=up,mode=inert]"
ctl command "execute in minecraft:the_end run tp @s 3.5 100 1.5" >/dev/null
ctl wait 5 >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl look-at-block 3 101 0 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 3 101 0 2>/dev/null || true)
echo "connector break reply: $(echo "$broken" | head -c 400)"
dropped=$(echo "$broken" | jq -r '.drops["createnewage:electrical_connector"] // 0' 2>/dev/null || echo 0)
echo "electrical_connector drops: $dropped"
[ "$dropped" = "1" ] || fail "expected exactly 1 electrical_connector drop, observed=$dropped"
ctl wait 20 >/dev/null
# The drop lands at the block the player broke (one block above the feet); walk
# over it to pick it up, as the magnet phase does by standing on the block.
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
connectors=$(count_item createnewage:electrical_connector)
echo "electrical_connector items after the pickaxe break: $connectors"
[ "$connectors" = "1" ] || fail "expected exactly 1 electrical_connector picked up after the break, observed=$connectors"

echo "== wire links: two connectors joined by a copper wire report one path =="
ctl command "gamemode creative" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
for x in 5 7 9 11; do setblock "$x 101 0 createnewage:electrical_connector[facing=up,mode=inert]"; done
ctl wait 10 >/dev/null
ctl command "clear @s" >/dev/null 2>&1 || true
ctl give createnewage:copper_wire 2 >/dev/null
ctl wait 3 >/dev/null
ctl select createnewage:copper_wire >/dev/null 2>&1 || true
ctl command "execute in minecraft:the_end run tp @s 6.5 100 1.5" >/dev/null
ctl wait 10 >/dev/null
ctl look-at-block 5 101 0 >/dev/null 2>&1 || true
click_one=$(ctl interact 5 101 0 2>&1 || true)
echo "wire click 1 reply: $(echo "$click_one" | head -c 300)"
ctl wait 5 >/dev/null
ctl look-at-block 7 101 0 >/dev/null 2>&1 || true
click_two=$(ctl interact 7 101 0 2>&1 || true)
echo "wire click 2 reply: $(echo "$click_two" | head -c 300)"
ctl wait 5 >/dev/null
link_reply=$(ask "createnewage" "createnewage connector paths 5 101 0 7 101 0")
echo "command [paths 5 -> 7] -> $link_reply"
case "$link_reply" in *"paths=1"*) ;; *) note_fail "the linked pair did not report one path: $link_reply" ;; esac
case "$link_reply" in *"conductivity=1024"*) ;; *) note_fail "the linked pair did not carry copper conductivity: $link_reply" ;; esac
reverse_reply=$(ask "createnewage" "createnewage connector paths 7 101 0 5 101 0")
echo "command [paths 7 -> 5] -> $reverse_reply"
case "$reverse_reply" in *"paths=1"*) ;; *) note_fail "the reverse direction did not report one path: $reverse_reply" ;; esac
none_reply=$(ask "createnewage" "createnewage connector paths 9 101 0 11 101 0")
echo "command [paths 9 -> 11] -> $none_reply"
case "$none_reply" in *"paths=0"*) ;; *) note_fail "the unlinked pair reported a path: $none_reply" ;; esac
[ "$cna_failures" = 0 ] || fail "the connector phases failed ($cna_failures): see the FAIL lines above"
echo "OK connector places, reads back exactly, the wrench cycles inert<->pull, and the wire link reports one path (conductivity 1024, both directions) while an unlinked pair reports none"

echo "== carbon brushes + basic energiser: place, readback, tool tags, loot =="
cna_failures=0
setblock "4 100 0 createnewage:carbon_brushes"
setblock "4 100 1 createnewage:basic_energiser"
ctl wait 10 >/dev/null
brushes_state=$(state_at 4 100 0)
echo "carbon_brushes at 4,100,0: '$brushes_state'"
case "$brushes_state" in
    "createnewage:carbon_brushes[facing="*) echo "OK placed carbon_brushes state" ;;
    *) note_fail "expected a createnewage:carbon_brushes facing state at 4,100,0, got: '$brushes_state'" ;;
esac
energiser_state=$(state_at 4 100 1)
echo "basic_energiser at 4,100,1: '$energiser_state'"
case "$energiser_state" in
    "createnewage:basic_energiser[facing="*) echo "OK placed basic_energiser state" ;;
    *) note_fail "expected a createnewage:basic_energiser facing state at 4,100,1, got: '$energiser_state'" ;;
esac

# Upstream tool tags: both are in #minecraft:mineable/pickaxe; only the
# energiser is in #minecraft:mineable/axe (data/minecraft/tags/block/mineable/*).
for probe in \
    "mineable/pickaxe 4 100 0 CNA_TAG_PICK_BRUSHES" \
    "mineable/pickaxe 4 100 1 CNA_TAG_PICK_ENERGISER" \
    "mineable/axe 4 100 1 CNA_TAG_AXE_ENERGISER" \
    "mineable/axe 4 100 0 CNA_TAG_AXE_BRUSHES"; do
    read -r tag x y z marker <<< "$probe"
    ctl command "execute if block $x $y $z #minecraft:$tag run say $marker" >/dev/null
done
ctl wait 5 >/dev/null
messages=$(ctl messages 100 | jq -r '.chat[]')
for marker in CNA_TAG_PICK_BRUSHES CNA_TAG_PICK_ENERGISER CNA_TAG_AXE_ENERGISER; do
    echo "$messages" | grep -q "] $marker" || note_fail "$marker did not match, but the block is in that upstream tag"
done
if echo "$messages" | grep -q "] CNA_TAG_AXE_BRUSHES"; then
    note_fail "#minecraft:mineable/axe matched carbon_brushes, but upstream lists it under pickaxe only"
fi
echo "OK new block tool tags: brushes pickaxe; energiser pickaxe + axe"

echo "== new block loot: each drops exactly one of itself =="
ctl command "gamemode survival" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
ctl command "clear @s" >/dev/null 2>&1 || true
setblock "4 100 0 createnewage:carbon_brushes"
setblock "4 100 1 createnewage:basic_energiser"
ctl command "execute in minecraft:the_end run tp @s 4.5 101.0 0.5" >/dev/null
ctl wait 5 >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl look-at-block 4 100 0 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 4 100 0 2>/dev/null || true)
echo "carbon_brushes break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
dropped=$(echo "$broken" | jq -r '.drops["createnewage:carbon_brushes"] // 0' 2>/dev/null || echo 0)
[ "$dropped" = "1" ] || note_fail "expected exactly 1 carbon_brushes drop, observed=$dropped"
ctl wait 20 >/dev/null
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
brushes_items=$(count_item createnewage:carbon_brushes)
echo "carbon_brushes items after the pickaxe break: $brushes_items"
[ "$brushes_items" = "1" ] || note_fail "expected exactly 1 carbon_brushes picked up, observed=$brushes_items"

setblock "4 100 1 createnewage:basic_energiser"
ctl command "execute in minecraft:the_end run tp @s 4.5 101.0 1.5" >/dev/null
ctl wait 5 >/dev/null
ctl give minecraft:diamond_axe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_axe >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl look-at-block 4 100 1 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 4 100 1 2>/dev/null || true)
echo "basic_energiser break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
dropped=$(echo "$broken" | jq -r '.drops["createnewage:basic_energiser"] // 0' 2>/dev/null || echo 0)
[ "$dropped" = "1" ] || note_fail "expected exactly 1 basic_energiser drop, observed=$dropped"
ctl wait 20 >/dev/null
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
energiser_items=$(count_item createnewage:basic_energiser)
echo "basic_energiser items after the axe break: $energiser_items"
[ "$energiser_items" = "1" ] || note_fail "expected exactly 1 basic_energiser picked up, observed=$energiser_items"
ctl command "gamemode creative" >/dev/null 2>&1 || true
ctl command "clear @s" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
[ "$cna_failures" = 0 ] || fail "the carbon brushes / basic energiser phases failed ($cna_failures): see the FAIL lines above"
echo "OK carbon brushes and basic energiser place, read back their facing state, join their upstream tool tags, and drop exactly one of themselves"

echo "== magnetite block + thorium ore: place, readback, tool tags, loot =="
cna_failures=0
setblock "0 100 0 createnewage:magnetite_block"
setblock "0 100 1 createnewage:thorium_ore"
setblock "0 100 2 minecraft:dirt"
ctl wait 10 >/dev/null
mag_state=$(state_at 0 100 0)
echo "magnetite_block at 0,100,0: '$mag_state'"
[ "$mag_state" = "createnewage:magnetite_block" ] \
    || note_fail "expected createnewage:magnetite_block at 0,100,0, got: '$mag_state'"
ore_state=$(state_at 0 100 1)
echo "thorium_ore at 0,100,1: '$ore_state'"
[ "$ore_state" = "createnewage:thorium_ore" ] \
    || note_fail "expected createnewage:thorium_ore at 0,100,1, got: '$ore_state'"

# The magnet family tag carries the magnetite block (upstream
# tags/block/magnet.json lists every magnet).
ctl command "execute if block 0 100 0 #createnewage:magnet run say CNA_TAG_MAGNET_MAGNETITE" >/dev/null
# Tool tags: both blocks are pickaxe-mineable; only the ore needs an iron tool.
# Dirt is the pickaxe control (stone is itself in #minecraft:mineable/pickaxe).
for probe in \
    "mineable/pickaxe 0 100 0 CNA_TAG_PICK_MAGNETITE" \
    "mineable/pickaxe 0 100 1 CNA_TAG_PICK_THORIUM_ORE" \
    "needs_iron_tool 0 100 1 CNA_TAG_IRON_THORIUM_ORE" \
    "mineable/pickaxe 0 100 2 CNA_TAG_PICK_DIRT" \
    "needs_iron_tool 0 100 0 CNA_TAG_IRON_MAGNETITE"; do
    read -r tag x y z marker <<< "$probe"
    ctl command "execute if block $x $y $z #minecraft:$tag run say $marker" >/dev/null
done
ctl wait 5 >/dev/null
messages=$(ctl messages 200 | jq -r '.chat[]')
for marker in CNA_TAG_MAGNET_MAGNETITE CNA_TAG_PICK_MAGNETITE CNA_TAG_PICK_THORIUM_ORE CNA_TAG_IRON_THORIUM_ORE; do
    echo "$messages" | grep -q "] $marker" || note_fail "$marker did not match, but the block is in that upstream tag"
done
for marker in CNA_TAG_PICK_DIRT CNA_TAG_IRON_MAGNETITE; do
    if echo "$messages" | grep -q "] $marker"; then
        note_fail "$marker matched, but that block is not in the tag upstream"
    fi
done
echo "OK magnetite/thorium tool tags: both pickaxe; iron tool only for the ore; dirt and magnetite controls"

# Loot: a diamond pickaxe drops the magnetite block itself and one thorium from
# the ore; a silk-touch pickaxe drops the ore block instead of thorium.
ctl command "gamemode survival" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
ctl command "clear @s" >/dev/null 2>&1 || true
setblock "0 100 0 createnewage:magnetite_block"
ctl command "execute in minecraft:the_end run tp @s 0.5 101.0 0.5" >/dev/null
ctl wait 5 >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl look-at-block 0 100 0 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 0 100 0 2>/dev/null || true)
echo "magnetite break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
dropped=$(echo "$broken" | jq -r '.drops["createnewage:magnetite_block"] // 0' 2>/dev/null || echo 0)
[ "$dropped" = "1" ] || note_fail "expected exactly 1 magnetite_block drop, observed=$dropped"
ctl wait 20 >/dev/null
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
mag_items=$(count_item createnewage:magnetite_block)
echo "magnetite_block items after the pickaxe break: $mag_items"
[ "$mag_items" = "1" ] || note_fail "expected exactly 1 magnetite_block picked up, observed=$mag_items"

ctl command "clear @s" >/dev/null 2>&1 || true
setblock "0 100 1 createnewage:thorium_ore"
ctl command "execute in minecraft:the_end run tp @s 0.5 101.0 1.5" >/dev/null
ctl wait 5 >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl look-at-block 0 100 1 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 0 100 1 2>/dev/null || true)
echo "thorium ore break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
dropped=$(echo "$broken" | jq -r '.drops["createnewage:thorium"] // 0' 2>/dev/null || echo 0)
[ "$dropped" = "1" ] || note_fail "expected exactly 1 thorium drop, observed=$dropped"
ctl wait 20 >/dev/null
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
thorium_items=$(count_item createnewage:thorium)
echo "thorium items after the ore break: $thorium_items"
[ "$thorium_items" = "1" ] || note_fail "expected exactly 1 thorium picked up, observed=$thorium_items"

ctl command "clear @s" >/dev/null 2>&1 || true
setblock "0 100 1 createnewage:thorium_ore"
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
enchant_reply=$(ask "Enchanted" "enchant @s minecraft:silk_touch")
echo "enchant reply: $enchant_reply"
ctl wait 5 >/dev/null
ctl look-at-block 0 100 1 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 0 100 1 2>/dev/null || true)
echo "thorium ore silk-touch break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
dropped=$(echo "$broken" | jq -r '.drops["createnewage:thorium_ore"] // 0' 2>/dev/null || echo 0)
[ "$dropped" = "1" ] || note_fail "expected exactly 1 thorium_ore silk-touch drop, observed=$dropped"
ctl command "gamemode creative" >/dev/null 2>&1 || true
ctl command "clear @s" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
[ "$cna_failures" = 0 ] || fail "the magnetite / thorium ore phases failed ($cna_failures): see the FAIL lines above"
echo "OK magnetite block and thorium ore place, read back, join their upstream tool tags, and drop upstream's loot (thorium, or themselves with silk touch)"

echo "== remaining magnets: place, readback, magnet + pickaxe tags, self-drop loot =="
cna_failures=0
remaining=(createnewage:layered_magnet createnewage:fluxuated_magnetite createnewage:netherite_magnet)
setblock "0 100 0 createnewage:layered_magnet"
setblock "0 100 1 createnewage:fluxuated_magnetite"
setblock "0 100 2 createnewage:netherite_magnet"
setblock "0 100 3 minecraft:stone"
ctl wait 10 >/dev/null
for z in 0 1 2; do
    got_state=$(state_at 0 100 "$z")
    echo "at 0,100,$z: '$got_state'"
    [ "$got_state" = "${remaining[$z]}" ] \
        || note_fail "expected ${remaining[$z]} at 0,100,$z, got: '$got_state'"
done

# #createnewage:magnet carries every magnet (upstream tags/block|item/magnet.json);
# all three are pickaxe-mineable. Stone is the magnet-tag control (it is itself in
# #minecraft:mineable/pickaxe, so it cannot control that tag).
for z in 0 1 2; do
    ctl command "execute if block 0 100 $z #createnewage:magnet run say CNA_MAGNET_BLOCK_$z" >/dev/null
    ctl command "execute if block 0 100 $z #minecraft:mineable/pickaxe run say CNA_PICK_BLOCK_$z" >/dev/null
done
ctl command "execute if block 0 100 3 #createnewage:magnet run say CNA_MAGNET_STONE" >/dev/null
ctl wait 5 >/dev/null
messages=$(ctl messages 400 | jq -r '.chat[]')
for z in 0 1 2; do
    echo "$messages" | grep -q "] CNA_MAGNET_BLOCK_$z" || note_fail "#createnewage:magnet did not match ${remaining[$z]}"
    echo "$messages" | grep -q "] CNA_PICK_BLOCK_$z" || note_fail "#minecraft:mineable/pickaxe did not match ${remaining[$z]}"
done
if echo "$messages" | grep -q "] CNA_MAGNET_STONE"; then
    note_fail "#createnewage:magnet matched minecraft:stone"
fi
echo "OK magnet tags: every remaining magnet matches the block tag and pickaxe, stone does not"

# The item half of #createnewage:magnet: each block item matches in its hotbar
# slot; stone in the next slot is the control.
ctl command "clear @s" >/dev/null 2>&1 || true
for item in "${remaining[@]}"; do ctl give "$item" 1 >/dev/null; done
ctl give minecraft:stone 1 >/dev/null
ctl wait 5 >/dev/null
for slot in 0 1 2 3; do
    ctl command "execute as @p if items entity @s hotbar.$slot #createnewage:magnet run say CNA_MAGNET_ITEM_$slot" >/dev/null
done
ctl wait 5 >/dev/null
messages=$(ctl messages 500 | jq -r '.chat[]')
for slot in 0 1 2; do
    echo "$messages" | grep -q "] CNA_MAGNET_ITEM_$slot" || note_fail "the magnet item tag did not match hotbar.$slot"
done
if echo "$messages" | grep -q "] CNA_MAGNET_ITEM_3"; then
    note_fail "the magnet item tag matched the minecraft:stone item"
fi
echo "OK magnet item tag: every remaining magnet item matches, stone does not"

# Loot: a diamond pickaxe drops exactly one of each block, and it is picked up.
ctl command "gamemode survival" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
for z in 0 1 2; do
    item=${remaining[$z]}
    ctl command "clear @s" >/dev/null 2>&1 || true
    setblock "0 100 $z $item"
    ctl command "execute in minecraft:the_end run tp @s 0.5 101.0 $z.5" >/dev/null
    ctl wait 5 >/dev/null
    ctl give minecraft:diamond_pickaxe 1 >/dev/null
    ctl wait 3 >/dev/null
    ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
    ctl wait 3 >/dev/null
    ctl look-at-block 0 100 "$z" >/dev/null 2>&1 || true
    ctl wait 5 >/dev/null
    broken=$(ctl break 0 100 "$z" 2>/dev/null || true)
    echo "$item break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
    dropped=$(echo "$broken" | jq -r --arg id "$item" '.drops[$id] // 0' 2>/dev/null || echo 0)
    [ "$dropped" = "1" ] || note_fail "expected exactly 1 $item drop, observed=$dropped"
    ctl wait 20 >/dev/null
    ctl collect 8 >/dev/null 2>&1 || true
    ctl wait 20 >/dev/null
    got_items=$(count_item "$item")
    echo "$item items after the pickaxe break: $got_items"
    [ "$got_items" = "1" ] || note_fail "expected exactly 1 $item picked up, observed=$got_items"
done
ctl command "gamemode creative" >/dev/null 2>&1 || true
ctl command "clear @s" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
[ "$cna_failures" = 0 ] || fail "the remaining magnet phases failed ($cna_failures): see the FAIL lines above"
echo "OK the remaining magnets place, read back, join #createnewage:magnet (block and item) and #minecraft:mineable/pickaxe, and drop exactly one of themselves"

echo "== basic motor: place, exact facing readback, pickaxe tag, loot =="
cna_failures=0
# The motor is a DirectionalKineticBlock: six facing states on the end_rod
# template; up and north prove both axis shapes bind.
setblock "2 100 1 createnewage:basic_motor[facing=up]"
setblock "2 100 2 createnewage:basic_motor[facing=north]"
ctl wait 10 >/dev/null
got_state=$(state_at 2 100 1)
echo "basic_motor at 2,100,1: '$got_state'"
[ "$got_state" = "createnewage:basic_motor[facing=up]" ] \
    || note_fail "expected createnewage:basic_motor[facing=up], got: '$got_state'"
got_state=$(state_at 2 100 2)
echo "basic_motor at 2,100,2: '$got_state'"
[ "$got_state" = "createnewage:basic_motor[facing=north]" ] \
    || note_fail "expected createnewage:basic_motor[facing=north], got: '$got_state'"

# Tags: #minecraft:mineable/pickaxe carries it; the axe tag does not (upstream).
ctl command "execute if block 2 100 1 #minecraft:mineable/pickaxe run say CNA_MOTOR_PICK" >/dev/null
ctl command "execute if block 2 100 1 #minecraft:mineable/axe run say CNA_MOTOR_AXE" >/dev/null
ctl wait 5 >/dev/null
messages=$(ctl messages 60 | jq -r '.chat[]')
echo "$messages" | grep -q "] CNA_MOTOR_PICK" || note_fail "basic_motor did not match #minecraft:mineable/pickaxe"
if echo "$messages" | grep -q "] CNA_MOTOR_AXE"; then
    note_fail "basic_motor matched #minecraft:mineable/axe, but upstream tags only pickaxe"
fi
echo "OK basic motor tags: pickaxe matches, axe does not"

# Loot: a diamond pickaxe drops one motor; a bare hand breaks it with no drop
# (requiresCorrectToolForDrops).
ctl command "gamemode survival" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
ctl command "clear @s" >/dev/null 2>&1 || true
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3 >/dev/null
ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || true
ctl wait 3 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 2.5 101.0 1.5" >/dev/null
ctl wait 5 >/dev/null
ctl look-at-block 2 100 1 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
broken=$(ctl break 2 100 1 2>/dev/null || true)
echo "basic_motor pickaxe break reply: $(echo "$broken" | jq -c '{block, drops} // .' 2>/dev/null || echo "$broken")"
dropped=$(echo "$broken" | jq -r '.drops["createnewage:basic_motor"] // 0' 2>/dev/null || echo 0)
[ "$dropped" = "1" ] || note_fail "expected exactly 1 basic_motor drop, observed=$dropped"
ctl wait 20 >/dev/null
ctl collect 8 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
motor_items=$(count_item createnewage:basic_motor)
echo "basic_motor items after the pickaxe break: $motor_items"
[ "$motor_items" = "1" ] || note_fail "expected exactly 1 basic_motor picked up, observed=$motor_items"

ctl command "clear @s" >/dev/null 2>&1 || true
setblock "2 100 2 createnewage:basic_motor[facing=north]"
ctl command "execute in minecraft:the_end run tp @s 2.5 101.0 2.5" >/dev/null
ctl wait 5 >/dev/null
ctl look-at-block 2 100 2 >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
bare=$(ctl break 2 100 2 --timeout 120 2>/dev/null || true)
echo "basic_motor bare-hand break reply: $(echo "$bare" | jq -c '{block, drops} // .' 2>/dev/null || echo "$bare")"
ctl wait 40 >/dev/null
left=$(count_item createnewage:basic_motor)
after=$(block_at 2 100 2)
echo "after bare-hand break: block='$after' basic_motor items=$left"
[ "$after" = "minecraft:air" ] || note_fail "the bare-hand control did not break the motor (block=$after)"
[ "$left" = "0" ] || note_fail "a bare hand dropped a basic_motor ($left), but the block requires a tool"
ctl command "gamemode creative" >/dev/null 2>&1 || true
ctl command "clear @s" >/dev/null 2>&1 || true
ctl wait 5 >/dev/null
[ "$cna_failures" = 0 ] || fail "the basic motor phases failed ($cna_failures): see the FAIL lines above"
echo "OK basic motor places with both facings, joins the pickaxe tag only, drops itself to a pickaxe and nothing to a bare hand"

motor_kinetic_phase 16.0

echo "== screenshot (same run, offscreen) =="
setblock "0 100 0 createnewage:redstone_magnet"
setblock "1 100 0 createnewage:copper_wire_block"
setblock "2 100 0 createnewage:electrical_connector[facing=up,mode=pull]"
setblock "3 100 0 createnewage:carbon_brushes"
setblock "4 100 0 createnewage:basic_energiser"
setblock "5 100 0 createnewage:magnetite_block"
setblock "6 100 0 createnewage:thorium_ore"
setblock "7 100 0 createnewage:layered_magnet"
setblock "8 100 0 createnewage:fluxuated_magnetite"
setblock "9 100 0 createnewage:netherite_magnet"
setblock "10 100 0 createnewage:basic_motor[facing=up]"
ctl command "execute in minecraft:the_end run tp @s 7.5 101.0 2.5" >/dev/null
ctl look-at-block 9 100 0 >/dev/null 2>&1 || true
ctl wait 10 >/dev/null
ctl screenshot "$SHOT_DIR/magnet-and-wire.png" >/dev/null 2>&1 || echo "screenshot command failed (parsed states above remain primary)"
if [ -f "$SHOT_DIR/magnet-and-wire.png" ]; then
    sha256sum "$SHOT_DIR/magnet-and-wire.png"
    echo "SHOT:$SHOT_DIR/magnet-and-wire.png"
fi

echo "PASS: createnewage content (craft + consume, place+readback, magnet tags, loot, requires_tool, unknown refused, wire tool tags, recipe advancements, connector place/wrench/loot, wire-link paths, brushes/energiser craft/place/tags/loot, magnetite/thorium ore place/tags/loot/silk touch, remaining magnets place/tags/self-drop, basic motor facings/tags/loot, motor kinetic source 0.0/16.0)"
exit 0
