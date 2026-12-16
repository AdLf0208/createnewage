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
| copper_wire_block (1) | tested — craft/place/readback/loot in e2e |
| copper_wire item (1) | tested — given, consumed by craft, produced by uncraft (exact counts) |
| copper_wire_block + copper_wire recipes (2 of 55) | tested — crafting table, output + consumption parsed |
| electrical_connector, energisers/motors/generators, heat family, reactor, magnets, overcharged wires, thorium, circuits (35 blocks, 16 items, 53 recipes) | blocked(parent-surface: create_reborn:<id>) per table above |
| redstone_magnet | not ported — slice scope |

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

## Changelog

- 0.1.0 — first slice: standalone copper wire family (block + item, both
  vanilla recipes, loot), BSD-3-Clause, assets regenerated (0 jar bytes).
  Energy wiring blocked on `create_reborn:electrical_connector`.
