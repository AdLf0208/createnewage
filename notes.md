# Create New Age — port notes (slice 1: copper wire family, 0.1.0)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

- **Class / tier (ledger):** `content` / `machines` (add-on; sorts after core).
  Slice 1 is the smallest standalone subset inside that tier: one wire block
  family, place/craft/loot only. No energy network, no motors, no reactor.
- **Approach (pin `docs/modpacks.md`):** agent port; registries content on a
  vanilla template + pure `src/runtime.rs` recipe rules + empty native glue.
  Parent binding is gated per part below (wiring correction, owner 2026-12-16:
  parent ids are our `create_reborn:` ids only, never upstream `create:`).
- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110 (released,
  direct native-build), Minecraft 26.3.
- **Licence:** BSD-3-Clause, rank 0 — read from the jar (gate log):
  `META-INF/neoforge.mods.toml` `license="BSD-3-Clause"`, Modrinth project
  FTeXqI9v BSD-3-Clause, upstream `LICENSE` (gitlab master): "Copyright (c)
  2023 Antarctic Gardens … Redistribution and use in source and binary forms,
  with or without modification, are permitted provided that … (1) … retain
  the above copyright notice … (2) … reproduce the above copyright notice …
  (3) The name of the author may not be used to endorse …". No code/assets
  split: BSD-3 covers assets too, so carrying would be permitted with notice;
  this port regenerates every asset anyway — jar-derived asset byte count
  **0** (provenance.log: 3 generated PNGs, 0 identical to the jar's 87 PNGs).
  Jar `ports/_shared/licence-cache/create-new-age-1.2.0+neoforge-mc1.21.1.jar`,
  sha256 `a217ea21ccc8364e99d86777e519436bc7c94516df9737ad0103047e48a44717`.
  Upstream BSD LICENSE ships in the port root.
- **Gates (before scaffold):** ledger row added, then
  `licence-gate.py createnewage` exit 0, `dispatch-gate.py createnewage`
  exit 0. `precheck-mod.py` exit 3 (its audit csv has no jar row yet and it
  still keys the parent as upstream `create`; the jar licence was read here
  and the parent is `create_reborn` per the wiring correction). Registry:
  `mods/createnewage.toml` and `mods/create_new_age.toml` both 404 on main.
  Full log: `ports/_shared/evidence/createnewage/gate-first.log`.
- **Author repo:** `gh repo view AdLf0208/createnewage` → does not exist.
  Tier G skipped (no-repo); hosted leg `blocked(no author repo)`; licensed
  local fallback (no-repo form) used and stated honestly. No repo created.

## Upstream census (jar 1.2.0+mc1.21.1, 778 entries, inventory only)

36 blocks (= lang block keys): advanced_energiser, advanced_motor,
advanced_motor_extension, advanced_solar_heating_plate, basic_energiser,
basic_motor, basic_motor_extension, basic_solar_heating_plate, carbon_brushes,
copper_wire_block, corium, electrical_connector, fluxuated_magnetite,
generator_coil, heat_pipe, heat_pump, heater, lamp_post, layered_magnet,
magnetite_block, netherite_magnet, overcharged_diamond_wire_block,
overcharged_golden_wire_block, overcharged_iron_wire_block, reactor_casing,
reactor_fuel_acceptor, reactor_glass, reactor_heat_vent, reactor_rod,
redstone_magnet, reinforced_energiser, reinforced_motor, solid_corium,
stirling_engine, street_light, thorium_ore.
17 items: blank_circuit, copper_circuit, copper_wire,
incomplete_enchanted_golden_apple, incomplete_fuel, incomplete_reactor_casing,
incomplete_wire, nuclear_fuel, overcharged_diamond, overcharged_diamond_wire,
overcharged_gold, overcharged_golden_sheet, overcharged_iron,
overcharged_iron_sheet, overcharged_iron_wire, radioactive_thorium, thorium.
Real recipes 55: 16 self+vanilla only, 22 involve upstream `create:` parent
machines/ingredients, rest involve `c:` tags; machine types include
compacting/crushing/cutting/deploying/mechanical_crafting/mixing/pressing/
sequenced_assembly and the mod's own `energising`. No upstream clone was
needed (jar census + recipe JSON ids only); nothing to delete.

## Parent-binding table (wiring rule: `create_reborn:` ids only)

> **Superseded in part 2026-12-19** by the Slice 3 audit section below: this table
> was measured before later `create_reborn` slices landed. Several rows name
> createnewage's *own* blocks (`electrical_connector`, `stirling_engine`, the
> energiser) as if they were parent surface; the audit re-measured every row. Read
> the audit table for current verdicts.

Parent `ports/create_reborn` slice 1 landed exactly: `create_reborn:creative_motor`,
`create_reborn:shaft`, `create_reborn:cogwheel` (+ shaft recipe). Nothing else.

| Part (upstream) | Binding in our ids | Verdict |
|---|---|---|
| copper_wire_block + copper_wire | (none needed — recipes reference only self ids) | **landed** (slice-1 subset below) |
| wire energy behaviour (connecting, wire messages) | `create_reborn:electrical_connector` | blocked(parent-surface: create_reborn:electrical_connector) |
| copper_wire acquisition (cutting copper plate) | `create_reborn:copper_plate` | blocked(parent-surface: create_reborn:copper_plate) |
| electrical_connector (needs andesite alloy) | `create_reborn:andesite_alloy` | blocked(parent-surface: create_reborn:andesite_alloy) |
| basic_motor / basic_energiser (casing + shaft) | `create_reborn:shaft` binds; casing missing | blocked(parent-surface: create_reborn:andesite_casing) |
| advanced/reinforced motors, energisers | `create_reborn:brass_casing`, energising machine | blocked(parent-surface: create_reborn:brass_casing) |
| generator_coil, carbon_brushes, lamp_post | `create_reborn:andesite_alloy_block` / `create_reborn:andesite_alloy` | blocked(parent-surface: create_reborn:andesite_alloy_block) |
| stirling_engine | `create_reborn:shaft` binds; engine block missing | blocked(parent-surface: create_reborn:stirling_engine) |
| heater, heat_pump | `create_reborn:empty_blaze_burner` | blocked(parent-surface: create_reborn:empty_blaze_burner) |
| reactor family (casing/rod/glass/vents/fuel) | `create_reborn:andesite_funnel`, sequenced assembly | blocked(parent-surface: create_reborn:andesite_funnel) |
| overcharged_* (energising), sheets (pressing), circuits (deploying/compacting), mechanical crafting | `create_reborn:energiser` / `create_reborn:mechanical_press` / `create_reborn:deployer` | blocked(parent-surface: create_reborn:mechanical_press) |
| layered/netherite/fluxuated magnets, overcharged wire blocks, street_light | via energised items / `create_reborn:electrical_connector` | blocked(parent-surface: create_reborn:electrical_connector) |
| redstone_magnet | vanilla-expressible recipe, no parent needed | not ported — slice-1 scope (one family) |

## Slice 1 subset (landed)

- `createnewage:copper_wire_block` — template `minecraft:copper_block`,
  `requires_tool=false` (upstream loot table has no tool condition; with
  `true`, Horizon drops nothing bare-handed — measured in e2e), drop-self loot.
- `createnewage:copper_wire` — standalone item on `minecraft:copper_ingot` template.
- Recipes (vanilla types, upstream shapes verbatim): shaped 2x2
  4×copper_wire → 1×copper_wire_block; shapeless 1×block → 4×copper_wire.
- `src/runtime.rs` pins the same counts as pure rules (TDD red first:
  `cna-red.log` 2 failed on the stub, green after implementation).
- Cutting copper_wire from copper plate is NOT shipped (no vanilla recipe
  upstream; blocked above). In play, wires come from uncrafting a block or
  creative/give until the parent cutting surface lands.

## Coverage (jar family → status)

| Family | Status |
|---|---|
| copper_wire_block (1) | tested — craft/place/readback/loot in e2e; tool tags (`mineable/axe`, `mineable/pickaxe`, `needs_stone_tool`) tested in slice 8 |
| copper_wire item (1) | tested — given, consumed by craft, produced by uncraft (exact counts) |
| copper_wire_block + copper_wire recipes (2 of 55) | tested — crafting table, output + consumption parsed |
| recipe advancements (3 of the jar's 34) | tested in slice 8 — all three grant by id, an unknown id is refused, the wire-block advancement's criteria trigger from gameplay; the other 31 belong to unported recipes |
| redstone_magnet | tested in slice 2 — place/readback, recipe 2× with consumption, pickaxe/bare-hand loot, block+item tag (see below) |
| electrical_connector + wire energy network (1 block) | tested in slice 10 for the block family (place/readback `facing=up,mode=inert`, recipe 2× with consumption, wrench `inert<->pull`, pickaxe loot 1, copper-wire link `paths=1 conductivity=1024` both directions, unlinked control `paths=0`); the energy-flow half stays blocked(kinetic-source: create_reborn:kinetic_network_join) — nothing feeds it and no readout exposes an energy buffer |
| motors basic/advanced/reinforced + extensions (7), energisers (3), generator_coil, carbon_brushes, stirling_engine | the `basic_motor` kinetic source half is tested in Slice 17 (a `horizon:kinetic` generating shaft node: 0.0 dry / 16.0 charged at 32 SU, `/createnewage motor charge|readout`, SELFTEST inversion EXIT:1); its block half is tested in Slice 16; `carbon_brushes`/`basic_energiser` block halves are tested in Slice 12 and the other motors/energisers' block halves stay `blocked(dependency: overcharged items / copper_circuit)`; the kinetic/energy behaviour of the energisers, generator_coil and Stirling engine stays `blocked(parent-surface: create_reborn:kinetic_network_join)` (the parent's own network is unreachable from a foreign mod; the port's own `horizon:kinetic` source does not join it) |
| carbon_brushes + basic_energiser block halves (2 blocks, 2 recipes, 2 advancements) | tested in Slice 12 — craft with consumption (brushes AAA/CSC/AAA, energiser shapeless), one ingredient short / lone casing empty controls, place/readback `facing`, pickaxe (both) and axe (energiser) tag membership, self-drop loot with the pickaxe and the axe; the kinetic/energy behaviour stays blocked(parent-surface: create_reborn:kinetic_network_join) |
| heater | blocked(parent-item: create_reborn:empty_blaze_burner) + blocked(dependency: createnewage:overcharged_iron) |
| heat_pipe | blocked(ingredient: c:plates/copper, c:nuggets/zinc — no member at 7ec3f5b) |
| heat_pump | blocked(dependency: createnewage:heat_pipe, createnewage:thorium) |
| basic/advanced solar heating plate | blocked(dependency: createnewage:heat_pipe) |
| reactor casing/glass/rod/heat_vent/fuel_acceptor, corium, solid_corium, nuclear_fuel, incomplete_fuel, incomplete_reactor_casing | blocked(parent-recipe-type: create:sequenced_assembly) + blocked(parent-item: create_reborn:andesite_funnel) |
| overcharged_iron/gold/diamond, overcharged sheet/wire variants, overcharged wire blocks, blank_circuit, copper_circuit, incomplete_wire, incomplete_enchanted_golden_apple | blocked(parent-recipe-type: create:pressing / deploying / compacting / sequenced_assembly; energising is ours but needs the kinetic join) |
| fluxuated_magnetite, layered_magnet, netherite_magnet | tested in Slice 15 for the block half (place/readback, `#createnewage:magnet` block+item, `#minecraft:mineable/pickaxe`, self-drop loot, forces 8/4/24 in runtime); their recipes stay blocked(dependency: createnewage:overcharged_iron / overcharged_gold / overcharged_diamond) and the generator-coil force read stays blocked(parent-surface: create_reborn:kinetic_network_join) |
| magnetite_block, thorium_ore (blocks + thorium item) | tested in Slice 14 — place/readback, `#createnewage:magnet` (magnetite), `#minecraft:mineable/pickaxe` (both), `#minecraft:needs_iron_tool` (the ore only), self-drop/thorium/silk-touch loot; their **worldgen** stays blocked(placement-modifier: create:config_filter) — the configured features are vanilla `minecraft:ore` and the `neoforge:add_features` biome modifiers are supported, but both placed features end in `create:config_filter` and the pin has no placement-modifier registration (Slice 4 audit) |
| thorium | item registered and dropped by thorium_ore in Slice 14; its own recipe is blocked(parent-recipe-type: create:mixing) |
| radioactive_thorium | blocked(parent-recipe-type: create:crushing) |
| lamp_post | blocked(ingredient: c:plates/iron — no member at 7ec3f5b) |
| street_light | blocked(dependency: createnewage:electrical_connector; ingredient: c:plates/iron) |

## Verification (local fallback, no-repo form; logs in evidence/createnewage/)

- Unit: `cargo test --offline` 5 passed (`cna-green.log`); clippy `-D warnings`
  exit 0; `cargo fmt --check` exit 0. TDD red: `cna-red.log` (2 failed, stub).
- Package: `cargo horizon-mod build` + copy to port root (duty x2, identical
  sha256), `check` exit 0, `fits --build 7ec3f5b` "made for".
  `createnewage.hmod` sha256 `4d66c359cd371fd71250d2496ba7e6564c38b8ab84639ee854b6787773df419e`
  (rebuilt after the README edit; README is inert package metadata — the e2e
  legs ran on identical content/code bytes).
- Game: released launcher 0.2.110 `native-build` direct
  (`native-7ec3f5b-b4d3e977df39`), hard-link export to the e2e cache;
  `tools/e2e.sh` default leg **PASS + EXIT:0** (`e2e-default.log`):
  unknown id refused; crafting table 4 wires → block slot 200 exact, take →
  `copper_wire_block=1 copper_wire=0`; 3-wire control empty; uncraft →
  4 wires; place readback `createnewage:copper_wire_block`; survival break
  drops `{createnewage:copper_wire_block: 1}`, inventory exactly 1 after clear.
- SELFTEST leg: **FAIL EXIT:1** naming observed
  `1 createnewage:copper_wire_block` (`e2e-selftest.log`).
- Control leg (unmodded shared game, EXPECT_MOD=0): ids unknown, EXIT:0
  (`e2e-control.log`).
- Screenshot inside the default run: read-opened (block face + target outline
  centre frame, pickaxe in hand — agrees with parsed states), sha256
  `3bb8d615ee816a82e98df48a69c974c8838a64c18a9c9529179a669a42d6d918`,
  verdict in `shots-verdict.txt`, PNG deleted locally.

## Slice 2 (0.1.1): redstone magnet family

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 8b55c7e44e9cf0512337f236b39e4358fa433b38d0fd4c82fcb5712a7482ebfb, 7cae776000d7496ef8fdfe733bdcb1d4465d9d2a52ed05501dd16e35fc5211b4, verdict recorded, PNGs deleted
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full); single backend: no other backend tried

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
  Registry `main` has `mods/createnewage.toml` with only version **0.1.0**
  (merged 2026-12-16) and no open `submit/createnewage-*` PR, so this slice is
  **0.1.1** (`gh api contents/mods/createnewage.toml?ref=main`, `gh pr list`).
  Never published from this slice.
