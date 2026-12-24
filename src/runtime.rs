//! Pure rules for the Create New Age families this port ships: the wire
//! crafting counts and the magnetic force a generator coil reads.
//! No game types here — the data files carry the same shapes, and these tests
//! pin the counts the recipes must produce (4 wires <-> 1 block, upstream
//! `recipe/shaped/copper_wire_block.json` + `recipe/shapeless/copper_wire.json`)
//! and the force values the coil sums (upstream `CNABlocks` and
//! `GeneratorCoilBlockEntity.calculateStressApplied`).
//!
//! The generator coil itself is NOT ported (it is a Create kinetic block
//! entity), so nothing in game calls [`coil_magnet_stress`] yet: the magnet
//! block's in-game half is its `createnewage:magnet` tag membership.

/// The standalone wire item id under this port's own namespace.
pub const COPPER_WIRE: &str = "createnewage:copper_wire";

/// The placeable wire block id under this port's own namespace.
pub const COPPER_WIRE_BLOCK: &str = "createnewage:copper_wire_block";

/// Wires packed into one wire block (2x2 shaped recipe).
pub const WIRES_PER_BLOCK: u32 = 4;

/// The magnet block id under this port's own namespace.
pub const REDSTONE_MAGNET: &str = "createnewage:redstone_magnet";

/// Magnetic force of [`REDSTONE_MAGNET`]: upstream registers it as
/// `ImplementedMagnetBlock.simple(2)` (`CNABlocks.REDSTONE_MAGNET`).
pub const REDSTONE_MAGNET_FORCE: u32 = 2;

/// The magnetite block id under this port's own namespace.
pub const MAGNETITE_BLOCK: &str = "createnewage:magnetite_block";

/// Magnetic force of [`MAGNETITE_BLOCK`]: upstream registers it as
/// `ImplementedMagnetBlock.simple(1)` (`CNABlocks.MAGNETITE_BLOCK`).
pub const MAGNETITE_BLOCK_FORCE: u32 = 1;

/// The layered magnet block id under this port's own namespace.
pub const LAYERED_MAGNET: &str = "createnewage:layered_magnet";

/// Magnetic force of [`LAYERED_MAGNET`]: upstream registers it as
/// `ImplementedMagnetBlock.simple(4)` (`CNABlocks.LAYERED_MAGNET`).
pub const LAYERED_MAGNET_FORCE: u32 = 4;

/// The fluxuated magnetite block id under this port's own namespace.
pub const FLUXUATED_MAGNETITE: &str = "createnewage:fluxuated_magnetite";

/// Magnetic force of [`FLUXUATED_MAGNETITE`]: upstream registers it as
/// `ImplementedMagnetBlock.simple(8)` (`CNABlocks.FLUXUATED_MAGNETITE`).
pub const FLUXUATED_MAGNETITE_FORCE: u32 = 8;

/// The netherite magnet block id under this port's own namespace.
pub const NETHERITE_MAGNET: &str = "createnewage:netherite_magnet";

/// Magnetic force of [`NETHERITE_MAGNET`]: upstream registers it as
/// `ImplementedMagnetBlock.simple(24)` (`CNABlocks.NETHERITE_MAGNET`).
pub const NETHERITE_MAGNET_FORCE: u32 = 24;

/// Magnet positions a generator coil reads around itself
/// (`GeneratorCoilBlockEntity.magnetPositions`: a ring of 12, two blocks out).
pub const COIL_MAGNET_POSITIONS: usize = 12;

/// Crafts wire blocks from a 2x2 grid of optional item ids: exactly one block
/// when all four slots hold `copper_wire`, otherwise `None`.
#[must_use]
pub fn craft_wire_block(grid: [Option<&str>; 4]) -> Option<u32> {
    grid.iter()
        .all(|slot| *slot == Some(COPPER_WIRE))
        .then_some(1)
}

/// Uncrafts wire blocks back into wires (shapeless reverse recipe).
#[must_use]
pub fn uncraft_wire_block(blocks: u32) -> u32 {
    blocks * WIRES_PER_BLOCK
}

/// Magnetic force one block contributes to a generator coil: the block's
/// `IMagneticBlock.getStrength`, and 0 for anything that is not a magnet.
#[must_use]
pub fn magnetic_force(block: &str) -> u32 {
    match block {
        REDSTONE_MAGNET => REDSTONE_MAGNET_FORCE,
        MAGNETITE_BLOCK => MAGNETITE_BLOCK_FORCE,
        LAYERED_MAGNET => LAYERED_MAGNET_FORCE,
        FLUXUATED_MAGNETITE => FLUXUATED_MAGNETITE_FORCE,
        NETHERITE_MAGNET => NETHERITE_MAGNET_FORCE,
        _ => 0,
    }
}

/// The magnet stress a generator coil reads from the blocks around it: the
/// sum of their forces over [`COIL_MAGNET_POSITIONS`] positions
/// (`GeneratorCoilBlockEntity.calculateStressApplied`).
#[must_use]
pub fn coil_magnet_stress(magnets: [Option<&str>; COIL_MAGNET_POSITIONS]) -> u32 {
    magnets.into_iter().flatten().map(magnetic_force).sum()
}

/// Tool tags the 1.2.0 jar puts [`COPPER_WIRE_BLOCK`] in: an axe and a
/// pickaxe mine it, and a stone tool is the minimum for drops
/// (`data/minecraft/tags/block/{mineable/axe,mineable/pickaxe,needs_stone_tool}.json`).
pub const WIRE_BLOCK_TOOL_TAGS: [&str; 3] = [
    "minecraft:mineable/axe",
    "minecraft:mineable/pickaxe",
    "minecraft:needs_stone_tool",
];

/// The recipe-unlock advancements this port carries, as
/// `(advancement id, recipe id)` pairs. Upstream ships one
/// `advancement/recipes/misc/{shaped,shapeless}/<recipe>.json` per carried
/// recipe; ours are renamed to our recipe ids.
pub const RECIPE_ADVANCEMENTS: [(&str, &str); 6] = [
    (
        "createnewage:recipes/misc/copper_wire_block",
        "createnewage:copper_wire_block",
    ),
    (
        "createnewage:recipes/misc/copper_wire",
        "createnewage:copper_wire",
    ),
    (
        "createnewage:recipes/misc/redstone_magnet",
        "createnewage:redstone_magnet",
    ),
    (
        "createnewage:recipes/misc/electrical_connector",
        "createnewage:electrical_connector",
    ),
    (
        "createnewage:recipes/misc/carbon_brushes",
        "createnewage:carbon_brushes",
    ),
    (
        "createnewage:recipes/misc/basic_energiser",
        "createnewage:basic_energiser",
    ),
];

/// The conventional tag the magnet recipe advancement tests in its
/// `inventory_changed` criterion (`#c:dusts/redstone`).
pub const REDSTONE_DUST_TAG: &str = "#c:dusts/redstone";

// ---------------------------------------------------------------------------
// Carbon brushes + basic energiser (slice 12): the block half of two machines
// whose energy behaviour needs the parent's kinetic network.
// ---------------------------------------------------------------------------

/// The carbon brushes block id under this port's own namespace.
pub const CARBON_BRUSHES: &str = "createnewage:carbon_brushes";

/// The basic energiser block id under this port's own namespace.
pub const BASIC_ENERGISER: &str = "createnewage:basic_energiser";

/// The parent Create andesite alloy item (our `create_reborn:` id).
pub const ANDESITE_ALLOY: &str = "create_reborn:andesite_alloy";

/// The parent Create shaft item.
pub const SHAFT: &str = "create_reborn:shaft";

/// The parent Create andesite casing block item.
pub const ANDESITE_CASING: &str = "create_reborn:andesite_casing";

/// The coal the brushes recipe needs.
pub const COAL: &str = "minecraft:coal";

/// The lightning rod the energiser recipe needs.
pub const LIGHTNING_ROD: &str = "minecraft:lightning_rod";

/// The 3x3 shaped pattern of the carbon brushes recipe, row-major (upstream
/// `recipe/shaped/carbon_brushes.json`: `AAA/CSC/AAA`).
pub const CARBON_BRUSHES_PATTERN: [&str; 9] = [
    ANDESITE_ALLOY,
    ANDESITE_ALLOY,
    ANDESITE_ALLOY,
    COAL,
    SHAFT,
    COAL,
    ANDESITE_ALLOY,
    ANDESITE_ALLOY,
    ANDESITE_ALLOY,
];

/// The two shapeless ingredients of the basic energiser recipe (upstream
/// `recipe/shapeless/basic_energiser.json`).
pub const BASIC_ENERGISER_INGREDIENTS: [&str; 2] = [ANDESITE_CASING, LIGHTNING_ROD];

/// Crafts the carbon brushes from a 3x3 grid of optional item ids: exactly
/// [`CARBON_BRUSHES_PATTERN`] makes one block.
#[must_use]
pub fn craft_carbon_brushes(grid: [Option<&str>; 9]) -> Option<u32> {
    grid.iter()
        .copied()
        .zip(CARBON_BRUSHES_PATTERN)
        .all(|(slot, wanted)| slot == Some(wanted))
        .then_some(1)
}

/// Crafts the basic energiser from a shapeless pair: one andesite casing and
/// one lightning rod, in any order, make one block.
#[must_use]
pub fn craft_basic_energiser(items: [Option<&str>; 2]) -> Option<u32> {
    let [Some(first), Some(second)] = items else {
        return None;
    };
    let mut pair = [first, second];
    pair.sort_unstable();
    let mut wanted = BASIC_ENERGISER_INGREDIENTS;
    wanted.sort_unstable();
    (pair == wanted).then_some(1)
}

// ---------------------------------------------------------------------------
// Magnetite block + thorium ore (slice 14): the block half of two
// worldgen-carried blocks. Their generation is blocked on Create's own
// placement filter; their blocks, tags and loot are provable in game.
// ---------------------------------------------------------------------------

/// The thorium ore block id under this port's own namespace.
pub const THORIUM_ORE: &str = "createnewage:thorium_ore";

/// The thorium item the ore drops without silk touch.
pub const THORIUM: &str = "createnewage:thorium";

/// The data path of a block tag id: `minecraft:mineable/axe` is
/// `data/minecraft/tags/block/mineable/axe.json`.
#[must_use]
pub fn block_tag_path(tag: &str) -> String {
    let (namespace, path) = tag.split_once(':').expect("tag ids are namespaced");
    format!("data/{namespace}/tags/block/{path}.json")
}

/// The data path of an advancement id: `createnewage:recipes/misc/x` is
/// `data/createnewage/advancement/recipes/misc/x.json`.
#[must_use]
pub fn advancement_path(advancement: &str) -> String {
    let (namespace, path) = advancement
        .split_once(':')
        .expect("advancement ids are namespaced");
    format!("data/{namespace}/advancement/{path}.json")
}

/// Every JSON string literal in `json`, in file order (keys and values).
/// A tiny scanner for this port's own data files: they carry no escaped
/// quotes, so splitting on `"` alternates between the text between literals
/// and the literals themselves.
#[must_use]
pub fn json_strings(json: &str) -> Vec<&str> {
    json.split('"').skip(1).step_by(2).collect()
}

// ---------------------------------------------------------------------------
// Wire network rules: upstream `NetworkPathManager`, `NetworkPath` and
// `NetworkPathConductivityContext` as pure data (no game types).
// ---------------------------------------------------------------------------

/// A connector's block position.
pub type ConnectorPos = [i32; 3];

/// How far one wire may reach, in blocks: upstream `ServerConfig`
/// `maxWireLength`, default 16 (`Wire`/`ElectricWireItem` compare the
/// squared block distance against its square).
pub const MAX_WIRE_LENGTH: u32 = 16;

/// How many links one path search may walk: upstream `maxPathfindingDepth`,
/// default 24.
pub const MAX_PATHFINDING_DEPTH: usize = 24;

/// The wire kinds and what each carries per tick: upstream `WireType`
/// (`COPPER` 1024, `OVERCHARGED_IRON` 2048, `OVERCHARGED_GOLD` 4096,
/// `OVERCHARGED_DIAMOND` 8192, times the config's conductivity multiplier,
/// default 1.0). This slice ships the copper wire only; the others are the
/// pure table the conductivity maths is proved against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WireKind {
    /// `create_new_age:copper_wire`.
    Copper,
    /// `create_new_age:overcharged_iron_wire` (not shipped yet).
    Iron,
    /// `create_new_age:overcharged_golden_wire` (not shipped yet).
    Gold,
    /// `create_new_age:overcharged_diamond_wire` (not shipped yet).
    Diamond,
}

impl WireKind {
    /// Every kind, in upstream declaration order.
    pub const ALL: [Self; 4] = [Self::Copper, Self::Iron, Self::Gold, Self::Diamond];

    /// The conductivity one connection of this wire carries per tick.
    #[must_use]
    pub const fn conductivity(self) -> u64 {
        match self {
            Self::Copper => 1024,
            Self::Iron => 2048,
            Self::Gold => 4096,
            Self::Diamond => 8192,
        }
    }

    /// The saved id of the kind (lower case, unlike upstream's `name()`).
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Copper => "copper",
            Self::Iron => "iron",
            Self::Gold => "gold",
            Self::Diamond => "diamond",
        }
    }

    /// Reads a saved id; an unknown id is `None` (upstream `valueOf` throws).
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }
}

/// One wire link: two connectors and the wire between them, kept in
/// canonical order (the lower position first) so both ends save one edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    /// The lower end's position.
    pub a: ConnectorPos,
    /// The higher end's position.
    pub b: ConnectorPos,
    /// The wire that joins them.
    pub wire: WireKind,
}

impl Link {
    /// The link for a pair, in canonical order, or `None` for a connector
    /// joined to itself.
    #[must_use]
    pub fn new(a: ConnectorPos, b: ConnectorPos, wire: WireKind) -> Option<Self> {
        if a == b {
            return None;
        }
        if a < b {
            Some(Self { a, b, wire })
        } else {
            Some(Self { a: b, b: a, wire })
        }
    }

    /// Whether this link joins exactly the pair `a`-`b`, in either order.
    #[must_use]
    fn joins(self, a: ConnectorPos, b: ConnectorPos) -> bool {
        (self.a == a && self.b == b) || (self.a == b && self.b == a)
    }

    /// The far end of the link from `from`, or `None` when `from` is not an end.
    #[must_use]
    pub fn other(self, from: ConnectorPos) -> Option<ConnectorPos> {
        if self.a == from {
            Some(self.b)
        } else if self.b == from {
            Some(self.a)
        } else {
            None
        }
    }
}

/// Whether `b` is close enough to `a` for a wire: upstream compares the
/// squared block distance against `maxLength²` and refuses only `>`.
#[must_use]
pub fn wire_reaches(a: ConnectorPos, b: ConnectorPos, max_length: u32) -> bool {
    let dx = i64::from(b[0]) - i64::from(a[0]);
    let dy = i64::from(b[1]) - i64::from(a[1]);
    let dz = i64::from(b[2]) - i64::from(a[2]);
    let limit = i64::from(max_length);
    dx * dx + dy * dy + dz * dz <= limit * limit
}

/// What [`WireGraph::link`] did, naming upstream's own answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkOutcome {
    /// The link is new.
    Linked(Link),
    /// The pair already carries a wire (`already_connected`).
    AlreadyLinked,
    /// Both ends are the same connector (`self_connect`).
    SelfLink,
    /// The distance is over the wire's reach (`too_far`).
    TooFar,
}

/// The connector graph of one network: every link, as both ends save it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WireGraph {
    links: Vec<Link>,
}

impl WireGraph {
    /// An empty graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The links, in canonical sorted order.
    #[must_use]
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// Adds a wire between two connectors under upstream's rules.
    pub fn link(&mut self, a: ConnectorPos, b: ConnectorPos, wire: WireKind) -> LinkOutcome {
        if a == b {
            return LinkOutcome::SelfLink;
        }
        if !wire_reaches(a, b, MAX_WIRE_LENGTH) {
            return LinkOutcome::TooFar;
        }
        let Some(link) = Link::new(a, b, wire) else {
            return LinkOutcome::SelfLink;
        };
        if self.links.contains(&link) {
            return LinkOutcome::AlreadyLinked;
        }
        self.links.push(link);
        self.links.sort_unstable();
        LinkOutcome::Linked(link)
    }

    /// Adds a link read from a block entity's saved data.
    pub fn insert_link(&mut self, link: Link) {
        if !self.links.contains(&link) {
            self.links.push(link);
            self.links.sort_unstable();
        }
    }

    /// Removes the link between two connectors; whether one was there.
    pub fn unlink(&mut self, a: ConnectorPos, b: ConnectorPos) -> bool {
        let before = self.links.len();
        self.links.retain(|link| !link.joins(a, b));
        self.links.len() != before
    }

    /// The connectors joined to `at`, with each link's wire, sorted.
    #[must_use]
    pub fn neighbours(&self, at: ConnectorPos) -> Vec<(ConnectorPos, WireKind)> {
        let mut out: Vec<(ConnectorPos, WireKind)> = self
            .links
            .iter()
            .filter_map(|link| link.other(at).map(|other| (other, link.wire)))
            .collect();
        out.sort_unstable();
        out
    }