- **Jar re-derived at the gate** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`,
  sha256 `a217ea21…4717`): the magnet family is
  `assets/create_new_age/blockstates|models/{block,item}/redstone_magnet.json`,
  `textures/block/redstone_magnet.png` (+ `_connected.png`, client CT),
  `recipe/shaped/redstone_magnet.json`, `loot_table/blocks/redstone_magnet.json`,
  `tags/{block,item}/magnet.json`, `tags/block/magnet/force_4.json`,
  `advancement/recipes/misc/shaped/redstone_magnet.json`, and the lang keys
  `block.create_new_age.redstone_magnet` + `create.tooltip.create_new_age.magnetic_force`.
- **Carried** (regenerated namespace `createnewage:`):
  - block `createnewage:redstone_magnet` on the `minecraft:stone` template,
    hardness 5.0, explosion resistance 7.0, `requires_tool=true` (upstream
    `requiresCorrectToolForDrops`), stone sounds; item generated from the block;
  - blockstate, full-cube model, item definition and a procedurally generated
    16×16 texture (`tools/gen_assets.py`, `--check` clean; 0 jar-derived bytes);
  - shaped recipe `NNN/NRN/NNN` with `#c:nuggets/iron` + `#c:storage_blocks/redstone`
    → **2** magnets (upstream `result.count = 2`); the two `c:` tags are declared by
    the port (26.3 ships no conventional tags) with `minecraft:iron_nugget` /
    `minecraft:redstone_block`;
  - self-drop loot table with `survives_explosion`; `#createnewage:magnet`
    block and item tags; `#minecraft:mineable/pickaxe`;
  - lang `block.createnewage.redstone_magnet = "Redstone Magnet"` and the magnet
    added to the existing creative tab.
- **Behaviour:** upstream `ImplementedMagnetBlock.simple(2)`: the block is inert by
  itself; `IMagneticBlock.getStrength()` is read by the generator coil
  (`GeneratorCoilBlockEntity.calculateStressApplied`, a ring of 12 positions two
  blocks out). The coil is a Create kinetic block entity and is **not ported**, so
  in game the observable half is the tag membership + tool-gated drops; the force
  and the ring sum are pinned in `src/runtime.rs` (`magnetic_force` = 2 for the
  magnet, 0 otherwise; `coil_magnet_stress` sums the ring).
- **TDD red, hosted:** run **50204003799** (groundbox, red commit `01bd487`):
  ladder failure `EXIT:101`, `6 passed; 3 failed` — exactly the three magnet tests
  (`left: 0, right: 2/6/24`), e2e job **skipped** by the `needs: ladder` gate.
  (A first dispatch on sengi, run 50198055134, never started and was superseded by
  the groundbox re-dispatch for queue placement; conclusion `cancelled`.)
- **TDD green, hosted:** run **50206695160** (groundbox, branch head `3ea36aa`; an
  earlier green run **50204656928** at `e4355c9` was superseded because the README
  is embedded in the package and `prepare` copies only the code subset, so the
  updated README was committed to the test branch and the pipeline re-run):
  ladder success — `cargo fmt --check EXIT:0`, clippy `0 warning(s)` `EXIT:0`,
  `9 passed` unit tests; package build **×2 byte-identical** (13,326 B, sha256
  `7c46abfacd318d164bdf2e049c33070f75414c176429f1f57e806b3f73441ff9`),
  `cargo horizon-mod check EXIT:0`, `fits --build 7ec3f5b… EXIT:0`.
  e2e success: default leg **PASS + EXIT:0**, inverted SELFTEST leg **FAIL + EXIT:1**
  (`FAIL: SELFTEST inverted craft assertion (selftest, must fail): expected empty
  result, observed 1 createnewage:copper_wire_block`).
- **In-game assertions (default leg, same run; parsed replies in `e2e-human.log`):**
  unknown id refused; 8 nuggets + 1 redstone block → `{count:2,
  item:createnewage:redstone_magnet, slot:200}` and after take
  `redstone_magnet=2 iron_nugget=0 redstone_block=0`; 7 nuggets → `null`;
  place/readback `createnewage:redstone_magnet` at 1,100,0; `#createnewage:magnet`
  matches the magnet block and item and not `minecraft:stone`; pickaxe break drops
  `{createnewage:redstone_magnet:1}`; bare-hand break turns the block to air with
  `drops:{}` (requires_tool is real).
- **Screenshot (same default run, `--offscreen`):** two frames were read-open.
  Run 50204656928's frame (`magnet-and-wire.png`, sha256 `8b55c7e4…ebfb`) showed
  the magnet cube with its red U-face beside the copper wire block in The End,
  agreeing with the parsed place readback. Run 50206695160's frame (sha256
  `7cae7760…11b4`) is **inconclusive**: the crosshair sits on a mottled
  purple-grey wall face and the copper wire block is not in frame (the magnet's
  red-striped face appears beside the player's arm), so it does **not** visually
  confirm the placement even though the same run's parsed assertions read both
  ids back exactly. Only README bytes differ between the runs, so this is a
  camera/terrain nondeterminism in the harness, recorded as a discrepancy, not a
  content change. Verdicts in each run's `shots-verdict.txt`; PNGs deleted.
- **Package:** delivered `createnewage.hmod` **13,326 B**, sha256
  `7c46abfacd318d164bdf2e049c33070f75414c176429f1f57e806b3f73441ff9`, deployed by
  `gh-slice.sh mirror` from `hmod-package-50206695160`.
- **Coverage:** redstone_magnet family `tested`; the other magnets
  (`magnetite_block`, `layered_magnet`, `fluxuated_magnetite`, `netherite_magnet`)
  and `minecraft:respawn_anchor` in the upstream tags are **not ported** (later
  slices; their recipes need the parent energising/overcharged surfaces) and the
  upstream `force_4` tag is not carried yet; the generator-coil force read is
  `blocked(parent-surface: create_reborn kinetic generator coil)`.
- **Upstream client-only parts not ported:** connected-texture sprite shift and
  the magnetic-force tooltip (`appendHoverText`) are client rendering/UI with no
  content surface at this pin.

## Slice 3 (audit at 7ec3f5b, 2026-12-19): gap re-measurement, no version

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

Visual: headless (evidence-only audit slice: no code change and no in-game leg, so no offscreen run was made), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only audit, no code change; last hosted evidence run 50206695160 stands)

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
  Registry `main`: newest record **0.1.1** (13,326 B, sha256 `7c46abfa…41ff9`) above
  0.1.0, and **no open `submit/createnewage-*` PR**. The delivered
  `createnewage.hmod` is 13,326 B `7c46abfa…41ff9` = the main 0.1.1 record;
  manifest and Cargo version 0.1.1. **No version was made**: the audit changed no
  product bytes.
- **What the parent now ships** (measured in `ports/create_reborn`):
  `create_reborn:andesite_alloy` (item), `create_reborn:andesite_casing` and
  `create_reborn:brass_casing` (blocks) - the three surfaces the old table called
  missing - plus the kinetic set (`shaft`, `cogwheel`, `creative_motor`,
  `hand_crank`, both water wheels, `millstone`, `encased_fan`, gearboxes, clutch,
  gearshift, speedometer, stressometer, sequenced gearshift, chain drive, belt,
  `metal_girder`). Still absent (0 files each): `electrical_connector`,
  `copper_plate`, `andesite_alloy_block`, `stirling_engine`, `empty_blaze_burner`,
  `andesite_funnel`, `mechanical_press`, `deployer`.
- **The exact kinetic blocker.** `create_reborn`'s solver reads only its own
  block-state ids (`src/lib.rs:179` `parse_state`, `:381` `read_live`, `:389`
  `parse_state(&text)`), so a foreign mod's block is never a kinetic node, and the
  parent has no `with_mod_block_entity` interop (0 hits in its `src/`). Every
  motor/energiser/coil/brush/stirling row records
  `blocked(parent-surface: create_reborn:kinetic_network_join)`.
- **Corrections to the old table** (it named our own blocks as parent surface):
  `electrical_connector`, `stirling_engine` and the energiser are createnewage's
  own ids; create_reborn has 0 files for each. The wire network is our own
  machines-tier work (jar classes `ElectricalNetwork`, `EnergyBlockEntity`,
  `NetworkEnergyStorage`, `NetworkPathManager`), with no in-game energy source to
  feed it, so its leg stays `blocked(kinetic-source)`.
- **c: tag members.** At 7ec3f5b the prepared 26.3 resources ship only the
  `minecraft` namespace, so every `c:` tag is the port's own declaration.
  `c:plates/iron`, `c:plates/copper`, `c:nuggets/zinc` and `c:nuggets/copper` have
  no vanilla item to declare; rows needing them are blocked on the tag, not on a
  parent block.
- **create: recipe machines.** create_reborn registers none of the mod's machine
  recipe types (`pressing`, `deploying`, `compacting`, `mixing`, `cutting`,
  `sequenced_assembly`, `mechanical_crafting`). The pin can carry a mod's own
  recipe type (`register_recipe_type`, SDK `parts/crafting_recipes.rs:4`), so
  `energising` is ours to write - but its machine still needs the kinetic join.
- **Worldgen rows.** `magnetite_block` has no recipe at all (configured/placed
  feature + `neoforge/biome_modifier`); its placed feature ends with
  `create:config_filter`, and create_reborn has no worldgen placement modifiers
  (0 files, no `data/create_reborn/worldgen`). `thorium_ore` is the same kind of
  carry. Neither is ported yet.
- **No hosted run was dispatched** for this audit: there is no code change to
  build, and the standing hosted evidence (run 50206695160, package 13,326 B
  `7c46abfa…`) is unchanged. Audit evidence with every command and its output:
  `ports/_shared/evidence/createnewage/audit-7ec3f5b.log`.
- **Top-up re-verification (2026-12-19 01:13Z, this dispatch):** every gate and
  measurement above was re-run read-only and reproduced: licence-gate 0,
  dispatch-gate 0, registry `main` still 0.1.1 (13,326 B `7c46abfa…41ff9`) over
  0.1.0 with no open `submit/createnewage-*` PR, delivered `.hmod` unchanged,
  jar census unchanged (778 entries, 55 `data/create_new_age/recipe` JSONs),
  prepared resources still only the `minecraft` namespace, and exact-id greps
  of `ports/create_reborn` still find 0 files for `electrical_connector`,
  `copper_plate`, `andesite_alloy_block`, `stirling_engine`,
  `empty_blaze_burner`, `andesite_funnel` and `mechanical_press` (while
  `andesite_alloy`, `andesite_casing` and `brass_casing` are present) and no
  `with_mod_block_entity` interop. No newly expressible family, so no version
  and no code change. Log:
  `ports/_shared/evidence/createnewage/audit-7ec3f5b-topup.log`.

## Slice 4 (audit at 7ec3f5b, 2026-12-19): top-up gap re-measurement, no version

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

Visual: headless (evidence-only audit slice: no code change and no in-game leg, so no offscreen run was made), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only audit, no code change; last hosted evidence run 50206695160 stands)

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
- **Registry / PR state:** `mods/createnewage.toml` on `main` carries **0.1.1**
  (13,326 B, sha256 `7c46abfa…41ff9`) above 0.1.0, and there is **no open
  `submit/createnewage-*` PR** (`gh pr list` `[]`). The REST contents read was
  rate-limited on the re-check (HTTP 403); the same read succeeded at the start
  of this session, and the GraphQL PR list stayed green. Nothing published.
- **Delivered package:** `ports/createnewage/createnewage.hmod` 13,326 B
  `7c46abfa…41ff9`, 34 entries; manifest and Cargo version 0.1.1. Unchanged by
  this slice, no bump.