    /// The wire joining two connectors, when they are linked.
    #[must_use]
    pub fn edge(&self, a: ConnectorPos, b: ConnectorPos) -> Option<WireKind> {
        self.links
            .iter()
            .find(|link| link.joins(a, b))
            .map(|link| link.wire)
    }

    /// The shortest path from `from` to `to`, both ends included, walking at
    /// most `max_depth` links: upstream's breadth-first search, which never
    /// falls back to a longer alternative once the shortest route is found.
    #[must_use]
    pub fn find_path(
        &self,
        from: ConnectorPos,
        to: ConnectorPos,
        max_depth: usize,
    ) -> Option<Vec<ConnectorPos>> {
        if from == to {
            return None;
        }
        let mut visited = vec![from];
        let mut parents: Vec<Option<usize>> = vec![None];
        let mut depths = vec![0usize];
        let mut queue = std::collections::VecDeque::from([0usize]);
        while let Some(index) = queue.pop_front() {
            let node = visited[index];
            if node == to {
                let mut path = Vec::new();
                let mut current = Some(index);
                while let Some(step) = current {
                    path.push(visited[step]);
                    current = parents[step];
                }
                path.reverse();
                return Some(path);
            }
            if depths[index] >= max_depth {
                continue;
            }
            for (neighbour, _) in self.neighbours(node) {
                if !visited.contains(&neighbour) {
                    visited.push(neighbour);
                    parents.push(Some(index));
                    depths.push(depths[index] + 1);
                    queue.push_back(visited.len() - 1);
                }
            }
        }
        None
    }

    /// The conductivity a path carries: its weakest link, or 0 when a step
    /// is not linked (upstream `calculatePathConductivity`).
    #[must_use]
    pub fn path_conductivity(&self, path: &[ConnectorPos]) -> u64 {
        let mut weakest = u64::MAX;
        for pair in path.windows(2) {
            let Some(wire) = self.edge(pair[0], pair[1]) else {
                return 0;
            };
            weakest = weakest.min(wire.conductivity());
        }
        if weakest == u64::MAX { 0 } else { weakest }
    }

    /// Every connector reachable from `from`, one per connector (the shortest
    /// path to each), within `max_depth` links.
    #[must_use]
    pub fn reachable(&self, from: ConnectorPos, max_depth: usize) -> Vec<ConnectorPos> {
        let mut found = Vec::new();
        let mut visited = vec![from];
        let mut depths = vec![0usize];
        let mut queue = std::collections::VecDeque::from([0usize]);
        while let Some(index) = queue.pop_front() {
            let node = visited[index];
            if depths[index] >= max_depth {
                continue;
            }
            for (neighbour, _) in self.neighbours(node) {
                if !visited.contains(&neighbour) {
                    visited.push(neighbour);
                    depths.push(depths[index] + 1);
                    found.push(neighbour);
                    queue.push_back(visited.len() - 1);
                }
            }
        }
        found.sort_unstable();
        found
    }

    /// The number of paths from `from`: one per reachable connector.
    #[must_use]
    pub fn path_count(&self, from: ConnectorPos, max_depth: usize) -> usize {
        self.reachable(from, max_depth).len()
    }
}

/// One link's conductivity during a tick, as the budget tracks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BudgetEdge {
    link: Link,
    base: u64,
    remaining: u64,
    updated: u64,
}

/// Upstream `NetworkPathConductivityContext`: a path spends its links'
/// conductivity during one tick, and each link comes back to its base at the
/// next tick (the first read in a tick resets it).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathBudget {
    edges: Vec<BudgetEdge>,
    tick: u64,
}

impl PathBudget {
    /// An empty budget at tick 0.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The links the budget tracks.
    #[must_use]
    pub fn edges(&self) -> Vec<Link> {
        self.edges.iter().map(|edge| edge.link).collect()
    }

    /// Starts tracking a link at its wire's conductivity.
    pub fn add_link(&mut self, link: Link) {
        if self
            .edges
            .iter()
            .any(|edge| edge.link.a == link.a && edge.link.b == link.b)
        {
            return;
        }
        self.edges.push(BudgetEdge {
            link,
            base: link.wire.conductivity(),
            remaining: link.wire.conductivity(),
            updated: self.tick,
        });
    }

    /// Stops tracking the link between two connectors; whether one was tracked.
    pub fn remove_link(&mut self, a: ConnectorPos, b: ConnectorPos) -> bool {
        let before = self.edges.len();
        self.edges.retain(|edge| !edge.link.joins(a, b));
        self.edges.len() != before
    }

    /// Advances one tick: every link is reset on its next read.
    pub fn tick(&mut self) {
        self.tick += 1;
    }

    /// The edge between two connectors, reset first when this tick has not
    /// read it yet (upstream `updateConnection`).
    fn edge_mut(&mut self, a: ConnectorPos, b: ConnectorPos) -> Option<&mut BudgetEdge> {
        let tick = self.tick;
        let edge = self.edges.iter_mut().find(|edge| edge.link.joins(a, b))?;
        if edge.updated != tick {
            edge.remaining = edge.base;
            edge.updated = tick;
        }
        Some(edge)
    }

    /// The conductivity a path can still carry this tick: its weakest
    /// remaining link, or 0 when a step is not tracked.
    pub fn calculate_path_conductivity(&mut self, path: &[ConnectorPos]) -> u64 {
        let mut weakest = u64::MAX;
        for pair in path.windows(2) {
            let Some(edge) = self.edge_mut(pair[0], pair[1]) else {
                return 0;
            };
            weakest = weakest.min(edge.remaining);
        }
        if weakest == u64::MAX { 0 } else { weakest }
    }