- **Jar census** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`, sha256
  `a217ea21…4717`): 778 entries; 36 blockstates, 54 item models, 55 recipe
  JSONs, 36 loot tables, 34 recipe advancements. Recipes: 27 shaped + 6
  shapeless vanilla-type, 22 Create/machine typed (energising 6, sequenced
  assembly 4, cutting 3, mechanical crafting 3, pressing 2, compacting 1,
  crushing 1, deploying 1, mixing 1).
- **Parent surface re-measured** (`ports/create_reborn`, excluding
  `.horizon/`/`target/`): present `andesite_alloy` (13 files), `andesite_casing`
  (17), `brass_casing` (10), `shaft` (50), `cogwheel` (44); absent
  `electrical_connector`, `copper_plate`, `andesite_alloy_block`,
  `stirling_engine`, `empty_blaze_burner`, `andesite_funnel`, `brass_funnel`,
  `mechanical_press` (0 files each; `deployer` appears only in its notes).
- **Kinetic join:** still absent. `create_reborn`'s solver reads only its own
  state ids (`src/lib.rs:179` `parse_state`), has 0 `with_mod_block_entity`
  interop, and keeps no saved block-entity compound (`src/lib.rs:23-26`), so
  neither a typed join nor a world-state read can take rotation from it.
- **Recipe types:** `create_reborn` registers none (`register_recipe_type` 0 in
  its `src/` and `data/`).
- **SDK at the pin:** a mod may register its own recipe type (8
  `register_recipe_type` hits, `parts/crafting_recipes.rs:4`) and energy storage
  exists (`ModEnergyBuffer`, `EnergyHandler` capability), but there is no
  rotation/stress/kinetic-network API (the 9 `kinetic` hits are weapon docs)
  and no placement-modifier registrar (0 `PlacementModifier` hits).
- **`c:` tags:** the prepared 26.3 resources ship only the `minecraft`
  namespace (`data/c` absent), so every `c:` tag is the port's own declaration;
  `c:plates/copper`, `c:nuggets/zinc`, `c:plates/iron` have no vanilla member.
- **Worldgen:** `magnetite_block` and `thorium_ore` have vanilla
  `minecraft:ore` configured features and supported `neoforge:add_features`
  biome modifiers, but both placed features end in `create:config_filter`
  (`placed_feature/*.json:24`), which the pin cannot register.
- **Verdict:** no surface landed; no newly expressible family; no version and
  no code change. Audit evidence with every command and output:
  `ports/_shared/evidence/createnewage/audit-7ec3f5b-topup2.log`.

## Slice 5 (audit at 7ec3f5b, 2026-12-21): top-up gap re-measurement after parent slices 31–32, no version

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

Visual: headless (evidence-only audit slice: no code change and no in-game leg, so no offscreen run was made), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only audit, no code change; last hosted evidence run 50206695160 stands)

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
- **Registry / PR state:** `mods/createnewage.toml` on `main` carries **0.1.1**
  (13,326 B, sha256 `7c46abfa…41ff9`) above 0.1.0, and there is **no open
  `submit/createnewage-*` PR** (`gh pr list` `[]`; the REST contents read
  succeeded this session). Nothing published.
- **Delivered package:** `ports/createnewage/createnewage.hmod` 13,326 B
  `7c46abfa…41ff9`, 34 entries; manifest and Cargo version 0.1.1. Unchanged by
  this slice, no bump.
- **What changed since Slice 4:** the parent `ports/create_reborn` advanced to
  0.1.31 (mechanical press, saw, millstone, crushing wheel landed). Re-measured
  at the gate: `create_reborn:shaft` 54 files, `andesite_alloy` 20,
  `andesite_casing` 22, `brass_casing` 12, and `mechanical_press` is now a real
  block (12 files). Still 0 files each: `electrical_connector`, `copper_plate`,
  `andesite_alloy_block`, `stirling_engine`, `empty_blaze_burner`,
  `andesite_funnel`, `brass_funnel`, `generator_coil`, `energiser`.
- **Kinetic join:** still absent, re-measured against 0.1.31. The solver parses
  exact `create_reborn:` state ids only (33 `create_reborn:` consts,
  `parse_state` at `src/lib.rs:198`), has 0 `with_mod_block_entity` interop, and
  keeps no `Speed` compound (0 hits; `src/lib.rs:23-27` records that the solved
  speed is recomputed from the world every tick pass). The solved rotation is
  written to the parent's own blockstate property `speed`
  (`src/lib.rs:630` `set_block_property(…, "speed", class)`): a foreign mod can
  read that string as world state, but it is a direction class only
  (fwd/rev/stop — no rpm, no stress, no network membership) and a foreign block
  can neither be driven by nor drive the network. Consuming another port's
  internal property naming would be an invented cross-port contract, not a
  typed rotation source; the row stays blocked.
- **Recipe types:** the parent still registers none (`register_recipe_type` 0 in
  its `src/` and `data/`); its machines read Rust-carried tables
  (`src/runtime/pressing.rs`, `src/runtime/mixing.rs`, `src/runtime/crushing.rs`,
  `src/runtime/sawing.rs`, `machine.rs:733` `FanRecipe`), so there is no
  data-level interop through recipe ids either.
- **SDK at the pin:** unchanged. `register_recipe_type` is available (8 hits,
  `parts/crafting_recipes.rs:4`) and energy storage/capability exists
  (`ModEnergyBuffer`, `EnergyHandler`), but there is no rotation/stress/
  kinetic-network API (9 `kinetic` hits, all weapon docs) and no
  placement-modifier registrar (0 `PlacementModifier` hits).
- **`c:` tags:** prepared 26.3 resources ship only the `minecraft` namespace
  (`data/c` absent), so every `c:` tag is the port's own declaration;
  `c:nuggets/copper` (the electrical_connector recipe), `c:plates/copper`,
  `c:nuggets/zinc` and `c:plates/iron` have no vanilla member.
- **Worldgen:** unchanged: both placed features end in `create:config_filter`
  (`placed_feature/*.json:24`), and the parent has no `data/create_reborn/worldgen`.
- **Verdict:** no surface landed; no newly expressible family; no version and no
  code change. The coverage table is unchanged (no row changed status). Audit
  evidence with every command and output:
  `ports/_shared/evidence/createnewage/audit-7ec3f5b-topup3.log`.

## Slice 6 (audit at 7ec3f5b, 2026-12-21): top-up gap re-measurement after parent slice 34, no version

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

Visual: headless (evidence-only audit slice: no code change and no in-game leg, so no offscreen run was made), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only audit, no code change; last hosted evidence run 50206695160 stands)

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
- **Registry / PR state:** `mods/createnewage.toml` on `main` carries **0.1.1**
  (13,326 B, sha256 `7c46abfa…41ff9`) above 0.1.0, and there is **no open
  `submit/createnewage-*` PR** (`gh pr list` `[]`). Nothing published.
- **Delivered package:** `ports/createnewage/createnewage.hmod` 13,326 B
  `7c46abfa…41ff9`, 34 entries; manifest and Cargo version 0.1.1. Unchanged by
  this slice, no bump.
- **What changed since Slice 5:** the parent `ports/create_reborn` advanced from
  0.1.31 to **0.1.33** (slice 33 the basin 0.1.32, slice 34 the basin's fluid
  half 0.1.33). Re-measured at the gate: `mechanical_press` is a real block
  (10 files); still 0 files each for `electrical_connector`, `copper_plate`,
  `andesite_alloy_block`, `stirling_engine`, `empty_blaze_burner`,
  `andesite_funnel`, `brass_funnel`, `generator_coil`, `energiser`.
- **Kinetic join:** still absent, re-measured against 0.1.33. The solver parses
  exact `create_reborn:` state ids only (33 `create_reborn:` consts,
  `parse_state` at `src/lib.rs:198`), has 0 `with_mod_block_entity` interop, and
  keeps no `Speed` compound (0 hits; `src/lib.rs:23-27` records that the solved
  speed is recomputed from the world every tick pass). The solved rotation is
  written to the parent's own blockstate property `speed`
  (`src/lib.rs:630` `set_block_property(…, "speed", class)`): a foreign mod can
  read that string as world state, but it is a direction class only
  (fwd/rev/stop — no rpm, no stress, no network membership) and a foreign block
  can neither be driven by nor drive the network. Consuming another port's
  internal property naming would be an invented cross-port contract, not a
  typed rotation source; the row stays blocked.
- **Recipe types:** the parent still registers none (`register_recipe_type` 0 in
  its `src/` and `data/`).
- **SDK at the pin:** unchanged. `register_recipe_type` is available (8 hits,
  `parts/crafting_recipes.rs:4`) and energy storage/capability exists
  (`ModEnergyBuffer`, `EnergyHandler`), but there is no rotation/stress/
  kinetic-network API (9 `kinetic` hits, all weapon docs) and no
  placement-modifier registrar (0 `PlacementModifier` hits).
- **`c:` tags:** prepared 26.3 resources ship only the `minecraft` namespace
  (`data/c` absent), so every `c:` tag is the port's own declaration;
  `c:nuggets/copper`, `c:plates/copper`, `c:nuggets/zinc` and `c:plates/iron`
  have no vanilla member.
- **Worldgen:** unchanged: both placed features end in `create:config_filter`
  (`placed_feature/*.json:24`), and the parent has no `data/create_reborn/worldgen`.
- **Verdict:** no surface landed; no newly expressible family; no version and
  no code change. The coverage table is unchanged (no row changed status). No
  hosted run was dispatched (evidence-only, no product bytes). Audit evidence
  with every command and output:
  `ports/_shared/evidence/createnewage/audit-7ec3f5b-topup4.log`.

## Slice 7 (audit at 7ec3f5b, 2026-12-21): top-up gap re-measurement, no version

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

Visual: headless (evidence-only audit slice: no code change and no in-game leg, so no offscreen run was made), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only audit, no code change; last hosted evidence run 50206695160 stands)

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
- **Registry / PR state:** `mods/createnewage.toml` on `main` carries **0.1.1**
  (13,326 B, sha256 `7c46abfa…41ff9`) above 0.1.0, and there is **no open
  `submit/createnewage-*` PR** (`gh pr list` `[]`). Nothing published.
- **Delivered package:** `ports/createnewage/createnewage.hmod` 13,326 B
  `7c46abfa…41ff9`, 34 entries; manifest and Cargo version 0.1.1. Unchanged by
  this slice, no bump.
- **What changed since Slice 6:** nothing measurable. The parent
  `ports/create_reborn` is still **0.1.33** (the version Slice 6 already
  measured), so every surface was re-read rather than assumed.
- **Parent surface re-measured** (`ports/create_reborn` 0.1.33, excluding
  `.horizon/`/`target/`): present `shaft` (54 files mention it), `andesite_alloy`
  (21), `andesite_casing` (22), `brass_casing` (12), `mechanical_press` (13);
  **0 files each** for `electrical_connector`, `copper_plate`,
  `andesite_alloy_block`, `stirling_engine`, `empty_blaze_burner`,
  `andesite_funnel`, `brass_funnel`, `generator_coil`, `energiser`.
- **Kinetic join:** still absent. The parent solver matches only its own state
  ids (`parse_state` at `src/lib.rs:198`), has 0 `with_mod_block_entity`
  interop, and keeps no saved `Speed` compound; it writes the solved rotation to
  its own blockstate property `speed` (`src/lib.rs:630`) — a direction class,
  not a typed rotation source (no rpm, stress or network membership), and a
  foreign block can neither drive nor join the network.
- **Recipe types:** the parent still registers none (`register_recipe_type` 0 in
  its `src/` and `data/`).
- **SDK at the pin:** `register_recipe_type` is available
  (`parts/crafting_recipes.rs:4`), energy buffers/capability exist
  (`ModEnergyBuffer` in `parts/default_capabilities.rs`, `move_energy` in
  `parts/energy.rs`), and a `FeatureType` registrar now exists
  (`parts/features.rs:20`), but there is **no rotation/stress/kinetic-network
  API** (0 hits for `kinetic network`, `rotation speed`, `stress capacity`) and
  **no placement-modifier registrar** (0 `PlacementModifier` hits).
- **`c:` tags:** prepared 26.3 resources ship only the `minecraft` namespace
  (`data/c` absent), so every `c:` tag is the port's own declaration;
  `c:nuggets/copper`, `c:plates/copper`, `c:nuggets/zinc` and `c:plates/iron`
  have no vanilla member.
- **Worldgen:** unchanged: both placed features end in `create:config_filter`
  (`placed_feature/*.json:24`), and the parent has no
  `data/create_reborn/worldgen`.
- **New finding (not this slice's family): shipped-content fidelity is partial
  for tags and advancements.** The jar puts `create_new_age:copper_wire_block`
  in `minecraft:mineable/axe`, `minecraft:mineable/pickaxe` **and**
  `minecraft:needs_stone_tool`; the port carries no axe tag and its
  `mineable/pickaxe` lists only `redstone_magnet`, so an axe or pickaxe breaks
  the wire block at hand speed in game (Horizon reads `#minecraft:mineable/*`
  through the item `minecraft:tool` rules, pin
  `crates/horizon-client/src/game/runtime/mining_component_tests.rs:65`; drops
  are unaffected because the block declares `requires_tool=false` from the
  upstream loot table). The three carried recipes also have their recipe
  advancements in the jar (`advancement/recipes/misc/{shaped,shapeless}/…` for
  `copper_wire_block`, `copper_wire`, `redstone_magnet`) and the port carries
  none (0 advancement files). Both are expressible now; no product byte changed
  in this slice.
- **Verdict:** no surface named by the blocked rows landed; no newly
  expressible energy family; no version and no code change. The coverage table
  is unchanged (no row changed status). No hosted run was dispatched
  (evidence-only, no product bytes). Audit evidence with every command and
  output: `ports/_shared/evidence/createnewage/audit-7ec3f5b-topup5.log`.

## Slice 8 (0.1.2): wire-block tool tags + recipe advancements, hosted

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 e6db9f55398670a41bdddb8c42fb7d75eae291491ddd035426f4f3b2e50253e2, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
  Registry `main` carries **0.1.1** (13,326 B, sha256 `7c46abfa…41ff9`) above
  0.1.0 and there is **no open `submit/createnewage-*` PR**; the delivered
  `.hmod` and both manifests were 0.1.1 at the gate, and this slice changes
  product bytes, so it is **0.1.2**.
- **Jar re-derived at the gate** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`,
  sha256 `a217ea21…4717`): `data/minecraft/tags/block/mineable/axe.json`,
  `mineable/pickaxe.json` and `needs_stone_tool.json` all list
  `create_new_age:copper_wire_block`; the carried recipes' unlock advancements
  are `advancement/recipes/misc/shaped/{copper_wire_block,redstone_magnet}.json`
  and `advancement/recipes/misc/shapeless/copper_wire.json`.
- **Carried** (our namespace): `#minecraft:mineable/axe` (new file),
  `#minecraft:mineable/pickaxe` (the wire block joins the magnet) and
  `#minecraft:needs_stone_tool` (new file), plus three advancements
  `createnewage:recipes/misc/{copper_wire_block,copper_wire,redstone_magnet}`
  whose `has_the_recipe` condition and `rewards.recipes` name our recipe ids.
  The magnet criterion tests `#c:dusts/redstone`, declared with
  `minecraft:redstone` as its member.
- **Upstream defect fixed (1.21.1 data at 26.3):** the jar writes the
  `recipe_unlocked` condition as `"recipe": "<id>"`; 26.3 reads
  `"recipes"`, so carried verbatim `has_the_recipe` could never pass (data
  that can never match at the target version). The port writes 26.3's shape;
  a user notices recipes unlocking from gameplay instead of staying locked.
  Also measured: `minecraft:stone` is itself in `#minecraft:mineable/pickaxe`,
  so the in-game pickaxe control is `minecraft:dirt`, not the brief's stone.
- **TDD red, hosted:** run **50756433895** (branch `64a6392`): ladder failure
  `EXIT:101`, `14 tests: 11 passed; 3 failed` — exactly the three new family
  tests (`wire_block_joins_every_upstream_tool_tag`,
  `each_recipe_advancement_unlocks_its_recipe`,
  `the_magnet_advancement_reads_the_redstone_dust_tag`); the e2e job was
  **skipped** by the `needs: ladder` gate. (An earlier red dispatch
  50752021538 failed to compile — E0716, the tests borrowed a temporary
  `String`; fixed by binding the data first, then re-dispatched.)
- **TDD green, hosted:** run **50776463489** (branch head `57f06ba`):
  ladder success — `fmt --check EXIT:0`, clippy `EXIT:0` (0 warnings),
  `14 passed` unit tests; package build **×2 byte-identical** (17,041 B,
  sha256 `36a52856a7874615eb8c4fd83ec5014c3b0cabc2fe2174347a0f36dc041d54df`),
  `cargo horizon-mod check EXIT:0`, `fits --build 7ec3f5b… EXIT:0`.
  e2e success: default leg **PASS + EXIT:0**, inverted SELFTEST leg
  **FAIL + EXIT:1** (`FAIL: SELFTEST inverted craft assertion (selftest, must
  fail): expected empty result, observed 1 createnewage:copper_wire_block`).
- **In-game assertions (default leg, same run):** the wire block at 0,100,0
  matches `#minecraft:mineable/axe`, `#minecraft:mineable/pickaxe` and
  `#minecraft:needs_stone_tool`; stone at 0,100,1 does not match axe or
  needs_stone_tool, and dirt at 0,100,3 does not match pickaxe; the earlier
  pickaxe/bare-hand magnet loot phases stay green. The three advancements
  grant by id (a second grant answers "already have it"), an unknown id is
  refused, and the wire-block advancement's `criterion` completes on
  obtaining `copper_wire` while `has_the_recipe` completes only after
  `recipe give` unlocks the recipe.
- **Screenshot (same run, `--offscreen`):** one frame read-open (the magnet at
  0,100,0 beside the wire block at 1,100,0 on the End floor, the advancement
  chat lines and the "New Recipe(s) Unlocked!" toast), agreeing with the
  parsed assertions; sha256 `e6db9f55…53e2`, verdict in
  `shots-verdict-50776463489.txt`, PNG deleted.
- **Package:** delivered `createnewage.hmod` **17,041 B**, sha256
  `36a52856…54df`, deployed by `gh-slice.sh mirror` from
  `hmod-package-50776463489`.
- **Coverage:** the copper_wire_block row gains the tool tags and the
  recipe-advancement family is `tested`; the rest of the magnet family and
  the energy network stay blocked as recorded.

## Slice 9 (audit at 7ec3f5b, 2026-12-21): wire energy network re-measurement, no version

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

Visual: headless (evidence-only audit slice: no code change and no in-game leg ran, so no offscreen run was made), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only audit, no code change; the last hosted run 50776463489 delivered the current 0.1.2 package)

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
- **Registry / PR state:** `mods/createnewage.toml` on `main` carries **0.1.1**
  (13,326 B, sha256 `7c46abfa…41ff9`) above 0.1.0, and there is **no open
  `submit/createnewage-*` PR** (`gh pr list` `[]`). The delivered
  `createnewage.hmod` is **17,041 B**, sha256 `36a52856…54df`, 40 entries,
  manifest and Cargo version **0.1.2** (the version queued for fresh
  publication superseding merged #2830); no product byte changed in this
  slice, so no version was made.
- **Family re-measured:** the wire energy network (`electrical_connector` +
  `EnergyBlockEntity`/`NetworkEnergyStorage`), gap line
  `blocked(kinetic-source: create_reborn:kinetic_network_join)`.
- **Jar inventory for the family** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`,
  sha256 `a217ea21…4717`): 7 connector classes (`AbstractElectricalConnector`,
  `ElectricalConnectorBlock`, `ElectricalConnectorBlockEntity`,
  `ElectricalConnectorMode`, `ElectricalConnectorRenderer`, `Wire`) and 10
  network classes (`ElectricalNetwork`, `EnergyBlockEntity`,
  `NetworkEnergyStorage`, `NetworkPath`, `NetworkPathConductivityContext`,
  `NetworkPathManager`, `NetworkSnapshot`, `NetworkTicker`,
  `SimpleNetworkEnergyStorage`); connector blockstate has **12 variants**
  (`facing` × `mode=inert|pull`); shaped recipe `AC/CA/AC` →
  **2** connectors from `create:andesite_alloy` + `c:nuggets/copper`;
  self-drop loot; one recipe advancement.
- **What the parent now ships** (`ports/create_reborn` **0.1.35**, up from the
  0.1.33 of Slice 6/7): `shaft`, `andesite_alloy`, `andesite_casing`,
  `brass_casing`, `mechanical_press` and the basin/compacting pair; **0 files
  each** for `electrical_connector`, `copper_plate`, `andesite_alloy_block`,
  `stirling_engine`, `empty_blaze_burner`, `andesite_funnel`, `brass_funnel`,
  `generator_coil`, `energiser`.
- **Kinetic join: still absent.** The solver parses exact `create_reborn:`
  state ids (`parse_state` at `src/lib.rs:198`), has **0** `with_mod_block_entity`
  interop, and keeps no `Speed` compound; the solved rotation is written to its
  own blockstate property `speed` (`src/lib.rs:630`) - a direction class
  (fwd/rev/stop), not a typed rotation source, and a foreign block can neither
  drive nor join the network.
- **SDK at the pin:** no rotation/stress/kinetic-network API (0 hits for
  `kinetic network`, `rotation speed`, `stress capacity`); energy storage and
  the capability exist (`ModEnergyBuffer`, `block_energy`); the
  `native_with_mod_block_entity` vocabulary exists but the parent exposes no
  rotation through it.
- **Energy readout is not expressible with `ctl block`.** The command returns
  the block state only, and the connector's state is `facing`/`mode`; upstream's
  own connector storage reports `getStoredEnergy() = 0` and
  `getCapacity() = Long.MAX_VALUE` (`NetworkEnergyStorage`), so "stored energy
  > 0 at the connector" would never hold even on a working upstream network.
  Energy lives in the supporting blocks' storages, and the port ships no
  machine with an energy storage or any energy generator yet.
- **Newly expressible ingredient finding:** 26.3 ships
  `minecraft:copper_nugget`, so the connector recipe's `c:nuggets/copper` can
  now be declared with a vanilla member, and `create_reborn:andesite_alloy`
  exists - the connector *block* family is ingredient-expressible. Its network
  behaviour is not: nothing can feed it without the kinetic join, and no
  readout can observe an energy buffer.
- **Upstream network behaviour understood from the public source** (read-only
  clone of the BSD-3 repo, no code copied): the connector registers an energy
  storage for its supporting block; `insert` forwards into the network, which
  redistributes energy to consumer storages through conductivity paths and, in
  `mode=pull`, extracts from a source storage first; generation (coil, brushes,
  motors) is the kinetic side and is not ported.
- **Verdict:** no surface landed; no newly expressible energy family; no
  version and no code change. The coverage table is unchanged (the
  electrical_connector row stays `blocked(kinetic-source:
  create_reborn:kinetic_network_join)`). No hosted run was dispatched
  (evidence-only, no product bytes). Evidence with every command and output:
  `ports/_shared/evidence/createnewage/audit-7ec3f5b-topup6.log`.

## Slice 10 (0.1.3): electrical connector block half + pure wire network rules, hosted

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 db3f10bfd60b89fa239c7d68f6f36207ce1508fb03aabcd72e7ae1680e28f39e, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
  Registry `main` carries **0.1.2** (17,041 B, sha256 `36a52856…54df`, published
  2026-12-21) above 0.1.1 and 0.1.0, and there is **no open
  `submit/createnewage-*` PR**; the delivered `.hmod` and both manifests were
  **0.1.3**, a version neither on `main` nor carried by any open PR.
- **Family:** the electrical connector's block half plus the pure network rules
  that need no energy to flow (`NetworkPathManager` graph/conductivity maths in
  `src/runtime.rs`). Gap line `blocked(kinetic-source:
  create_reborn:kinetic_network_join)` stays for the energy-flow assertion only.
- **Parent surface re-measured** (`ports/create_reborn`, read-only): it ships
  `shaft`, `andesite_alloy`, `andesite_casing`, `brass_casing`,
  `mechanical_press` and the basin; **0 files each** for `electrical_connector`,
  `copper_plate`, `stirling_engine`, `generator_coil`, `energiser`. Its solver
  parses only exact `create_reborn:` state ids and exposes no typed rotation, so
  a foreign block can neither drive nor join its kinetic network.
- **Jar re-derived** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`, sha256
  `a217ea21…4717`): the connector blockstate has 12 variants (`facing` ×
  `mode=inert|pull`), the shaped recipe is `AC/CA/AC` → **2** connectors from
  `create:andesite_alloy` + `#c:nuggets/copper`, self-drop loot, one recipe
  advancement; the network classes are `ElectricalNetwork`, `EnergyBlockEntity`,
  `NetworkEnergyStorage`, `NetworkPath`, `NetworkPathConductivityContext`,
  `NetworkPathManager`, `NetworkSnapshot`, `NetworkTicker`.
- **Implemented** (all in the port's own namespace):
  - block `createnewage:electrical_connector` on the `minecraft:end_rod`
    template (6 `facing` values + declared `mode` enum, default `inert`),
    hardness 0.4, `occludes: false`, self-drop loot and the shaped recipe from
    `create_reborn:andesite_alloy` + `#c:nuggets/copper` (declared with the
    vanilla `minecraft:copper_nugget` member), plus its recipe advancement;
  - `src/runtime.rs` wire-network rules as pure data: `WireKind`
    (copper 1024, iron 2048, gold 4096, diamond 8192 conductivity), `Link`
    (canonical ends), `WireGraph` (link/unlink/neighbours/edge/BFS shortest
    path/weakest-link path conductivity/reachable/path count), `PathBudget`
    (upstream `NetworkPathConductivityContext`: a path spends its links per
    tick and each link resets on its next read);
  - glue: the connector's block-entity link list (`connections` with the other
    end's position and wire kind saved on **both** ends), the copper wire's
    linking use (first click binds the connector to the player, second click
    joins the pair, spends one wire in survival, refuses self/too-far/already
    linked), the parent wrench's `inert <-> pull` mode cycle on the block, and
    `/createnewage connector paths <from> <to>` (replies
    `paths=… conductivity=… connectors=…`).
- **Shape defect fixed (our bug, not upstream's):** the connector's `shapes`
  boxes were written in model pixels (0..16), but the content schema reads
  **block units** (0..1), so the outline sat many blocks away from the block
  and no face was aimable (`no face of block [3, 101, 0] is visible from here`
  in the red e2e) - the wrench, the pickaxe break and the wire clicks all
  missed. The six facing entries are now the model silhouette (centre cube
  `[0.25,0.25,0.25,0.75,0.75,0.75]` + the post) and a runtime test pins the
  property (every coordinate in 0..=1, 72 numbers, the up/down posts exact).
- **TDD red, hosted (prior legs mirrored before this dispatch):**
  **50818627770** - the wire-network tests failed (`a_wire_links_two_connectors_once`,
  `the_shortest_path_wins`, `a_path_budget_resets_every_tick`, …), e2e skipped.
  **50845889026** - ladder green (27 tests), e2e red: wrench aim and connector
  loot both failed on the pixel-unit shapes. **50924168793** (this dispatch) -
  ladder failure `EXIT:101`, `27 passed; 1 failed` - exactly
  `connector_shape_boxes_are_block_units`; the e2e job was **skipped** by the
  `needs: ladder` gate.
- **TDD green, hosted:** run **50928060759** (branch head `1264707`):
  `fmt --check EXIT:0`, clippy `EXIT:0` (0 warnings), **28 passed** unit tests;
  package build **×2 byte-identical** (`BUILD_CMP=identical`, 37,404 B, sha256
  `7acdad473d2e762d7547422645a052fb4c27468a6df2aeb5601bc60d06ff33e6`),
  `CHECK_EXIT=0`, `FITS_EXIT=0`. e2e success: default leg **PASS + EXIT:0**,
  inverted SELFTEST leg **FAIL + EXIT:1** (`FAIL: SELFTEST inverted craft
  assertion (selftest, must fail): expected empty result, observed 1
  createnewage:copper_wire_block`).
- **In-game assertions (default leg, same run):** connector at 3,101,0 reads
  back exactly `createnewage:electrical_connector[facing=up,mode=inert]`; the
  connector recipe crafts `{count:2, item:createnewage:electrical_connector}`
  with 3× andesite alloy + 3× copper nugget consumed; the wrench click cycles
  `inert -> pull -> inert`; the pickaxe break reports
  `drops:{createnewage:electrical_connector:1}` and the collected item is 1;
  a copper wire joins connectors 5 and 7 and the command answers
  `paths=1 conductivity=1024 connectors=2` in **both** directions while the
  unlinked 9→11 pair answers `paths=0 conductivity=0 connectors=1`.
- **Screenshot (same run, `--offscreen`):** one frame read-open
  (`magnet-and-wire.png`, sha256 `db3f10bf…f39e`): the magnet, the wire block
  and the pull-mode connector on the End floor with the copper wire in hand,
  and the chat overlay carrying exactly the parsed path lines above; verdict in
  `shots-verdict-50928060759.txt`, PNG deleted (manifest kept).
- **Package:** delivered `createnewage.hmod` **37,404 B**, sha256
  `7acdad47…33e6`, deployed by `gh-slice.sh mirror` from the hosted
  `hmod-package-50928060759` artifact.
- **Coverage:** the electrical_connector row is now `tested` for the block
  family (place/readback, recipe, wrench, loot, wire links, path readout) and
  keeps `blocked(kinetic-source: create_reborn:kinetic_network_join)` for the
  energy-flow half; no energy storage or generator exists to observe it.

## Slice 11 (audit at 7ec3f5b, 2026-12-22): energy half of the connector network re-checked, no version

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

Visual: headless (evidence-only audit slice: no code change and no in-game leg ran, so no offscreen run was made), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only audit, no code change; the last hosted run 50928060759 delivered the current 0.1.3 package)

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
- **Registry / PR state:** `mods/createnewage.toml` on `main` carries **0.1.2**
  (17,041 B, sha256 `36a52856…54df`) above 0.1.1 and 0.1.0, and there is **no
  open `submit/createnewage-*` PR** (`gh pr list` `[]`). The delivered 0.1.3
  package is not on `main` yet: it is queued for fresh publication in batch-13
  (superseding merged #3502). Nothing was published from this slice.
- **Delivered package:** `ports/createnewage/createnewage.hmod` **37,404 B**,
  sha256 `7acdad473d2e762d7547422645a052fb4c27468a6df2aeb5601bc60d06ff33e6`,
  manifest and Cargo version **0.1.3**. Unchanged by this slice, no bump.
- **Family re-measured:** the energy half of the connector network
  (`ElectricalNetwork`, `EnergyBlockEntity`, `NetworkEnergyStorage`,
  `NetworkTicker`), gap line `blocked(kinetic-source:
  create_reborn:kinetic_network_join)`.
- **Parent surface** (`ports/create_reborn` **0.1.37**; the Slice 9 audit
  measured 0.1.35): **0 files each** for `generator_coil`, `energiser`,
  `electrical_connector`, `stirling_engine`; **0** `with_mod_block_entity`
  interop and **0** `energy` hits in its `src/`. Its solver parses only its own
  `create_reborn:` state ids (`parse_state`, `src/lib.rs:201`), keeps no saved
  `Speed` compound (the only `Speed` hits are RPM doc comments on its source
  constants) and writes the solved rotation to its own blockstate property
  `speed` - a direction class (fwd/rev/stop) with no rpm, stress or network
  membership. A foreign block can neither drive nor join the network.
- **SDK at the pin:** **0** hits for `kinetic network`, `rotation speed`,
  `stress capacity`, `RotationSpeed` or `StressCapacity`; the 2 `kinetic` hits
  outside weapon docs are the spear/use-animation notes. The block energy
  capability does exist (`Registrar::block_energy`, `ModEnergyBuffer`,
  `parts/default_capabilities.rs:46`; `move_energy` in `parts/energy.rs`), but
  nothing in the game produces FE.
- **Readouts:** the `horizon-ctl` command reference has **no** energy, kinetic,
  rotation, stress or rpm command (0 matches), and the game registers **no**
  `"energy"` command. The generic `/data` host exists (reads/writes saved block
  entity NBT), but it is not a player energy path - and upstream's connector
  storage reports stored 0 / capacity `Long.MAX_VALUE`.
- **Jar** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`, sha256
  `a217ea21…4717`, unchanged): the energy half is the 10 network classes plus the
  generation side (`GeneratorCoilBlock(Entity)`, the motors, the Stirling
  engine) - every generator is a kinetic block, so energy only ever enters from
  rotation.
- **`c:` tags:** prepared 26.3 resources still ship only the `minecraft`
  namespace (`data/c` absent); every `c:` tag is the port's own declaration.
- **Port source:** `ports/createnewage/src` has **1** `energy` hit - the
  `lib.rs` doc comment. No energy buffer, no capability, no menu.
- **Harness inspected before any edit (none made):** `tools/e2e.sh` already runs
  `--offscreen` with a `SHOT_DIR` and a `ctl screenshot` call in the same default
  leg; this slice ran no in-game leg, so no frame was captured.
- **Verdict:** `blocked(kinetic-source: create_reborn:kinetic_network_join)`.
  No newly expressible energy family; no version and no code change. No hosted
  run was dispatched (evidence-only, no product bytes). Evidence with every
  command and output:
  `ports/_shared/evidence/createnewage/audit-7ec3f5b-topup7.log`.

## Slice 12 (0.1.4): carbon brushes + basic energiser block halves, hosted

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 1e21d29dc531ef9afd02ed2f34dc548fea8f9752d655264df156f61686eddb42, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
  Registry `main` carries **0.1.2** (17,041 B, sha256 `36a52856…54df`) above
  0.1.1 and 0.1.0, and there is **no open `submit/createnewage-*` PR**. The
  delivered 0.1.3 (`7acdad47…33e6`) is not on `main`; it is queued for fresh
  publication in batch-13 (superseding merged #3502). This slice changes
  product bytes, so it is **0.1.4** (unused on main and in every PR).
- **Family:** the block half of `carbon_brushes` and `basic_energiser`. Their
  kinetic/energy behaviour stays `blocked(parent-surface:
  create_reborn:kinetic_network_join)`: nothing at the pin lets a foreign block
  join Create's kinetic network, and no readout exposes an energy buffer.
- **Jar re-derived** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`, sha256
  `a217ea21…4717`): both blocks are `DirectionalKineticBlock` /
  `HorizontalKineticBlock` with `strength(2.5F, 1.0F)`; shapes: brushes 6
  facings, energiser 4; recipes `AAA/CSC/AAA` (6 alloy, 2 coal, 1 shaft) and
  shapeless casing + lightning rod, each result count 1; self-drop loot with
  `survives_explosion`; both in `#minecraft:mineable/pickaxe`, only the
  energiser in `#minecraft:mineable/axe`; one recipe advancement each; lang
  `block.create_new_age.{carbon_brushes,basic_energiser}`.
- **Carried** (our namespace, every asset regenerated by `tools/gen_assets.py`,
  `--check` clean, 0 jar-derived bytes): blocks
  `createnewage:carbon_brushes` on the `minecraft:end_rod` template (6 facings,
  default `up`) and `createnewage:basic_energiser` on the
  `minecraft:white_glazed_terracotta` template (4 horizontal facings, default
  `north`), both hardness 2.5 / explosion resistance 1.0 / requires_tool false
  (the upstream loot table has no tool condition); the two recipes with the
  parent ids `create_reborn:{andesite_alloy,shaft,andesite_casing}`; self-drop
  loot; the two recipe advancements; the pickaxe/axe tag rows; the lang keys;
  models, blockstates, item definitions and procedurally generated textures.
- **Adaptations recorded:** the jar's brushes advancement criterion names
  `create_new_age:generator_coil` (not ported); ours names
  `create_reborn:andesite_alloy`, the recipe's own ingredient. The jar's 1.21.1
  `recipe_unlocked` condition writes `"recipe"` while 26.3 reads `"recipes"` -
  the same upstream defect Slice 8 fixed, applied here to both new
  advancements.
- **TDD red, hosted (three pushes; the first two are preparatory):**
  **50937735497** - `cargo fmt --check` diff on one over-long assert line,
  `EXIT:1`, no test ran. **50944115702** - `E0716` (the new test borrowed a
  temporary `String`), `EXIT:101`, no test ran. **50946639454** - the proper
  red: `35 passed; 2 failed`, exactly
  `six_alloy_two_coal_one_shaft_make_the_brushes` and
  `a_casing_and_a_lightning_rod_make_the_energiser_in_any_order`; e2e skipped
  by the `needs: ladder` gate. Every other test (including the data-file
  assertions) passed, so the red isolates the missing rules.
- **TDD green, hosted:** run **50949166982** (branch head `1807ebe`):
  `fmt --check EXIT:0`, clippy `EXIT:0` (0 warnings), **37 passed** unit tests;
  package build **×2 byte-identical** (`BUILD_CMP=identical`, 45,126 B, sha256
  `7f778669f5adc6b36c47192c5ab47d8b963d25dc9d0ca3d451312701a0a2f8d9`),
  `CHECK_EXIT=0`, `FITS_EXIT=0`. e2e success: default leg **PASS + EXIT:0**,
  inverted SELFTEST leg **FAIL + EXIT:1** (`FAIL: SELFTEST inverted craft
  assertion (selftest, must fail): expected empty result, observed 1
  createnewage:copper_wire_block`).
- **In-game assertions (default leg, same run):**
  - craft `6 andesite_alloy + 2 coal + 1 shaft -> {"count": 1,
    "item": "createnewage:carbon_brushes", "slot": 200}`, after take
    `carbon_brushes=1 andesite_alloy=0 coal=0 shaft=0`; 5 alloy control -> empty;
  - craft `1 andesite_casing + 1 lightning_rod -> {"count": 1,
    "item": "createnewage:basic_energiser", "slot": 200}`, after take
    `basic_energiser=1 andesite_casing=0 lightning_rod=0`; lone casing -> empty;
  - place/readback `createnewage:carbon_brushes[facing=up]` at 4,100,0 and
    `createnewage:basic_energiser[facing=north]` at 4,100,1;
  - tool tags: brushes matches pickaxe and not axe; energiser matches both;
  - loot: diamond pickaxe break of the brushes `drops:{createnewage:carbon_brushes:1}`
    with 1 collected; diamond axe break of the energiser
    `drops:{createnewage:basic_energiser:1}` with 1 collected;
  - both recipe advancements grant by id and answer "already have it" on a
    second grant.
- **Screenshot (same run, `--offscreen`):** one frame read-open
  (`magnet-and-wire.png`, sha256 `1e21d29d…db42`): the five blocks in a row on
  the End floor with the chat overlay carrying exactly the phase's setblock and
  teleport lines; agrees with the parsed assertions. Verdict in
  `shots-verdict-50949166982.txt`, PNG deleted (manifest kept).
- **Package:** delivered `createnewage.hmod` **45,126 B**, sha256
  `7f778669…f8d9`, deployed by `gh-slice.sh mirror` from
  `hmod-package-50949166982`.

## Slice 13 (audit at 7ec3f5b, 2026-12-22): carbon_brushes/basic_energiser re-gate, no version

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices, rust-review

Visual: headless (evidence-only audit slice: no code change and no in-game leg ran, so no offscreen run was made), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only audit, no code change; the last hosted run 50949166982 delivered the current 0.1.4 package)

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
- **Registry / PR state:** `main` head `46b588c`, and `mods/createnewage.toml`
  carries **0.1.4** (45,126 B, sha256 `7f778669…f8d9`) above 0.1.3, 0.1.2,
  0.1.1 and 0.1.0, with **no open `submit/createnewage-*` PR** (`gh pr list` `[]`).
- **Delivered package:** `createnewage.hmod` **45,126 B**, sha256
  `7f778669f5adc6b36c47192c5ab47d8b963d25dc9d0ca3d451312701a0a2f8d9`; manifest
  and Cargo version **0.1.4** - the newest record on `main`, so there is no
  version to bump and no PR to append. Nothing published from this slice.
- **Family re-measured:** the brief's family (the block halves of
  `carbon_brushes` and `basic_energiser`) is already carried and tested in
  Slice 12, and its jar inventory is unchanged (blockstates, models, item
  definitions, recipes, loot, advancements, tags, lang, creative tab; the
  `resourcepacks/create_new_age_monkey_edition` override is not content). The
  jar pattern is `AAA/CSC/AAA` = **6** andesite alloy + **2** coal + **1**
  shaft (the brief's prose "3× alloy + 1 coal + 1 shaft" undercounts the six
  `A` cells); the port and its Slice 12 e2e already use 6/2/1.
- **Parent surface re-measured** (`ports/create_reborn` **0.1.37**, unchanged
  since Slice 11): **0 files** for `kinetic_network_join`, `electrical_connector`,
  `copper_plate`, `andesite_alloy_block`, `stirling_engine`, `empty_blaze_burner`,
  `andesite_funnel`, `brass_funnel`, `generator_coil` and `energiser`; **0**
  `with_mod_block_entity` interop, **0** `register_recipe_type`, **0** `energy`
  hits in `src/`, and the 4 `Speed` hits are all RPM doc comments. The solver
  still parses only its own `create_reborn:` state ids (`parse_state`,
  `src/lib.rs:201`), so `blocked(parent-surface:
  create_reborn:kinetic_network_join)` stands.
- **SDK at the pin:** **0** rotation/stress/kinetic-network hits (**0**
  `kinetic` hits at all in this SDK src subset) and **0** `PlacementModifier`;
  `register_recipe_type` (4 hits, `parts/crafting_recipes.rs:4`) and the block
  energy capability (`parts/default_capabilities.rs:46`) exist, but nothing at
  the pin produces or exposes rotation.
- **`c:` tags:** prepared 26.3 resources ship only the `minecraft` namespace
  (`data/c` absent), and no live port declares `c:plates/copper`,
  `c:plates/iron`, `c:nuggets/zinc` or `c:nuggets/copper` (only carry-work and
  upstream analysis trees mention them).
- **Worldgen:** unchanged: both placed features still end in
  `create:config_filter`, and `create_reborn` has no `data/create_reborn/worldgen`.
- **Harness inspected before any edit (none made):** `tools/e2e.sh` already
  launches `--offscreen` with a `SHOT_DIR` and calls `ctl screenshot
  "$SHOT_DIR/magnet-and-wire.png"` (line 621) in the same default leg; no edit
  was needed. No in-game leg ran in this slice.
- **Verdict:** no surface named by any blocked row landed; the brief's family is
  already complete, tested and published at 0.1.4; no product byte changed, so
  no version, no code change and no hosted run was dispatched (evidence-only).
  Evidence with every command and output:
  `ports/_shared/evidence/createnewage/audit-7ec3f5b-topup8.log`.

## Slice 14 (0.1.5): magnetite block + thorium ore block halves, hosted

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 d82c4bfa87e2482950e6f0f0fe728a0274f431a29a5d240bd76484b2d72e45b7, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
  Registry `main` carries **0.1.4** (45,126 B, sha256 `7f778669…f8d9`) above
  0.1.3…0.1.0, and there is **no open `submit/createnewage-*` PR**
  (`gh pr list` `[]`). The delivered `.hmod` and both manifests were 0.1.4 at
  the gate; this slice changes product bytes, so it is **0.1.5** (unused on
  `main` and in every PR). Nothing was published from this slice.
- **Family:** the block halves of `magnetite_block` and `thorium_ore`
  (registration, loot, tool tags, place/readback) plus the `thorium` item the
  ore drops. Their world generation stays
  `blocked(placement-modifier: create:config_filter)`; the magnetic-force and
  energy behaviour stays blocked on the parent's generator coil / kinetic
  network (`create_reborn:kinetic_network_join`).
- **Jar re-derived at the gate** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`,
  sha256 `a217ea21…4717`): blockstates, block/item models and two block
  textures for each block, the `thorium` item model and texture; loot tables
  `magnetite_block` (self, `survives_explosion`) and `thorium_ore`
  (`alternatives`: silk touch → the ore, else `thorium` with
  `apply_bonus ore_drops` + `explosion_decay`); tags `mineable/pickaxe` both,
  `needs_iron_tool` only the ore, `#create_new_age:magnet` block+item both;
  configured/placed features + `neoforge:add_features` biome modifiers for both
  (placed features end in `create:config_filter`); no recipe for either block;
  lang keys `block.create_new_age.{magnetite_block,thorium_ore}` and
  `item.create_new_age.thorium`; no advancement (no recipe).
- **Upstream source measured** (read-only clone of the BSD-3 repo
  `https://gitlab.com/antarcticgardens/create-new-age.git`, commit `57f66eb`;
  behaviour only, no code copied): `CNABlocks.MAGNETITE_BLOCK` is
  `ImplementedMagnetBlock.simple(1)` (force 1) with `requiresCorrectToolForDrops`
  and the magnet + pickaxe tags, and the magnet class's constructor applies
  `strength(5.0F, 7.0F)`; `CNABlocks.THORIUM_ORE` is a plain `Block` with
  `strength(3.5F)` + `requiresCorrectToolForDrops`, tags pickaxe +
  needs_iron_tool and a silk-touch/thorium loot registration;
  `CNAItems.THORIUM` is a plain item.
- **Carried** (our namespace; every asset regenerated by `tools/gen_assets.py`,
  `--check` clean, 0 jar-derived bytes):
  - block `createnewage:magnetite_block` on the `minecraft:stone` template,
    hardness 5.0, explosion resistance 7.0, `requires_tool=true`, stone sounds;
  - block `createnewage:thorium_ore` on the same template, hardness 3.5,
    resistance 3.5, `requires_tool=true` (upstream requires the correct tool);
  - item `createnewage:thorium` on the `minecraft:iron_ingot` template;
  - `magnetite_block` self-drop loot with `survives_explosion`;
    `thorium_ore` loot with the 26.3 shape (`condition` /
    `modifier`, `minecraft:tool/can_silk_touch`, `apply_bonus ore_drops`,
    `explosion_decay`);
  - `#createnewage:magnet` block+item gain `magnetite_block`;
    `#minecraft:mineable/pickaxe` gains both; `#minecraft:needs_iron_tool`
    (new file) carries `thorium_ore` only;
  - creative tab gains `magnetite_block`, `thorium_ore`, `thorium`; lang keys
    for the three; blockstates, models, item definitions and textures;
  - `magnetic_force(MAGNETITE_BLOCK)` = 1 in `src/runtime.rs`.
- **TDD red, hosted:** run **51025099723** (sengi, branch `53777de`): ladder
  failure `EXIT:101`, `37 passed; 6 failed` — exactly the six new tests
  (`magnetite_block_has_magnetic_force_one`,
  `the_magnet_family_tags_carry_magnetite`,
  `the_ore_blocks_join_their_upstream_tool_tags`,
  `the_thorium_ore_loot_keeps_upstream_drops`,
  `the_magnetite_block_loot_drops_itself`, `the_thorium_item_is_content`);
  e2e skipped by the `needs: ladder` gate. (Two dispatch attempts before it
  were refused by GitHub queue-backlog admission; no other backend ran a job,
  so the CI line keeps the single-backend form.)
- **TDD green, hosted:** run **51027283874** (sengi, branch head `417e76d`)
  was green but is **superseded**: the README is embedded in the package and
  the 0.1.5 README was written after that dispatch, so
  `verify-sdk-package.py` reported `package matches the tree: differs:
  README.md` for its 50,904 B package. The final green run is **51032094539**
  (github, branch head `f2ca0b6`, re-prepared with the README):
  `fmt --check EXIT:0`, clippy `EXIT:0` (0 warnings), **43 passed** unit
  tests; package build **×2 byte-identical** (`BUILD_CMP=identical`,
  51,035 B, sha256
  `031e4ef89e271310ef80d0a118998ed5808085dd9954fe682870d48dbc3a9718`),
  `CHECK_EXIT=0`, `FITS_EXIT=0`. e2e success: default leg **PASS + EXIT:0**,
  inverted SELFTEST leg **FAIL + EXIT:1**
  (`FAIL: SELFTEST inverted craft assertion (selftest, must fail): expected
  empty result, observed 1 createnewage:copper_wire_block (copper_wire_block
  craft happened)`).
- **In-game assertions (default leg, same run):**
  - `setblock` magnetite at 0,100,0 and thorium ore at 0,100,1 read back exactly
    `createnewage:magnetite_block` / `createnewage:thorium_ore`;
  - `#createnewage:magnet` matches the magnetite block;
  - `#minecraft:mineable/pickaxe` matches both; `#minecraft:needs_iron_tool`
    matches the ore; dirt does not match pickaxe and magnetite does not match
    needs_iron_tool (the upstream tag membership, not guessed);
  - a diamond pickaxe breaks the magnetite for `drops:{createnewage:magnetite_block:1}`
    (1 collected) and the ore for `drops:{createnewage:thorium:1}` (1 collected);
  - a silk-touch pickaxe (`enchant` applied in game) breaks the ore for
    `drops:{createnewage:thorium_ore:1}`.
- **Screenshot (same run, `--offscreen`):** one frame read-open in each green
  run; the final one (`magnet-and-wire.png`, run 51032094539, sha256
  `d82c4bfa…45b7`): the seven-block row on the End floor (magnet + wire block
  at the left, carbon brushes under the crosshair, energiser, magnetite, and
  the green-speckled thorium ore at the right edge) with the chat overlay
  carrying exactly the phase's seven setblock lines and the teleport line;
  agrees with the parsed assertions. The superseded run's frame was
  `a8ef96bc…d075`. Verdicts in `shots-verdict-{51027283874,51032094539}.txt`,
  PNGs deleted (manifests kept).
- **Package:** delivered `createnewage.hmod` **51,035 B**, sha256
  `031e4ef89e271310ef80d0a118998ed5808085dd9954fe682870d48dbc3a9718`,
  deployed by `gh-slice.sh mirror` from `hmod-package-51032094539` (the
  superseded 50,904 B `48fc853c…0c0c` package of run 51027283874 differed only
  in the embedded README).
- **Coverage:** the `magnetite_block`/`thorium_ore` row is now `tested` for the
  block half with the worldgen half still `blocked(create:config_filter)`, and
  the `thorium` item is registered as the ore's drop with its own mixing
  recipe still blocked.

## Slice 15 (0.1.6): remaining magnet blocks (layered, fluxuated, netherite), hosted

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 bd2be286bb51d8eccde36f7d4eda4eeb3598bdadd6abb568a76472af2497f7ee, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

- **Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, Minecraft 26.3.
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
  Registry `main` carries **0.1.5** (51,035 B, sha256 `031e4ef8…9718`, merged
  #3662) above 0.1.4…0.1.0, and there is **no open `submit/createnewage-*` PR**
  (`gh pr list` `[]`). The delivered `.hmod` and both manifests were 0.1.5 at
  the gate; this slice changes product bytes, so it is **0.1.6** (unused on
  `main` and in every PR). Nothing was published from this slice.
- **Family:** the block halves of the three remaining magnets
  (`layered_magnet`, `fluxuated_magnetite`, `netherite_magnet`) - registration,
  `#createnewage:magnet` block+item tags, `#minecraft:mineable/pickaxe`,
  self-drop loot, place/readback - plus their magnetic-force values in
  `src/runtime.rs`. Their recipes stay blocked on the overcharged items
  (energising), and the generator-coil behaviour stays
  `blocked(parent-surface: create_reborn:kinetic_network_join)`.
- **Jar re-derived at the gate** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`,
  sha256 `a217ea21…4717`): blockstates, block/item models and textures for the
  three, self-drop loot with `survives_explosion`, the `magnet` block+item tag
  entries, `#minecraft:mineable/pickaxe`, lang keys
  `block.create_new_age.{layered_magnet,fluxuated_magnetite,netherite_magnet}`
  and creative-tab entries. The upstream `CNABlocks` registers them as
  `ImplementedMagnetBlock.simple(4|8|24)` (the force values the runtime docs
  cite, same source-read basis as the magnetite's force 1 in Slice 14); their
  recipes need `overcharged_iron`/`overcharged_gold`/`overcharged_diamond`, so
  they stay unshipped.
- **Carried** (our namespace; every asset regenerated by `tools/gen_assets.py`,
  `--check` clean, 50 files, 0 jar-derived bytes):
  - blocks `createnewage:{layered_magnet,fluxuated_magnetite,netherite_magnet}`
    on the `minecraft:stone` template, hardness 5.0, explosion resistance 7.0,
    `requires_tool=true` (upstream `requiresCorrectToolForDrops`), stone sounds;
  - self-drop loot with `survives_explosion` for each;
  - `#createnewage:magnet` block+item tags now carry all five magnets;
    `#minecraft:mineable/pickaxe` gains the three; creative tab and lang keys;
  - blockstates, full-cube models, item definitions and procedurally generated
    textures.
- **`src/runtime.rs`:** `LAYERED_MAGNET`/`_FORCE` (4), `FLUXUATED_MAGNETITE`/
  `_FORCE` (8), `NETHERITE_MAGNET`/`_FORCE` (24); `magnetic_force` covers them;
  five new tests (`every_magnet_has_its_upstream_force`,
  `the_magnet_family_tags_carry_every_magnet`,
  `the_remaining_magnets_join_the_pickaxe_tag`,
  `each_remaining_magnet_drops_itself`,
  `the_remaining_magnets_declare_the_magnet_block_shape`).
- **TDD red, hosted:** run **51039307734** (branch head `98b37a2`): ladder
  failure `EXIT:101`, `43 passed; 5 failed` - exactly the five new tests;
  the e2e job was **skipped** by the `needs: ladder` gate.
- **TDD green, hosted:** run **51040496758** (branch head `8655574f`,
  backend github per the availability-aware route: github 17/20 eligible while
  sengi was at capacity, groundbox quota-exhausted, circle unavailable and
  cloudflare platform-ineligible):
  `fmt --check EXIT:0`, clippy `EXIT:0` (0 warnings), **48 passed** unit tests;
  package build **×2 byte-identical** (`BUILD_CMP=identical`, 57,584 B, sha256
  `855d0ea887ee6fee6675fab639704efd1bb218dc7e178bfad6c45126535e242d`),
  `CHECK_EXIT=0`, `FITS_EXIT=0`. e2e success: default leg **PASS + EXIT:0**,
  inverted SELFTEST leg **FAIL + EXIT:1**
  (`FAIL: SELFTEST inverted craft assertion (selftest, must fail): expected
  empty result, observed 1 createnewage:copper_wire_block (copper_wire_block
  craft happened)`).
- **In-game assertions (default leg, same run):**
  - the three magnets `setblock` at 0,100,0..2 read back exactly
    `createnewage:layered_magnet` / `createnewage:fluxuated_magnetite` /
    `createnewage:netherite_magnet`;
  - `#createnewage:magnet` matches each of the three blocks and does not match
    `minecraft:stone` (the control);
  - `#minecraft:mineable/pickaxe` matches each;
  - the item half of `#createnewage:magnet` matches each magnet in the hotbar
    and does not match the stone item;
  - a diamond pickaxe breaks each for exactly 1 of itself
    (`drops:{createnewage:<magnet>:1}`) and the item is collected.
- **Screenshot (same run, `--offscreen`):** one frame read-open
  (`magnet-and-wire.png`, sha256 `bd2be286…f7ee`): the nine-block row on the End
  floor with the magnet-family faces (thorium ore, the red-striped magnets, the
  cyan fluxuated pattern, the netherite frame) under and beside the crosshair,
  the chat overlay carrying exactly the phase's `Changed the block at N, 100, 0`
  lines and the teleport line; agrees with the parsed assertions. Verdict in
  `shots-verdict-51040496758.txt`, PNG deleted (manifest kept).
- **Package:** delivered `createnewage.hmod` **57,584 B**, sha256
  `855d0ea887ee6fee6675fab639704efd1bb218dc7e178bfad6c45126535e242d`,
  deployed by `gh-slice.sh mirror` from `hmod-package-51040496758`.
- **Coverage:** the `fluxuated_magnetite, layered_magnet, netherite_magnet` row
  is now `tested` for the block half; their recipes stay
  `blocked(dependency: createnewage:overcharged_iron / overcharged_gold /
  overcharged_diamond)` and the generator-coil force read stays blocked on the
  parent's kinetic network.

## Slice 16 (0.1.7): basic motor block half at c666da0, hosted

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 ae443057c7c261ec4a880b9be5833d20810f4df83cb5783e192b27cc6dd03f9c, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

- **Pin:** Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + mixins
  `4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.114, Minecraft 26.3
  (the 2026-12-23 campaign re-pin; this is the port's first slice on it, re-cut with
  `repin-port.sh createnewage --bump patch --apply`).
- **Gate:** `licence-gate.py createnewage` exit 0 (`BSD-3-Clause -> dispatchable`),
  `dispatch-gate.py createnewage` exit 0 (`OURS on main ... publish an Update`).
  Registry `main` carried **0.1.6** (57,584 B, sha256 `855d0ea8…242d`) above
  0.1.5…0.1.0, and there was **no open `submit/createnewage-*` PR**; the delivered
  `.hmod` and both manifests were 0.1.6 at the gate, so this slice is **0.1.7**
  (one patch bump, never twice).
- **Family:** the `basic_motor` block half - the motors row of the coverage table,
  and the port's own recorded `## Next slice` in the Slice 15 report (the first
  magnet consumer whose recipe is fully ingredient-expressible: 6 iron nuggets +
  our `magnetite_block` + the parent's `andesite_casing` and `shaft`). The
  behaviour half stays `blocked(parent-surface: create_reborn:kinetic_network_join)`:
  the parent was re-measured at this gate and registers **0** `horizon:kinetic` /
  `KineticHandler` providers (the c666da0 capability is engine-level) and has **0**
  `with_mod_block_entity` interop, so no foreign block can drive or join its
  network.
- **Jar re-derived at the gate** (`create-new-age-1.2.0+neoforge-mc1.21.1.jar`,
  sha256 `a217ea21…4717`): blockstate with the 6 facing variants over the
  horizontal/vertical models, the two block models + item model + texture, the
  self-drop loot table with `survives_explosion`, `#minecraft:mineable/pickaxe`
  only, the shaped recipe `NNN/MCS/NNN` (6× iron nugget, magnetite, casing, shaft
  → 1), the recipe advancement whose `inventory_changed` criterion names the
  magnetite block, and the lang keys `block.create_new_age.basic_motor` plus the
  tooltips.
- **Upstream behaviour measured** (read-only clone of the BSD-3 repo at commit
  `57f66eb`; behaviour only, no code copied): `MotorBlock` extends
  `DirectionalKineticBlock` (6 facings, axis shapes 2..14 across and 0..16 along,
  `requiresCorrectToolForDrops`, `noOcclusion`, strength 3.0, pickaxe tag);
  `MotorBlockEntity` is a `GeneratingKineticBlockEntity` holding a
  `SimpleEnergyStorage` of the variant capacity (basic **16,000 FE**): it spends
  `needed = ceil(stress × motorSUMultiplier × suToEnergy)` FE per tick (**15** with
  the defaults 512 × 1.0 × 0.029296875), generates the scroll-box speed only while
  it can extract, sets `actualStress = ceil(stress × multiplier ×
  extracted/needed)`, adds `|actualStress/actualSpeed|` stress capacity, and the
  speed box clamps to ±`basicMotorSpeed` (**128**) with default **16**.
- **Carried** (our namespace; every asset regenerated by `tools/gen_assets.py`,
  `--check` clean, 0 jar-derived bytes):
  - block `createnewage:basic_motor` on the `minecraft:end_rod` template (6
    facings, default `north` as `BlockStateProperties.FACING` defaults), hardness
    3.0 / explosion resistance 3.0 / `requires_tool=true` / `occludes=false` /
    stone sounds, with the axis shapes in block units: up/down
    `[0.125, 0.0, 0.125, 0.875, 1.0, 0.875]`, north/south
    `[0.125, 0.125, 0.0, 0.875, 0.875, 1.0]`, east/west
    `[0.0, 0.125, 0.125, 1.0, 0.875, 0.875]`;
  - shaped recipe with the parent ids `create_reborn:{andesite_casing,shaft}`
    and our `createnewage:magnetite_block`; self-drop loot;
    `#minecraft:mineable/pickaxe` (the only upstream tag); the recipe
    advancement written in 26.3's shape (`recipes`, not the jar's 1.21.1
    `recipe` - the upstream defect fixed since Slice 8); lang key; blockstate,
    models, item definition and a procedurally generated texture.
- **`src/runtime.rs`:** `BASIC_MOTOR`, `IRON_NUGGET`,
  `BASIC_MOTOR_{CAPACITY,SPEED,STRESS,DEFAULT_SPEED}`, `MOTOR_SU_MULTIPLIER`,
  `SU_TO_ENERGY`, `BASIC_MOTOR_PATTERN`, `craft_basic_motor`,
  `motor_energy_per_tick`, `motor_generated_stress`, `motor_added_capacity`,
  `motor_speed_is_valid`; 11 new tests (**59** total).
- **TDD red, hosted:**
  - **51428776322** (head `667a01c`): preparatory - `fmt --check` diff on two
    assert lines, `EXIT:1`, no test ran.
  - **51430543125** (head `8e51734`): the proper red - `54 passed; 5 failed`,
    exactly the five rule tests (`a_motor_burns_fifteen_fe_a_tick`,
    `a_motor_turns_partial_energy_into_proportional_stress`,
    `motor_added_capacity_follows_stress_over_speed`,
    `motor_speed_stays_within_its_variant_bounds`,
    `six_iron_nuggets_a_magnetite_a_casing_and_a_shaft_make_the_motor`);
    `fmt EXIT:0`; the e2e job was **skipped** by the `needs: ladder` gate. Every
    data-file test already passed, so the red isolates the missing rules.
  - **51432359904** (`a61391d`), **51434483678** (`9ce3084`) and
    **51440042839** (`4228da5`): preparatory reds from the implementation
    pushes - `fmt` signature reflow, then `clippy::assertions_on_constants` on
    the default-speed assert, then `fmt` again on that assert; each was fixed
    from the logged diff before the next push.
- **TDD green, hosted:** run **51446890655** (head `98ebf47`): `fmt --check
  EXIT:0`, clippy `EXIT:0` (0 warnings), **59 passed** unit tests; package build
  **×2 byte-identical** (`BUILD_CMP=identical`, 62,699 B, sha256
  `d574b2d612b58e66deb6aec6dcf67708fc485bebf155d9f715990081e52f74d3`),
  `CHECK_EXIT=0`, `FITS_EXIT=0` (`c666da0  made for`). e2e success: default leg
  **PASS + EXIT:0**, inverted SELFTEST leg **FAIL + EXIT:1**
  (`FAIL: SELFTEST inverted craft assertion (selftest, must fail): expected
  empty result, observed 1 createnewage:copper_wire_block (copper_wire_block
  craft happened)`).
- **In-game assertions (default leg, same run):**
  - craft `6 iron_nugget + 1 magnetite + 1 casing + 1 shaft ->
    {"count": 1, "item": "createnewage:basic_motor", "slot": 200}`, after take
    `basic_motor=1 iron_nugget=0 magnetite=0 andesite_casing=0 shaft=0`; the
    5-nugget control answers `null`;
  - place/readback `createnewage:basic_motor[facing=up]` at 2,100,1 and
    `createnewage:basic_motor[facing=north]` at 2,100,2;
  - `#minecraft:mineable/pickaxe` matches it, `#minecraft:mineable/axe` does not;
  - diamond pickaxe break `drops:{createnewage:basic_motor:1}` (1 collected);
    bare-hand break turns it to air with `drops:{}` (`requires_tool` is real);
  - the recipe advancement grants by id and answers "already have it" on the
    second grant.
- **Screenshot (same run, `--offscreen`):** one frame read-open
  (`magnet-and-wire.png`, sha256 `ae443057…3f9c`): the End-floor block row from
  the near end - the netherite magnet at the look target, the grey basic motor
  with its orange shaft centre and glow ring at the right edge beside it, the
  cyan fluxuated magnetite, the red-striped layered magnet - with the chat
  overlay carrying exactly the phase's `Changed the block at 3..10, 100, 0`
  lines and the teleport line; agrees with the parsed assertions (individual
  small-block identity at row distance is resolution-limited, so the frame is
  corroboration on top of the primary parsed replies). Verdict in
  `shots-verdict-51446890655.txt`, PNG deleted (manifest kept).
- **Package:** delivered `createnewage.hmod` **62,699 B**, sha256
  `d574b2d612b58e66deb6aec6dcf67708fc485bebf155d9f715990081e52f74d3`,
  deployed by `gh-slice.sh mirror` from `hmod-package-51446890655`;
  `SHOT_GATE=PASS frames=1`.
- **Coverage:** the motors row's block half for `basic_motor` is now `tested`;
  its kinetic/energy behaviour stays `blocked(parent-surface:
  create_reborn:kinetic_network_join)` as do the other motors', the energisers',
  the generator coil's and the Stirling engine's.

## Slice 17 (0.1.8): basic motor kinetic source on horizon:kinetic at ee172b7, hosted

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 120c29f3fceb074985124ff85b2991a111746babe0f6dbf2ded1dcc8e7712760, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

- **Pin:** Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84` + mixins
  `4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.123, Minecraft 26.4.1
  (the 2026-12-24 campaign re-pin; the port was re-cut with
  `repin-port.sh createnewage --bump none --apply`). The tree already carried
  version 0.1.8 for this slice's product change, which was unused on `main`
  (main carried 0.1.7) and in every open PR, so the re-cut did not bump again
  (never double-bump).
- **Gates (before recording):** `licence-gate.py createnewage` exit 0
  (`BSD-3-Clause -> dispatchable`), `dispatch-gate.py createnewage` exit 0
  (`OURS on main ... publish an Update`). Registry `main` carries **0.1.7**
  (62,699 B, sha256 `d574b2d6…74d3`) above 0.1.6…0.1.0, and there is **no open
  `submit/createnewage-*` PR**. Nothing was published from this slice.
- **Family:** the kinetic/energy re-gate now that the SDK ships
  `horizon:kinetic` (`KineticHandler`, `KineticNode`, `KineticGraph`,
  `kinetic_speed_at/info_at/graph_at`). The parent's own network was re-measured
  at this gate: `ports/create_reborn` 0.1.40 has **0** `KINETIC` /
  `KineticHandler` / `KineticNode` / `horizon:kinetic` hits in `src/` and `data/`
  and **0** `with_mod_block_entity` interop, so the parent still registers no
  kinetic providers. The SDK does let a mod register its own source and sink,
  so the slice implements the motor as the port's own kinetic source: a
  `horizon:kinetic` capability provider on `createnewage:basic_motor` answering
  a `KineticNode::shaft(axis).generating(speed, capacity)` along its facing
  axis, with two harness commands (`/createnewage motor charge <pos> <amount>`
  and `/createnewage motor readout <pos>`). `kinetic.rs` at ee172b7 is
  byte-identical to c666da0.
- **Upstream behaviour pinned** (read-only BSD-3 repo at commit `57f66eb`, same
  basis as Slice 16): `MotorBlockEntity` is a `GeneratingKineticBlockEntity`
  holding a `SimpleEnergyStorage` of the variant capacity (basic **16,000 FE**),
  generating the default **16** rpm (clamped ±128) while it can extract, spending
  `ceil(stress × su_multiplier × su_to_energy)` = **15 FE/tick** at 512 SU and
  adding `|actual_stress / actual_speed|` = **32 SU** of capacity at 16 rpm.
- **New-pin API adaptations (ee172b7 vs c666da0):**
  - `BlockEntityPart: BlockPart` is now a supertrait bound, so `MotorPart`
    implements both (empty `BlockPart` + `BlockEntityPart` impls);
  - `Registrar::block_capability`'s provider closure is now
    `|host: &mut dyn ServerHost, at: BlockSide, state: BlockState, entity: Option<BlockEntityRef>| -> Option<Box<T>>`
    (the old 6-arg discovery `offer` form moved to `block_capability_offer`);
    the motor provider reads its facing with
    `at.level.block_property(&*host, at.pos, "facing")` and its saved FE with
    `entity.data(&*host)`.
- **Harness adaptation (26.4.1 wording):** the unknown-advancement refusal now
  reads `Can't find element 'createnewage:recipes/misc/not_an_advancement' of
  type 'minecraft:advancement'` (at 26.3 it read `Unknown advancement`); the
  e2e accepts either phrasing and still fails if the id is granted. Recorded as
  a game-version reply change, not a product defect.
- **Carried / changed (our namespace, `src/runtime.rs` + `src/lib.rs`):**
  - runtime: `MOTOR_ENERGY` (`"energy"` saved-compound key), `motor_axis`,
    `motor_kinetic_speed` (0 dry / `BASIC_MOTOR_DEFAULT_SPEED` = 16.0 with any
    FE), `motor_kinetic_capacity` (0 dry / 32.0 at 16 rpm),
    `motor_energy_after_charge` (saturating, clamped to 16,000),
    `motor_readout` (`createnewage motor kinetic_speed_at=<one decimal> energy=<n>`);
    four new tests (63 total);
  - glue: `MotorPart` (`BlockPart` + `BlockEntityPart`), the `KINETIC` block
    capability provider, `motor_direction`, `decode_motor_energy`,
    `is_basic_motor`, `motor_energy_from`, `write_motor_energy` (writes the
    BE saved compound via `merge_data`), `MotorKineticHandler`, and the two
    `/createnewage motor …` commands;
  - the FE change moved into `motor_energy_after_charge` and `motor_readout`
    gained the one-decimal speed when the rules were stubbed for the red leg.
- **TDD red, hosted:** run **51615058650** (head `5aac7be`): `fmt EXIT:0`,
  unit `60 passed; 3 failed` `EXIT:101` — exactly
  `a_charged_motor_generates_its_default_speed_and_stress`,
  `charging_a_motor_stops_at_its_buffer_capacity`,
  `the_motor_readout_keeps_one_decimal_for_the_speed`; the e2e job was
  **skipped** by the `needs: ladder` gate. Preparatory reds before it:
  **51472690144** (c666da0, prior owner: `fmt` diff, `EXIT:1`), **51608652553**
  (ee172b7 compile `E0277`/`E0593`, `EXIT:101`), **51610878421** (`fmt EXIT:1`),
  **51612473028** (ee172b7 compile `E0599`, `EXIT:101`). An intermediate green
  attempt **51615975122** had ladder success and an e2e failure at the old
  `Unknown advancement` wording; it is superseded by the green run below.
- **TDD green, hosted:** run **51621310214** (head `dad5348`, `test/github-actions-createnewage`,
  backend github): `fmt EXIT:0`, clippy `EXIT:0` (0 warnings), **63 passed**
  unit tests; package build **×2 byte-identical** (`BUILD_CMP=identical`,
  **66,304 B**, sha256
  `be9ee20dfcabc8a085f1199fbb213e1351dc61e0c7cda387acf1f35b223a35e1`),
  `CHECK_EXIT=0`, `FITS_EXIT=0` (ee172b7). e2e success: default leg
  **PASS + EXIT:0**, inverted SELFTEST leg **FAIL + EXIT:1** (`FAIL: SELFTEST
  inverted motor speed assertion (selftest, must fail): expected
  kinetic_speed_at=0.0 at the driven motor, observed kinetic_speed_at=16.0`).
- **In-game assertions (default leg, same run):** two stacked
  `createnewage:basic_motor[facing=up]` at 6,100,5 and 6,101,5; unpowered
  readout answers `createnewage motor kinetic_speed_at=0.0 energy=0`; the charge
  command answers `createnewage motor energy=1000`; the charged upper motor
  reads `createnewage motor kinetic_speed_at=16.0 energy=1000`; the driven lower
  motor reads `createnewage motor kinetic_speed_at=16.0 energy=0` through the
  network; `OK motor kinetic: dry network 0.0, charged source 16.0, neighbour
  reads 16.0 through the network`. The SELFTEST leg runs the same phase with
  the driven expectation inverted to `0.0` and fails naming the observed
  `16.0` (`EXIT:1`).
- **Screenshot (same run, `--offscreen`):** one frame read-open
  (`magnet-and-wire.png`, sha256
  `120c29f3fceb074985124ff85b2991a111746babe0f6dbf2ded1dcc8e7712760`): the End
  floor row from 7.5,101,2.5 — netherite magnet at the look target with the
  cyan fluxuated magnetite and red-striped layered magnet to its left and the
  grey basic motor with its orange shaft centre at the right edge — with the
  chat overlay carrying the phase's `Changed the block at 2..10, 100, 0` lines
  and the teleport; agrees with the parsed assertions (small-block identity at
  row distance is resolution-limited, the frame is corroboration). Verdict in
  `shots-verdict-51621310214.txt`, PNG deleted, manifest kept,
  `SHOT_GATE=PASS frames=1`.
- **Package:** delivered `createnewage.hmod` **66,304 B**, sha256
  `be9ee20dfcabc8a085f1199fbb213e1351dc61e0c7cda387acf1f35b223a35e1`,
  deployed by `gh-slice.sh mirror` from `hmod-package-51621310214`;
  manifests and Cargo version **0.1.8**.
- **Coverage:** the motors row now records the `basic_motor` kinetic source
  half as `tested` (Slice 17) while the energisers', generator_coil's and
  Stirling engine's kinetic/energy behaviour stays `blocked(parent-surface:
  create_reborn:kinetic_network_join)`; the connector's energy-flow half stays
  `blocked(kinetic-source: create_reborn:kinetic_network_join)` — the port's
  own `horizon:kinetic` motor source exists, but the connector network still
  has no FE producer/consumer path or readout, and the motor's FE is a
  harness-set saved-compound value (no block energy capability declared and no
  per-tick FE drain yet — `block_entity_tick` is not hooked, so the stored FE
  stays put and the speed stays 16.0 once charged).

## Changelog

- 0.1.8 — basic motor kinetic source on the pin's `horizon:kinetic` capability
  at ee172b7/26.4.1: `basic_motor` answers a generating shaft node along its
  facing axis (16 rpm / 32 SU while its FE buffer is non-empty, 0.0 / 0 SU dry)
  from a block capability provider, with `/createnewage motor charge <pos>
  <amount>` and `/createnewage motor readout <pos>` harness commands; the
  variant's capacity/speed/stress rules and the 15 FE/tick stress maths stay in
  `src/runtime.rs` (4 new tests, 63 total); ee172b7 API adaptations
  (`BlockEntityPart: BlockPart`, new 4-arg `block_capability` provider) and the
  26.4.1 unknown-advancement refusal wording accepted in the e2e. Hosted green
  run 51621310214: 63 tests, package 66,304 B `be9ee20d…35e1`, e2e PASS +
  EXIT:0, SELFTEST FAIL + EXIT:1 (motor speed inversion), 1 frame
  read-open/deleted, SHOT_GATE=PASS; red 51615058650 (60 passed, 3 failed).
  Energy flow stays `blocked(kinetic-source: create_reborn:kinetic_network_join)`
  and the motor has no per-tick FE drain yet.

- 0.1.7 — basic motor block half at c666da0 (the 2026-12-23 re-pin; first slice
  on it): `basic_motor` on the end_rod template (6 facings, axis shapes in block
  units, 3.0/3.0, requires tool), the NNN/MCS/NNN recipe from six iron nuggets,
  our `magnetite_block` and the parent's casing + shaft, self-drop loot,
  `#minecraft:mineable/pickaxe` and its recipe advancement; the variant's
  capacity/speed/stress (16,000 FE / 128 rpm / 512 SU), the 15 FE/tick rule and
  the stress/capacity maths pinned in `src/runtime.rs` (11 new tests, 59 total).
  The kinetic half stays `blocked(parent-surface:
  create_reborn:kinetic_network_join)`. Hosted run 51446890655: 59 tests,
  package 62,699 B `d574b2d6…74d3`, e2e PASS + EXIT:0, SELFTEST EXIT:1, 1 frame
  read-open/deleted, SHOT_GATE=PASS. Red run 51430543125: 54 passed, 5 failed
  (exactly the five new rules).

- 0.1.6 — remaining magnet blocks: layered_magnet (force 4),
  fluxuated_magnetite (8) and netherite_magnet (24) on the stone template
  (5.0/7.0, requires tool) with self-drop loot, all five magnets in
  `#createnewage:magnet` block+item and `#minecraft:mineable/pickaxe`,
  regenerated assets and five new runtime tests (48 total). Their recipes stay
  blocked on the overcharged items. Hosted run 51040496758: 48 tests, package
  57,584 B `855d0ea8…242d`, e2e PASS + EXIT:0, SELFTEST EXIT:1, 1 frame
  read-open/deleted. Red run 51039307734: 43 passed, 5 failed (exactly the five
  new tests).
- 0.1.5 — magnetite block + thorium ore block halves: magnetite_block
  (magnetic force 1, stone template 5.0/7.0, requires tool) joins
  `#createnewage:magnet` and `#minecraft:mineable/pickaxe`; thorium_ore
  (3.5/3.5, requires tool) with the thorium item it drops, pickaxe +
  needs_iron_tool tags, and silk-touch/thorium loot. World generation stays
  `blocked(create:config_filter)`. Hosted run 51032094539: 43 tests, package
  51,035 B `031e4ef8…9718`, e2e PASS + EXIT:0, SELFTEST EXIT:1, 1 frame
  read-open/deleted (run 51027283874 was superseded: its package carried the
  pre-0.1.5 README). Red run 51025099723: 37 passed, 6 failed (exactly the six
  new tests).
- 0.1.4 — carbon brushes + basic energiser block halves: brushes on the
  end_rod template (6 facings) with the AAA/CSC/AAA recipe from andesite
  alloy, coal and a shaft; energiser on the horizontal template (4 facings)
  with the shapeless casing + lightning rod recipe; both with self-drop loot,
  pickaxe/axe tag rows, recipe advancements and regenerated assets. The
  kinetic/energy behaviour stays
  `blocked(parent-surface: create_reborn:kinetic_network_join)`. Hosted run
  50949166982: 37 tests, package 45,126 B `7f778669…f8d9`, e2e PASS + EXIT:0,
  SELFTEST EXIT:1, 1 frame read-open/deleted. Red run 50946639454: 35 passed,
  2 failed (exactly the two new rules).
- 0.1.3 — electrical connector block half + pure wire network rules: 12
  facing×mode states on the end_rod template, the copper wire's linking use
  (both block entities save the link), the parent wrench's mode cycle,
  `/createnewage connector paths` readout, `WireGraph`/`PathBudget` rules with
  14 new runtime tests, the connector recipe/advancement/loot, and the shapes
  corrected from pixels to block units. Energy flow stays
  `blocked(kinetic-source: create_reborn:kinetic_network_join)`. Hosted run
  50928060759: 28 tests, package 37,404 B `7acdad47…33e6`, e2e PASS + EXIT:0,
  SELFTEST EXIT:1, 1 frame read-open/deleted.
- 0.1.2 — wire-block tool tags (`#minecraft:mineable/axe`,
  `#minecraft:mineable/pickaxe`, `#minecraft:needs_stone_tool`) and the three
  recipe-unlock advancements (26.3 `recipes` condition; `c:dusts/redstone`
  declared for the magnet). Hosted e2e proves the tag membership with
  stone/dirt controls, the advancement grants and criteria, and keeps the
  earlier loot phases green.
- 0.1.1 — redstone magnet family: block/item, regenerated texture/model/lang,
  shaped recipe (2 per craft, `c:` tags declared), self-drop loot,
  `#createnewage:magnet` block+item tags, `#minecraft:mineable/pickaxe`,
  creative-tab entry; `magnetic_force` = 2 in runtime. Hosted e2e proves the
  recipe with consumption, place/readback, tags, pickaxe vs bare-hand loot and
  the inverted SELFTEST.
- 0.1.0 — first slice: standalone copper wire family (block + item, both
  vanilla recipes, loot), BSD-3-Clause, assets regenerated (0 jar bytes).
  Energy wiring blocked on `create_reborn:electrical_connector`.