    /// Spends `amount` of every link of the path.
    pub fn decrease_path_conductivity(&mut self, path: &[ConnectorPos], amount: u64) {
        for pair in path.windows(2) {
            if let Some(edge) = self.edge_mut(pair[0], pair[1]) {
                edge.remaining = edge.remaining.saturating_sub(amount);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Basic motor (slice 16): the block half of a kinetic generator. Its rotation
// output needs the parent's kinetic network, so the port pins the variant's
// numbers and the energy -> stress rule here with upstream cites.
// ---------------------------------------------------------------------------

/// The basic motor block id under this port's own namespace.
pub const BASIC_MOTOR: &str = "createnewage:basic_motor";

/// The iron nugget the motor recipe's ring is made of.
pub const IRON_NUGGET: &str = "minecraft:iron_nugget";

/// The motor's FE buffer: upstream `CNAConfig` `basicMotorCapacity` (default
/// 16000, `ServerConfig`).
pub const BASIC_MOTOR_CAPACITY: u32 = 16_000;

/// The motor's maximum generated rotation speed: upstream `basicMotorSpeed`
/// (default 128 rpm).
pub const BASIC_MOTOR_SPEED: u32 = 128;

/// The motor's full stress output: upstream `basicMotorStress` (default 512).
pub const BASIC_MOTOR_STRESS: u32 = 512;

/// The motor scroll box's default value: upstream
/// `MotorBlockEntity.getDefaultSpeed()` (16 rpm, below the 128 maximum).
pub const BASIC_MOTOR_DEFAULT_SPEED: u32 = 16;

/// The campaign motor SU multiplier: upstream `motorSuMultiplier` (default 1.0).
pub const MOTOR_SU_MULTIPLIER: f64 = 1.0;

/// FE per stress unit per tick: upstream `suToEnergy` (default 0.029296875,
/// documented as compatible with Create: Crafts and Additions).
pub const SU_TO_ENERGY: f64 = 0.029_296_875;

/// The 3x3 shaped pattern of the basic motor recipe, row-major (upstream
/// `recipe/shaped/basic_motor.json`: `NNN/MCS/NNN`).
pub const BASIC_MOTOR_PATTERN: [&str; 9] = [
    IRON_NUGGET,
    IRON_NUGGET,
    IRON_NUGGET,
    MAGNETITE_BLOCK,
    ANDESITE_CASING,
    SHAFT,
    IRON_NUGGET,
    IRON_NUGGET,
    IRON_NUGGET,
];

/// Crafts the basic motor from a 3x3 grid of optional item ids: exactly
/// [`BASIC_MOTOR_PATTERN`] makes one block.
#[must_use]
pub fn craft_basic_motor(grid: [Option<&str>; 9]) -> Option<u32> {
    grid.iter()
        .copied()
        .zip(BASIC_MOTOR_PATTERN)
        .all(|(slot, wanted)| slot == Some(wanted))
        .then_some(1)
}

/// FE one tick of the motor spends at full stress:
/// `ceil(stress * su_multiplier * su_to_energy)` (`MotorBlockEntity.tick`'s
/// `needed`).
#[must_use]
pub fn motor_energy_per_tick(stress: u32, su_multiplier: f64, su_to_energy: f64) -> u32 {
    (f64::from(stress) * su_multiplier * su_to_energy).ceil() as u32
}

/// The stress the motor actually generates when it could extract `extracted`
/// of the `needed` FE: `ceil(stress * su_multiplier * extracted / needed)`,
/// and 0 when nothing was extracted or nothing is needed.
#[must_use]
pub fn motor_generated_stress(stress: u32, su_multiplier: f64, extracted: u32, needed: u32) -> u32 {
    if extracted == 0 || needed == 0 {
        return 0;
    }
    (f64::from(stress) * su_multiplier * (f64::from(extracted) / f64::from(needed))).ceil() as u32
}

/// The stress capacity the motor adds to its network:
/// `|actual_stress / actual_speed|`, or 0 when the speed is 0 or the ratio is
/// not finite (`MotorBlockEntity.calculateAddedStressCapacity`).
#[must_use]
pub fn motor_added_capacity(actual_stress: f32, actual_speed: f32) -> f32 {
    if actual_speed == 0.0 {
        return 0.0;
    }
    let capacity = actual_stress / actual_speed;
    if capacity.is_finite() {
        capacity.abs()
    } else {
        0.0
    }
}

/// Whether a wrench-set speed stays within the variant's bounds: upstream
/// clamps the scroll value to `[-speed, speed]`
/// (`speedBehavior.betweenValidated`).
#[must_use]
pub fn motor_speed_is_valid(speed: i32, max_speed: u32) -> bool {
    let Ok(max) = i32::try_from(max_speed) else {
        return false;
    };
    (-max..=max).contains(&speed)
}

// ---------------------------------------------------------------------------
// Basic motor kinetic source (slice 17): the ee172b7 pin ships the
// `horizon:kinetic` capability, so the motor's block entity can answer a
// generating `KineticNode` for its own network. The rules below are what the
// handler reads (speed while FE is available, stress capacity from the
// upstream stress maths), the shaft axis from the facing state, and the
// readout line the in-game command parses.
// ---------------------------------------------------------------------------

/// The saved-compound key of the motor's FE amount: the game's own block energy
/// provider keeps it there (`ModEnergyBuffer`: "the amount ... lives in the
/// entity's saved compound, under `energy`").
pub const MOTOR_ENERGY: &str = "energy";

/// The shaft axis a motor facing state turns on, as the canonical direction
/// name: upstream `MotorBlock` is a `DirectionalKineticBlock`, so its rotation
/// axis is its facing line.
#[must_use]
pub fn motor_axis(facing: &str) -> Option<&'static str> {
    match facing {
        "up" => Some("up"),
        "down" => Some("down"),
        "north" => Some("north"),
        "south" => Some("south"),
        "east" => Some("east"),
        "west" => Some("west"),
        _ => None,
    }
}

/// The rotation speed of a motor holding `energy` FE: upstream
/// `MotorBlockEntity` generates its scroll-box speed while it can extract, so
/// a motor with any FE turns at the default speed and a dry one not at all.
#[must_use]
pub fn motor_kinetic_speed(energy: u32) -> f32 {
    if energy == 0 {
        0.0
    } else {
        BASIC_MOTOR_DEFAULT_SPEED as f32
    }
}

/// The stress capacity a motor holding `energy` FE adds to its network:
/// [`motor_added_capacity`] of the stress it can actually generate. The motor
/// spends `needed` FE a tick at full stress; with less in its buffer it
/// extracts what it has and generates proportionally less stress.
#[must_use]
pub fn motor_kinetic_capacity(energy: u32) -> f32 {
    let speed = motor_kinetic_speed(energy);
    if speed == 0.0 {
        return 0.0;
    }
    let needed = motor_energy_per_tick(BASIC_MOTOR_STRESS, MOTOR_SU_MULTIPLIER, SU_TO_ENERGY);
    let extracted = energy.min(needed);
    let actual_stress =
        motor_generated_stress(BASIC_MOTOR_STRESS, MOTOR_SU_MULTIPLIER, extracted, needed);
    motor_added_capacity(actual_stress as f32, speed)
}

/// The FE a motor holds after charging `added` on top of `current`, clamped to
/// its buffer capacity (`SimpleEnergyStorage.receiveEnergy`).
#[must_use]
pub fn motor_energy_after_charge(current: u32, added: u32, capacity: u32) -> u32 {
    current.saturating_add(added).min(capacity)
}

/// One `/createnewage motor readout` line: the values the in-game assertion
/// parses (the speed always with one decimal, as the harness compares text).
#[must_use]
pub fn motor_readout(speed: f32, energy: u32) -> String {
    format!("createnewage motor kinetic_speed_at={speed:.1} energy={energy}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_copper_wires_pack_into_one_block() {
        let grid = [Some(COPPER_WIRE); 4];
        assert_eq!(craft_wire_block(grid), Some(1));
    }

    #[test]
    fn three_wires_do_not_pack() {
        let mut grid = [Some(COPPER_WIRE); 4];
        grid[3] = None;
        assert_eq!(craft_wire_block(grid), None);
    }

    #[test]
    fn a_wrong_item_does_not_pack() {
        let mut grid = [Some(COPPER_WIRE); 4];
        grid[0] = Some("minecraft:copper_ingot");
        assert_eq!(craft_wire_block(grid), None);
    }

    #[test]
    fn one_block_uncrafts_to_four_wires() {
        assert_eq!(uncraft_wire_block(1), WIRES_PER_BLOCK);
        assert_eq!(uncraft_wire_block(2), 2 * WIRES_PER_BLOCK);
        assert_eq!(uncraft_wire_block(0), 0);
    }

    #[test]
    fn ids_live_in_the_createnewage_namespace() {
        assert!(COPPER_WIRE.starts_with("createnewage:"));
        assert!(COPPER_WIRE_BLOCK.starts_with("createnewage:"));
        assert!(REDSTONE_MAGNET.starts_with("createnewage:"));
        assert!(CARBON_BRUSHES.starts_with("createnewage:"));
        assert!(BASIC_ENERGISER.starts_with("createnewage:"));
    }

    #[test]
    fn redstone_magnet_has_magnetic_force_two() {
        assert_eq!(magnetic_force(REDSTONE_MAGNET), REDSTONE_MAGNET_FORCE);
        assert_eq!(REDSTONE_MAGNET_FORCE, 2);
    }

    #[test]
    fn a_block_outside_the_magnet_family_has_no_force() {
        assert_eq!(magnetic_force("minecraft:stone"), 0);
        assert_eq!(magnetic_force("createnewage:copper_wire_block"), 0);
    }

    #[test]
    fn a_coil_sums_the_magnets_around_it() {
        let mut ring = [None; COIL_MAGNET_POSITIONS];
        assert_eq!(coil_magnet_stress(ring), 0);
        ring[0] = Some(REDSTONE_MAGNET);
        ring[5] = Some(REDSTONE_MAGNET);
        ring[11] = Some(REDSTONE_MAGNET);
        ring[3] = Some("minecraft:stone");
        assert_eq!(coil_magnet_stress(ring), 3 * REDSTONE_MAGNET_FORCE);
    }

    #[test]
    fn a_full_ring_of_magnets_reads_every_position() {
        let ring = [Some(REDSTONE_MAGNET); COIL_MAGNET_POSITIONS];
        assert_eq!(
            coil_magnet_stress(ring),
            COIL_MAGNET_POSITIONS as u32 * REDSTONE_MAGNET_FORCE
        );
    }

    /// The port's own data file `rel`, read from the tree the tests run in
    /// (test-only I/O: the runtime itself stays pure). Tags and advancements
    /// are this family's product, so the tests pin the shipped files.
    fn data(rel: &str) -> String {
        std::fs::read_to_string(format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
    }

    #[test]
    fn json_strings_reads_keys_and_values_in_order() {
        assert_eq!(
            json_strings(r#"{"values": ["a:b", "c:d"]}"#),
            ["values", "a:b", "c:d"]
        );
        assert!(json_strings("").is_empty());
    }

    #[test]
    fn tag_and_advancement_paths_follow_their_namespaces() {
        assert_eq!(
            block_tag_path("minecraft:mineable/axe"),
            "data/minecraft/tags/block/mineable/axe.json"
        );
        assert_eq!(
            advancement_path("createnewage:recipes/misc/copper_wire"),
            "data/createnewage/advancement/recipes/misc/copper_wire.json"
        );
    }

    #[test]
    fn wire_block_joins_every_upstream_tool_tag() {
        for tag in WIRE_BLOCK_TOOL_TAGS {
            let path = block_tag_path(tag);
            let json = data(&path);
            let strings = json_strings(&json);
            assert!(
                strings.contains(&COPPER_WIRE_BLOCK),
                "copper_wire_block is missing from #{tag} ({path})"
            );
        }
        let pickaxe_json = data(&block_tag_path("minecraft:mineable/pickaxe"));
        let pickaxe = json_strings(&pickaxe_json);
        assert!(
            pickaxe.contains(&REDSTONE_MAGNET),
            "the magnet left #minecraft:mineable/pickaxe"
        );
    }

    #[test]
    fn each_recipe_advancement_unlocks_its_recipe() {
        for (advancement, recipe) in RECIPE_ADVANCEMENTS {
            let path = advancement_path(advancement);
            let json = data(&path);
            let strings = json_strings(&json);
            // The recipe is the value of a `recipes` key twice: the
            // recipe_unlocked condition and the reward (26.3's shape; the
            // jar's 1.21.1 data writes the condition as `recipe`).
            let named = strings
                .windows(2)
                .filter(|w| w[0] == "recipes" && w[1] == recipe)
                .count();
            assert_eq!(
                named, 2,
                "{path} must name {recipe} under `recipes` once in its unlock condition and once in its rewards"
            );
        }
    }

    #[test]
    fn the_magnet_advancement_reads_the_redstone_dust_tag() {
        let magnet = advancement_path("createnewage:recipes/misc/redstone_magnet");
        let magnet_json = data(&magnet);
        assert!(
            json_strings(&magnet_json).contains(&REDSTONE_DUST_TAG),
            "{magnet} no longer tests {REDSTONE_DUST_TAG}"
        );
        let dust_json = data("data/c/tags/item/dusts/redstone.json");
        let dust = json_strings(&dust_json);
        assert!(
            dust.contains(&"minecraft:redstone"),
            "c:dusts/redstone has no member"
        );
    }

    // -- carbon brushes + basic energiser (slice 12) ----------------------

    #[test]
    fn six_alloy_two_coal_one_shaft_make_the_brushes() {
        let grid: [Option<&str>; 9] = CARBON_BRUSHES_PATTERN.map(Some);
        assert_eq!(craft_carbon_brushes(grid), Some(1));
    }

    #[test]
    fn an_incomplete_brushes_pattern_makes_nothing() {
        let mut no_shaft = CARBON_BRUSHES_PATTERN.map(Some);
        no_shaft[4] = None;
        assert_eq!(craft_carbon_brushes(no_shaft), None);
        let mut five_alloy = CARBON_BRUSHES_PATTERN.map(Some);
        five_alloy[0] = None;
        assert_eq!(craft_carbon_brushes(five_alloy), None);
        let mut wrong_item = CARBON_BRUSHES_PATTERN.map(Some);
        wrong_item[0] = Some("minecraft:dirt");
        assert_eq!(craft_carbon_brushes(wrong_item), None);
        assert_eq!(craft_carbon_brushes([None; 9]), None);
    }

    #[test]
    fn a_casing_and_a_lightning_rod_make_the_energiser_in_any_order() {
        assert_eq!(
            craft_basic_energiser([Some(ANDESITE_CASING), Some(LIGHTNING_ROD)]),
            Some(1)
        );
        assert_eq!(
            craft_basic_energiser([Some(LIGHTNING_ROD), Some(ANDESITE_CASING)]),
            Some(1)
        );
    }

    #[test]
    fn the_energiser_needs_exactly_one_of_each() {
        assert_eq!(craft_basic_energiser([Some(ANDESITE_CASING), None]), None);
        assert_eq!(
            craft_basic_energiser([Some(ANDESITE_CASING), Some(ANDESITE_CASING)]),
            None
        );
        assert_eq!(
            craft_basic_energiser([Some(ANDESITE_CASING), Some("minecraft:redstone")]),
            None
        );
        assert_eq!(craft_basic_energiser([None; 2]), None);
    }

    #[test]
    fn the_brushes_recipe_file_is_upstreams_shaped_rule() {
        let json = data("data/createnewage/recipe/carbon_brushes.json");
        let strings = json_strings(&json);
        for wanted in [
            "minecraft:crafting_shaped",
            CARBON_BRUSHES,
            ANDESITE_ALLOY,
            COAL,
            SHAFT,
            "AAA",
            "CSC",
        ] {
            assert!(
                strings.contains(&wanted),
                "carbon_brushes recipe misses {wanted}: {json}"
            );
        }
    }

    #[test]
    fn the_energiser_recipe_file_is_upstreams_shapeless_pair() {
        let json = data("data/createnewage/recipe/basic_energiser.json");
        let strings = json_strings(&json);
        for wanted in [
            "minecraft:crafting_shapeless",
            BASIC_ENERGISER,
            ANDESITE_CASING,
            LIGHTNING_ROD,
        ] {
            assert!(
                strings.contains(&wanted),
                "basic_energiser recipe misses {wanted}: {json}"
            );
        }
    }

    #[test]
    fn each_new_block_drops_itself() {
        for block in [CARBON_BRUSHES, BASIC_ENERGISER] {
            let name = block.strip_prefix("createnewage:").expect("our namespace");
            let path = format!("data/createnewage/loot_table/blocks/{name}.json");
            let json = data(&path);
            let strings = json_strings(&json);
            assert!(
                strings.contains(&block),
                "{path} must drop {block} itself: {json}"
            );
            assert!(
                strings.contains(&"minecraft:survives_explosion"),
                "{path} must keep the upstream survives_explosion condition: {json}"
            );
        }
    }

    #[test]
    fn the_new_blocks_declare_their_upstream_templates_and_facings() {
        let brushes = data("data/createnewage/horizon/block/carbon_brushes.json");
        assert!(
            json_strings(&brushes).contains(&"minecraft:end_rod"),
            "carbon_brushes is a 6-facing directional block (end_rod template): {brushes}"
        );
        let brushes_state = data("assets/createnewage/blockstates/carbon_brushes.json");
        for facing in ["down", "up", "north", "south", "east", "west"] {
            let variant = format!("facing={facing}");
            assert!(
                json_strings(&brushes_state).contains(&variant.as_str()),
                "carbon_brushes blockstate misses {variant}"
            );
        }
        let energiser = data("data/createnewage/horizon/block/basic_energiser.json");
        assert!(
            json_strings(&energiser).contains(&"minecraft:white_glazed_terracotta"),
            "basic_energiser is a 4-facing horizontal block (horizontal facing template): {energiser}"
        );
        let energiser_state = data("assets/createnewage/blockstates/basic_energiser.json");
        for facing in ["north", "south", "east", "west"] {
            let variant = format!("facing={facing}");
            assert!(
                json_strings(&energiser_state).contains(&variant.as_str()),
                "basic_energiser blockstate misses {variant}"
            );
        }
    }

    #[test]
    fn the_new_blocks_join_their_upstream_tool_tags() {
        let pickaxe_json = data(&block_tag_path("minecraft:mineable/pickaxe"));
        let pickaxe = json_strings(&pickaxe_json);
        let axe_json = data(&block_tag_path("minecraft:mineable/axe"));
        let axe = json_strings(&axe_json);
        assert!(pickaxe.contains(&CARBON_BRUSHES), "carbon_brushes: pickaxe");
        assert!(
            pickaxe.contains(&BASIC_ENERGISER),
            "basic_energiser: pickaxe"
        );
        assert!(axe.contains(&BASIC_ENERGISER), "basic_energiser: axe");
        assert!(
            !axe.contains(&CARBON_BRUSHES),
            "upstream puts carbon_brushes in #minecraft:mineable/pickaxe only"
        );
    }

    // -- wire network rules (slice 10) ------------------------------------
    //
    // Upstream `NetworkPathManager`, `NetworkPath` and
    // `NetworkPathConductivityContext`; the expected values are upstream's own
    // (conductivity 1024 per copper link, max wire length 16, depth 24).

    const POS_A: ConnectorPos = [0, 64, 0];
    const POS_B: ConnectorPos = [0, 64, 1];
    const POS_C: ConnectorPos = [0, 65, 0];
    const POS_D: ConnectorPos = [0, 65, 1];

    #[test]
    fn wire_kind_conductivities_follow_upstream() {
        assert_eq!(WireKind::Copper.conductivity(), 1024);
        assert_eq!(WireKind::Iron.conductivity(), 2048);
        assert_eq!(WireKind::Gold.conductivity(), 4096);
        assert_eq!(WireKind::Diamond.conductivity(), 8192);
        for kind in WireKind::ALL {
            assert_eq!(WireKind::from_id(kind.id()), Some(kind), "{kind:?}");
        }
        assert_eq!(WireKind::from_id("unobtainium"), None);
    }

    #[test]
    fn a_link_keeps_its_ends_in_canonical_order() {
        let link = Link::new(POS_B, POS_A, WireKind::Copper).expect("distinct ends make a link");
        assert_eq!((link.a, link.b), (POS_A, POS_B));
        assert_eq!(link.other(POS_A), Some(POS_B));
        assert_eq!(link.other(POS_B), Some(POS_A));
        assert_eq!(link.other(POS_C), None);
        assert_eq!(Link::new(POS_A, POS_A, WireKind::Copper), None);
    }

    #[test]
    fn a_wire_links_two_connectors_once() {
        let mut graph = WireGraph::new();
        assert!(matches!(
            graph.link(POS_A, POS_B, WireKind::Copper),
            LinkOutcome::Linked(_)
        ));
        assert_eq!(
            graph.link(POS_A, POS_B, WireKind::Copper),
            LinkOutcome::AlreadyLinked
        );
        assert_eq!(graph.links().len(), 1);
        assert_eq!(graph.edge(POS_A, POS_B), Some(WireKind::Copper));
        assert_eq!(graph.edge(POS_B, POS_A), Some(WireKind::Copper));
        assert_eq!(graph.edge(POS_A, POS_C), None);
        assert!(graph.unlink(POS_A, POS_B));
        assert!(!graph.unlink(POS_A, POS_B));
        assert!(graph.links().is_empty());
    }

    #[test]
    fn a_connector_cannot_link_to_itself() {
        let mut graph = WireGraph::new();
        assert_eq!(
            graph.link(POS_A, POS_A, WireKind::Copper),
            LinkOutcome::SelfLink
        );
        assert!(graph.links().is_empty());
    }

    #[test]
    fn a_wire_longer_than_sixteen_blocks_is_refused() {
        assert!(wire_reaches([0, 64, 0], [16, 64, 0], MAX_WIRE_LENGTH));
        assert!(!wire_reaches([0, 64, 0], [17, 64, 0], MAX_WIRE_LENGTH));
        assert!(!wire_reaches([0, 64, 0], [16, 64, 16], MAX_WIRE_LENGTH));
        let mut graph = WireGraph::new();
        assert_eq!(
            graph.link([0, 64, 0], [17, 64, 0], WireKind::Copper),
            LinkOutcome::TooFar
        );
    }

    #[test]
    fn the_shortest_path_wins() {
        let mut graph = WireGraph::new();
        for (a, b) in [
            (POS_A, POS_B),
            (POS_A, POS_C),
            (POS_B, POS_C),
            (POS_B, POS_D),
            (POS_C, POS_D),
        ] {
            let _ = graph.link(a, b, WireKind::Copper);
        }
        assert_eq!(
            graph.find_path(POS_A, POS_D, MAX_PATHFINDING_DEPTH),
            Some(vec![POS_A, POS_B, POS_D])
        );
    }

    #[test]
    fn a_path_deeper_than_the_limit_is_not_found() {
        let mut graph = WireGraph::new();
        let chain: Vec<ConnectorPos> = (0..=25).map(|x| [x, 64, 0]).collect();
        for pair in chain.windows(2) {
            let _ = graph.link(pair[0], pair[1], WireKind::Copper);
        }
        assert_eq!(
            graph
                .find_path([0, 64, 0], [24, 64, 0], MAX_PATHFINDING_DEPTH)
                .map(|path| path.len()),
            Some(25)
        );
        assert_eq!(
            graph.find_path([0, 64, 0], [25, 64, 0], MAX_PATHFINDING_DEPTH),
            None
        );
    }

    #[test]
    fn path_conductivity_is_the_weakest_link() {
        let mut graph = WireGraph::new();
        let _ = graph.link(POS_A, POS_B, WireKind::Gold);
        let _ = graph.link(POS_B, POS_C, WireKind::Diamond);
        assert_eq!(graph.path_conductivity(&[POS_A, POS_B, POS_C]), 4096);
        let mut weaker = WireGraph::new();
        let _ = weaker.link(POS_A, POS_B, WireKind::Copper);
        let _ = weaker.link(POS_B, POS_C, WireKind::Gold);
        assert_eq!(weaker.path_conductivity(&[POS_A, POS_B, POS_C]), 1024);
        assert_eq!(weaker.path_conductivity(&[POS_A]), 0);
    }

    #[test]
    fn a_missing_step_carries_no_conductivity() {
        let mut graph = WireGraph::new();
        let _ = graph.link(POS_A, POS_B, WireKind::Copper);
        assert_eq!(graph.path_conductivity(&[POS_A, POS_B, POS_C]), 0);
    }

    #[test]
    fn reachable_counts_one_path_per_connector() {
        let mut graph = WireGraph::new();
        for (a, b) in [(POS_A, POS_B), (POS_A, POS_C), (POS_B, POS_C)] {
            let _ = graph.link(a, b, WireKind::Copper);
        }
        assert_eq!(
            graph.reachable(POS_A, MAX_PATHFINDING_DEPTH),
            vec![POS_B, POS_C]
        );
        assert_eq!(graph.path_count(POS_A, MAX_PATHFINDING_DEPTH), 2);
        assert_eq!(graph.path_count(POS_D, MAX_PATHFINDING_DEPTH), 0);
        assert!(graph.reachable(POS_D, MAX_PATHFINDING_DEPTH).is_empty());
    }

    #[test]
    fn an_unlinked_pair_reports_no_path() {
        let graph = WireGraph::new();
        assert_eq!(graph.find_path(POS_A, POS_B, MAX_PATHFINDING_DEPTH), None);
        assert_eq!(graph.path_count(POS_A, MAX_PATHFINDING_DEPTH), 0);
    }

    #[test]
    fn a_path_budget_resets_every_tick() {
        let link = Link::new(POS_A, POS_B, WireKind::Copper).expect("distinct ends");
        let mut budget = PathBudget::new();
        budget.add_link(link);
        assert_eq!(budget.edges(), vec![link]);
        assert_eq!(budget.calculate_path_conductivity(&[POS_A, POS_B]), 1024);
        budget.decrease_path_conductivity(&[POS_A, POS_B], 512);
        assert_eq!(budget.calculate_path_conductivity(&[POS_A, POS_B]), 512);
        budget.tick();
        assert_eq!(budget.calculate_path_conductivity(&[POS_A, POS_B]), 1024);
    }

    #[test]
    fn a_spent_path_carries_nothing_until_the_next_tick() {
        let link = Link::new(POS_A, POS_B, WireKind::Copper).expect("distinct ends");
        let mut budget = PathBudget::new();
        budget.add_link(link);
        budget.decrease_path_conductivity(&[POS_A, POS_B], 1024);
        assert_eq!(budget.calculate_path_conductivity(&[POS_A, POS_B]), 0);
        budget.tick();
        assert_eq!(budget.calculate_path_conductivity(&[POS_A, POS_B]), 1024);
        assert!(budget.remove_link(POS_A, POS_B));
        assert!(!budget.remove_link(POS_A, POS_B));
        assert_eq!(budget.calculate_path_conductivity(&[POS_A, POS_B]), 0);
    }

    // -- connector block shapes (slice 10) --------------------------------
    //
    // `shapes` is read in block units (0..1), not model pixels (0..16): a box
    // written in 16ths becomes a shape many blocks away from its block, so
    // `ctl` can aim at no face of it and the in-game wrench/loot phases fail.

    /// Every number in the `shapes` object of `json`, in file order (a tiny
    /// scanner: this port's own file is flat, and its shapes object is the
    /// last object with numbers in it).
    fn shape_numbers(json: &str) -> Vec<f64> {
        let Some((_, rest)) = json.split_once("\"shapes\"") else {
            return Vec::new();
        };
        let Some(start) = rest.find('{') else {
            return Vec::new();
        };
        let mut depth = 0usize;
        let mut end = rest.len();
        for (index, c) in rest[start..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = start + index + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        rest[start..end]
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .filter(|token| !token.is_empty() && *token != ".")
            .filter_map(|token| token.parse().ok())
            .collect()
    }

    #[test]
    fn connector_shape_boxes_are_block_units() {
        let json = data("data/createnewage/horizon/block/electrical_connector.json");
        let numbers = shape_numbers(&json);
        assert!(
            numbers.iter().all(|value| (0.0..=1.0).contains(value)),
            "shape coordinates are block units (0..1); 16ths put the box outside the block: {numbers:?}"
        );
        // The centre cube and the post, on each of six facings.
        assert_eq!(numbers.len(), 72, "six facings, two boxes each");
        let has = |box_: [f64; 6]| numbers.windows(6).any(|w| w == box_.as_slice());
        assert!(has([0.25, 0.25, 0.25, 0.75, 0.75, 0.75]), "the centre cube");
        assert!(has([0.375, 0.75, 0.375, 0.625, 1.0, 0.625]), "the up post");
        assert!(
            has([0.375, 0.0, 0.375, 0.625, 0.25, 0.625]),
            "the down post"
        );
    }

    // -- magnetite block + thorium ore (slice 14) -------------------------

    #[test]
    fn magnetite_block_has_magnetic_force_one() {
        assert_eq!(magnetic_force(MAGNETITE_BLOCK), MAGNETITE_BLOCK_FORCE);
        assert_eq!(MAGNETITE_BLOCK_FORCE, 1);
        assert_eq!(magnetic_force(REDSTONE_MAGNET), REDSTONE_MAGNET_FORCE);
    }

    #[test]
    fn the_magnet_family_tags_carry_magnetite() {
        for tag in ["block", "item"] {
            let path = format!("data/createnewage/tags/{tag}/magnet.json");
            let json = data(&path);
            let strings = json_strings(&json);
            assert!(
                strings.contains(&MAGNETITE_BLOCK),
                "{path} must carry {MAGNETITE_BLOCK}: {json}"
            );
            assert!(
                strings.contains(&REDSTONE_MAGNET),
                "{path} must keep {REDSTONE_MAGNET}: {json}"
            );
        }
    }

    #[test]
    fn the_ore_blocks_join_their_upstream_tool_tags() {
        let pickaxe_json = data(&block_tag_path("minecraft:mineable/pickaxe"));
        let pickaxe = json_strings(&pickaxe_json);
        for block in [MAGNETITE_BLOCK, THORIUM_ORE] {
            assert!(
                pickaxe.contains(&block),
                "{block} is missing from #minecraft:mineable/pickaxe"
            );
        }
        let iron_json = data(&block_tag_path("minecraft:needs_iron_tool"));
        let iron = json_strings(&iron_json);
        assert!(
            iron.contains(&THORIUM_ORE),
            "thorium_ore is missing from #minecraft:needs_iron_tool: {iron_json}"
        );
        assert!(
            !iron.contains(&MAGNETITE_BLOCK),
            "upstream does not put magnetite_block in #minecraft:needs_iron_tool"
        );
    }

    #[test]
    fn the_thorium_ore_loot_keeps_upstream_drops() {
        let json = data("data/createnewage/loot_table/blocks/thorium_ore.json");
        let strings = json_strings(&json);
        for wanted in [
            THORIUM_ORE,
            THORIUM,
            "minecraft:tool/can_silk_touch",
            "minecraft:apply_bonus",
            "minecraft:ore_drops",
            "minecraft:explosion_decay",
        ] {
            assert!(
                strings.contains(&wanted),
                "thorium_ore loot misses {wanted}: {json}"
            );
        }
    }

    #[test]
    fn the_magnetite_block_loot_drops_itself() {
        let json = data("data/createnewage/loot_table/blocks/magnetite_block.json");
        let strings = json_strings(&json);
        assert!(
            strings.contains(&MAGNETITE_BLOCK),
            "magnetite_block loot must drop itself: {json}"
        );
        assert!(
            strings.contains(&"minecraft:survives_explosion"),
            "magnetite_block loot must keep upstream's survives_explosion: {json}"
        );
    }

    #[test]
    fn the_thorium_item_is_content() {
        let json = data("data/createnewage/horizon/item/thorium.json");
        assert!(
            json_strings(&json).contains(&"minecraft:iron_ingot"),
            "thorium is a plain item (iron ingot template): {json}"
        );
    }

    // -- the remaining magnet blocks (slice 15) ---------------------------

    /// Every magnet block and its upstream magnetic force
    /// (`ImplementedMagnetBlock.simple(n)` in `CNABlocks`).
    const MAGNET_FORCES: [(&str, u32); 5] = [
        (REDSTONE_MAGNET, REDSTONE_MAGNET_FORCE),
        (MAGNETITE_BLOCK, MAGNETITE_BLOCK_FORCE),
        (LAYERED_MAGNET, LAYERED_MAGNET_FORCE),
        (FLUXUATED_MAGNETITE, FLUXUATED_MAGNETITE_FORCE),
        (NETHERITE_MAGNET, NETHERITE_MAGNET_FORCE),
    ];

    #[test]
    fn every_magnet_has_its_upstream_force() {
        for (block, force) in MAGNET_FORCES {
            assert_eq!(magnetic_force(block), force, "{block}");
        }
        assert_eq!(LAYERED_MAGNET_FORCE, 4);
        assert_eq!(FLUXUATED_MAGNETITE_FORCE, 8);
        assert_eq!(NETHERITE_MAGNET_FORCE, 24);
    }

    #[test]
    fn the_magnet_family_tags_carry_every_magnet() {
        for tag in ["block", "item"] {
            let path = format!("data/createnewage/tags/{tag}/magnet.json");
            let json = data(&path);
            let strings = json_strings(&json);
            for (block, _) in MAGNET_FORCES {
                assert!(
                    strings.contains(&block),
                    "{path} must carry {block}: {json}"
                );
            }
        }
    }

    #[test]
    fn the_remaining_magnets_join_the_pickaxe_tag() {
        let pickaxe_json = data(&block_tag_path("minecraft:mineable/pickaxe"));
        let pickaxe = json_strings(&pickaxe_json);
        for block in [LAYERED_MAGNET, FLUXUATED_MAGNETITE, NETHERITE_MAGNET] {
            assert!(
                pickaxe.contains(&block),
                "{block} is missing from #minecraft:mineable/pickaxe"
            );
        }
    }

    #[test]
    fn each_remaining_magnet_drops_itself() {
        for block in [LAYERED_MAGNET, FLUXUATED_MAGNETITE, NETHERITE_MAGNET] {
            let name = block.strip_prefix("createnewage:").expect("our namespace");
            let path = format!("data/createnewage/loot_table/blocks/{name}.json");
            let json = data(&path);
            let strings = json_strings(&json);
            assert!(
                strings.contains(&block),
                "{path} must drop {block} itself: {json}"
            );
            assert!(
                strings.contains(&"minecraft:survives_explosion"),
                "{path} must keep upstream's survives_explosion: {json}"
            );
        }
    }

    #[test]
    fn the_remaining_magnets_declare_the_magnet_block_shape() {
        for block in [LAYERED_MAGNET, FLUXUATED_MAGNETITE, NETHERITE_MAGNET] {
            let name = block.strip_prefix("createnewage:").expect("our namespace");
            let path = format!("data/createnewage/horizon/block/{name}.json");
            let json = data(&path);
            assert!(
                json_strings(&json).contains(&"minecraft:stone"),
                "{path} must use the stone template (a full cube with stone sounds): {json}"
            );
            for wanted in [
                "\"hardness\": 5.0",
                "\"explosion_resistance\": 7.0",
                "\"requires_tool\": true",
            ] {
                assert!(
                    json.contains(wanted),
                    "{path} must declare {wanted} (upstream strength 5.0/7.0, requiresCorrectToolForDrops): {json}"
                );
            }
        }
    }

    // -- basic motor (slice 16) ------------------------------------------

    #[test]
    fn six_iron_nuggets_a_magnetite_a_casing_and_a_shaft_make_the_motor() {
        let grid: [Option<&str>; 9] = BASIC_MOTOR_PATTERN.map(Some);
        assert_eq!(craft_basic_motor(grid), Some(1));
    }

    #[test]
    fn an_incomplete_motor_pattern_makes_nothing() {
        let mut no_casing = BASIC_MOTOR_PATTERN.map(Some);
        no_casing[4] = None;
        assert_eq!(craft_basic_motor(no_casing), None);
        let mut five_nuggets = BASIC_MOTOR_PATTERN.map(Some);
        five_nuggets[0] = None;
        assert_eq!(craft_basic_motor(five_nuggets), None);
        let mut wrong_item = BASIC_MOTOR_PATTERN.map(Some);
        wrong_item[3] = Some("minecraft:dirt");
        assert_eq!(craft_basic_motor(wrong_item), None);
        assert_eq!(craft_basic_motor([None; 9]), None);
    }

    #[test]
    fn the_motor_recipe_file_is_upstreams_shaped_rule() {
        let json = data("data/createnewage/recipe/basic_motor.json");
        let strings = json_strings(&json);
        for wanted in [
            "minecraft:crafting_shaped",
            BASIC_MOTOR,
            IRON_NUGGET,
            MAGNETITE_BLOCK,
            ANDESITE_CASING,
            SHAFT,
        ] {
            assert!(
                strings.contains(&wanted),
                "the basic motor recipe misses {wanted}: {json}"
            );
        }
    }

    #[test]
    fn a_motor_burns_fifteen_fe_a_tick() {
        assert_eq!(
            motor_energy_per_tick(BASIC_MOTOR_STRESS, MOTOR_SU_MULTIPLIER, SU_TO_ENERGY),
            15,
            "512 SU at 1.0 multiplier and 0.029296875 FE/SU is 15 FE/t"
        );
        assert_eq!(
            motor_energy_per_tick(0, MOTOR_SU_MULTIPLIER, SU_TO_ENERGY),
            0
        );
    }

    #[test]
    fn a_motor_turns_partial_energy_into_proportional_stress() {
        let needed = motor_energy_per_tick(BASIC_MOTOR_STRESS, MOTOR_SU_MULTIPLIER, SU_TO_ENERGY);
        assert_eq!(
            motor_generated_stress(BASIC_MOTOR_STRESS, MOTOR_SU_MULTIPLIER, needed, needed),
            BASIC_MOTOR_STRESS
        );
        assert_eq!(
            motor_generated_stress(BASIC_MOTOR_STRESS, MOTOR_SU_MULTIPLIER, 7, needed),
            239,
            "ceil(512 * 7 / 15)"
        );
        assert_eq!(
            motor_generated_stress(BASIC_MOTOR_STRESS, MOTOR_SU_MULTIPLIER, 0, needed),
            0
        );
        assert_eq!(
            motor_generated_stress(BASIC_MOTOR_STRESS, MOTOR_SU_MULTIPLIER, 5, 0),
            0
        );
    }

    #[test]
    fn motor_speed_stays_within_its_variant_bounds() {
        assert!(motor_speed_is_valid(0, BASIC_MOTOR_SPEED));
        assert!(motor_speed_is_valid(128, BASIC_MOTOR_SPEED));
        assert!(motor_speed_is_valid(-128, BASIC_MOTOR_SPEED));
        assert!(!motor_speed_is_valid(129, BASIC_MOTOR_SPEED));
        assert!(!motor_speed_is_valid(-129, BASIC_MOTOR_SPEED));
        assert!(motor_speed_is_valid(
            BASIC_MOTOR_DEFAULT_SPEED as i32,
            BASIC_MOTOR_SPEED
        ));
    }

    #[test]
    fn motor_added_capacity_follows_stress_over_speed() {
        assert_eq!(motor_added_capacity(512.0, 128.0), 4.0);
        assert_eq!(
            motor_added_capacity(-256.0, 64.0),
            4.0,
            "the absolute value"
        );
        assert_eq!(motor_added_capacity(512.0, 0.0), 0.0);
        assert_eq!(motor_added_capacity(0.0, 0.0), 0.0);
    }

    #[test]
    fn the_motor_block_declares_its_template_and_axis_shapes() {
        let json = data("data/createnewage/horizon/block/basic_motor.json");
        assert!(
            json_strings(&json).contains(&"minecraft:end_rod"),
            "the motor is a directional non-full block (end_rod template): {json}"
        );
        for wanted in [
            "\"hardness\": 3.0",
            "\"explosion_resistance\": 3.0",
            "\"requires_tool\": true",
            "\"occludes\": false",
        ] {
            assert!(
                json.contains(wanted),
                "basic_motor must declare {wanted} (upstream strength 3.0, requiresCorrectToolForDrops, noOcclusion): {json}"
            );
        }
        let numbers = shape_numbers(&json);
        assert!(
            numbers.iter().all(|value| (0.0..=1.0).contains(value)),
            "shape coordinates are block units (0..1): {numbers:?}"
        );
        assert_eq!(numbers.len(), 36, "six facings, one box each");
        let has = |box_: [f64; 6]| numbers.windows(6).any(|w| w == box_.as_slice());
        assert!(
            has([0.125, 0.0, 0.125, 0.875, 1.0, 0.875]),
            "the up/down box (Y_AXIS_AABB)"
        );
        assert!(
            has([0.0, 0.125, 0.125, 1.0, 0.875, 0.875]),
            "the east/west box (X_AXIS_AABB)"
        );
    }

    #[test]
    fn the_motor_block_drops_itself() {
        let json = data("data/createnewage/loot_table/blocks/basic_motor.json");
        let strings = json_strings(&json);
        assert!(
            strings.contains(&BASIC_MOTOR),
            "basic_motor loot must drop itself: {json}"
        );
        assert!(
            strings.contains(&"minecraft:survives_explosion"),
            "basic_motor loot must keep upstream's survives_explosion: {json}"
        );
    }

    #[test]
    fn the_motor_block_joins_the_pickaxe_tag_only() {
        let pickaxe_json = data(&block_tag_path("minecraft:mineable/pickaxe"));
        assert!(
            json_strings(&pickaxe_json).contains(&BASIC_MOTOR),
            "basic_motor is missing from #minecraft:mineable/pickaxe"
        );
        let axe_json = data(&block_tag_path("minecraft:mineable/axe"));
        assert!(
            !json_strings(&axe_json).contains(&BASIC_MOTOR),
            "upstream tags the motor pickaxe only; it must not join #minecraft:mineable/axe"
        );
    }

    #[test]
    fn the_motor_advancement_unlocks_its_recipe() {
        let path = advancement_path("createnewage:recipes/misc/basic_motor");
        let json = data(&path);
        let strings = json_strings(&json);
        let named = strings
            .windows(2)
            .filter(|w| w[0] == "recipes" && w[1] == BASIC_MOTOR)
            .count();
        assert_eq!(
            named, 2,
            "{path} must name {BASIC_MOTOR} under `recipes` once in its unlock condition and once in its rewards (26.3's shape)"
        );
        assert!(
            strings.contains(&MAGNETITE_BLOCK),
            "{path} must keep upstream's inventory_changed criterion on the magnetite block: {json}"
        );
    }

    #[test]
    fn the_motor_shaft_axis_follows_its_facing() {
        for facing in ["up", "down", "north", "south", "east", "west"] {
            assert_eq!(
                motor_axis(facing),
                Some(facing),
                "a DirectionalKineticBlock turns on its facing line"
            );
        }
        assert_eq!(motor_axis("sideways"), None, "not a facing value");
    }

    #[test]
    fn a_charged_motor_generates_its_default_speed_and_stress() {
        assert_eq!(motor_kinetic_speed(0), 0.0, "a dry motor cannot generate");
        assert_eq!(motor_kinetic_capacity(0), 0.0, "a dry motor adds no stress");
        assert_eq!(motor_kinetic_speed(1), BASIC_MOTOR_DEFAULT_SPEED as f32);
        assert_eq!(
            motor_kinetic_speed(BASIC_MOTOR_CAPACITY),
            BASIC_MOTOR_DEFAULT_SPEED as f32
        );
        let capacity = motor_kinetic_capacity(BASIC_MOTOR_CAPACITY);
        assert_eq!(
            capacity,
            motor_added_capacity(BASIC_MOTOR_STRESS as f32, BASIC_MOTOR_DEFAULT_SPEED as f32),
            "the network sees upstream's calculated added stress capacity"
        );
        assert_eq!(capacity, 32.0, "512 SU at 16 rpm");
    }

    #[test]
    fn charging_a_motor_stops_at_its_buffer_capacity() {
        assert_eq!(
            motor_energy_after_charge(0, 1_000, BASIC_MOTOR_CAPACITY),
            1_000
        );
        assert_eq!(
            motor_energy_after_charge(1_000, 0, BASIC_MOTOR_CAPACITY),
            1_000
        );
        assert_eq!(
            motor_energy_after_charge(BASIC_MOTOR_CAPACITY - 10, 1_000, BASIC_MOTOR_CAPACITY),
            BASIC_MOTOR_CAPACITY,
            "receiveEnergy refuses what does not fit"
        );
        assert_eq!(
            motor_energy_after_charge(u32::MAX, 1, BASIC_MOTOR_CAPACITY),
            BASIC_MOTOR_CAPACITY
        );
    }

    #[test]
    fn the_motor_readout_keeps_one_decimal_for_the_speed() {
        assert_eq!(
            motor_readout(16.0, 1_000),
            "createnewage motor kinetic_speed_at=16.0 energy=1000"
        );
        assert_eq!(
            motor_readout(0.0, 0),
            "createnewage motor kinetic_speed_at=0.0 energy=0"
        );
    }
}
