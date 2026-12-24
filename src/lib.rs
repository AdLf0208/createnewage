//! Create New Age - the one `impl Hooks` at the crate root.
//!
//! Slices 1-9 shipped the copper wire family, the redstone magnet family, the
//! wire block's upstream tool tags and the recipe-unlock advancements. Slice
//! 10 adds the electrical connector's block half and the pure wire network
//! rules, and slice 17 adds the basic motor's kinetic source: the motor's
//! block entity answers the pin's `horizon:kinetic` capability with a shaft
//! along its facing axis, generating the default 16 rpm at 32 SU capacity
//! while its FE buffer holds energy, plus the `/createnewage motor charge`
//! and `/createnewage motor readout` harness commands. The parent's own
//! kinetic network (`create_reborn:kinetic_network_join`) is still not
//! reachable from a foreign mod, so the connector's energy-flow half stays
//! out, and the network maths here is [`runtime`]'s.
pub mod runtime;

use mod_api::{
    self, AttachmentCodec, AttachmentError, AttachmentType, BlockEntityPart, BlockPart, Command,
    CommandArgumentValue, CommandInvocation, Compound, Direction, Flow, Holder, Hooks, Host,
    HostSide, HostTransaction, InteractionResult, ItemPart, ItemPlace, ItemResource, KINETIC,
    KineticHandler, KineticNode, LevelRef, RegisterCommandsEvent, Registrar, RegistrationContext,
    RunModCommandEvent, ServerHost, Tag, Text, UseItemOnEvent, UseOnEvent, kinetic_speed_at,
};

use crate::runtime::{
    BASIC_MOTOR, BASIC_MOTOR_CAPACITY, ConnectorPos, Link, MAX_PATHFINDING_DEPTH, MAX_WIRE_LENGTH,
    MOTOR_ENERGY, WireGraph, WireKind, motor_axis, motor_energy_after_charge,
    motor_kinetic_capacity, motor_kinetic_speed, motor_readout, wire_reaches,
};

/// The connector block.
const CONNECTOR: &str = "createnewage:electrical_connector";

/// The wire item whose use links connectors.
const COPPER_WIRE: &str = "createnewage:copper_wire";

/// The parent Create wrench (`create_reborn:wrench`): its click cycles the
/// connector's mode, as upstream's `IWrenchable.onWrenched` does.
const WRENCH: &str = "create_reborn:wrench";

/// The connector's state properties (upstream `ElectricalConnectorBlock`).
const MODE: &str = "mode";
const INERT: &str = "inert";
const PULL: &str = "pull";

/// The saved link list on a connector's block entity (upstream
/// `AbstractElectricalConnector.write`'s `connections`): one compound per
/// link with the other end's `position` and the `wire` kind.
const CONNECTIONS: &str = "connections";
const POSITION: &str = "position";
const WIRE: &str = "wire";

/// The connector a wire in hand is bound to, per player. Upstream keeps it on
/// the stack (`BOUND_TO`), but a hand-stack edit inside a use hook does not
/// survive the click at this pin, so the port keeps it on the player.
static WIRE_BINDING: AttachmentType<Option<ConnectorPos>> = AttachmentType {
    namespace: "createnewage",
    name: "wire_binding",
    default: no_binding,
    codec: Some(AttachmentCodec {
        encode: encode_binding,
        decode: decode_binding,
    }),
    copy_on_death: false,
    sync: false,
};

/// A player with no wire bound.
fn no_binding() -> Option<ConnectorPos> {
    None
}

/// The binding's saved form; `None` saves as an empty compound.
fn encode_binding(binding: &Option<ConnectorPos>) -> Result<Compound, AttachmentError> {
    let mut saved = Compound::new();
    if let Some(pos) = binding {
        saved.insert(POSITION.into(), Tag::IntArray(pos.to_vec()));
    }
    Ok(saved)
}

/// What [`encode_binding`] wrote; anything but a three-int position is no binding.
fn decode_binding(saved: &Compound) -> Result<Option<ConnectorPos>, AttachmentError> {
    match saved.get(&POSITION.into()) {
        Some(Tag::IntArray(values)) if values.len() == 3 => {
            Ok(Some([values[0], values[1], values[2]]))
        }
        _ => Ok(None),
    }
}

/// The level the host has in place: the level a player's hook runs in.
fn level_in_place(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

/// Whether `pos` holds this port's connector.
fn is_connector(host: &dyn Host, level: LevelRef, pos: ConnectorPos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == CONNECTOR)
}

/// One end's saved link: the other end's position and the wire kind.
fn link_nbt(link: &Link, from: ConnectorPos) -> Compound {
    let mut saved = Compound::new();
    if let Some(other) = link.other(from) {
        saved.insert(POSITION.into(), Tag::IntArray(other.to_vec()));
    }
    saved.insert(WIRE.into(), Tag::String(link.wire.id().into()));
    saved
}

/// Reads a connector's saved links as links from `pos`.
fn read_links(host: &dyn Host, level: LevelRef, pos: ConnectorPos) -> Vec<Link> {
    if !is_connector(host, level, pos) {
        return Vec::new();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return Vec::new();
    };
    let Some(data) = entity.data(host) else {
        return Vec::new();
    };
    let Some(Tag::List(entries)) = data.get(&CONNECTIONS.into()) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            let Tag::Compound(saved) = entry else {
                return None;
            };
            let other = match saved.get(&POSITION.into()) {
                Some(Tag::IntArray(values)) if values.len() == 3 => {
                    [values[0], values[1], values[2]]
                }
                _ => return None,
            };
            let wire = match saved.get(&WIRE.into()) {
                Some(Tag::String(id)) => WireKind::from_id(&id.to_string_lossy())?,
                _ => return None,
            };
            Link::new(pos, other, wire)
        })
        .collect()
}

/// Writes a connector's whole saved link list.
fn write_links(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: ConnectorPos,
    links: &[Link],
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let entries: Vec<Tag> = links
        .iter()
        .map(|link| Tag::Compound(link_nbt(link, pos)))
        .collect();
    let mut saved = Compound::new();
    saved.insert(CONNECTIONS.into(), Tag::List(entries));
    entity.merge_data(host, saved).unwrap_or(false)
}

/// Adds `link` to both ends' saved lists (upstream `connect` writes both
/// connectors).
fn save_link(host: &mut dyn ServerHost, level: LevelRef, link: Link) -> bool {
    let mut at_a = read_links(&*host, level, link.a);
    let mut at_b = read_links(&*host, level, link.b);
    if !at_a.contains(&link) {
        at_a.push(link);
    }
    if !at_b.contains(&link) {
        at_b.push(link);
    }
    let wrote_a = write_links(host, level, link.a, &at_a);
    let wrote_b = write_links(host, level, link.b, &at_b);
    wrote_a && wrote_b
}

/// The whole network reachable from `start`: its links, and how many
/// connectors were visited (bounded by the pathfinding depth).
fn collect_network(
    host: &mut dyn ServerHost,
    level: LevelRef,
    start: ConnectorPos,
) -> (WireGraph, usize) {
    let mut graph = WireGraph::new();
    let mut seen = vec![start];
    let mut queue = vec![start];
    while let Some(pos) = queue.pop() {
        for link in read_links(&*host, level, pos) {
            graph.insert_link(link);
            let Some(other) = link.other(pos) else {
                continue;
            };
            if !seen.contains(&other) && seen.len() <= MAX_PATHFINDING_DEPTH {
                seen.push(other);
                queue.push(other);
            }
        }
    }
    (graph, seen.len())
}

/// A command argument as a block position.
fn block_pos(invocation: &CommandInvocation, name: &str) -> Option<ConnectorPos> {
    match invocation.argument(name) {
        Some(CommandArgumentValue::BlockPos(pos)) => Some(*pos),
        _ => None,
    }
}

/// One line of command feedback to the command's source.
fn reply(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// A short line to the player's action bar, as upstream's
/// `displayClientMessage(..., true)`.
fn say(host: &mut dyn ServerHost, player: u128, line: &str) {
    if let Some(player) = host.player(player) {
        let _ = player.action_bar(host, Text::literal(line));
    }
}

/// Takes one wire from the used hand; a creative player's hand keeps it
/// (`ItemPlace::extract` follows `forInfiniteMaterials`), as upstream's
/// `!player.isCreative()` check does.
fn consume_one(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) {
    let place = ItemPlace::PlayerHand {
        player: event.player,
        hand: event.hand,
    };
    let resource = ItemResource::of(event.stack);
    let _ = host.transaction(|host, tx| -> Result<u32, ()> {
        Ok(place.extract(&mut *host, tx, &resource, 1))
    });
}

/// The copper wire's linking use (upstream `ElectricWireItem.useOn`): the
/// first click on a connector binds it to the player, the second connects the
/// pair (both block entities save the link) and spends one wire.
struct CopperWirePart;

#[mod_api::horizon_part]
impl ItemPart for CopperWirePart {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let level = level_in_place(&*host)?;
        let clicked = event.pos;
        if !is_connector(&*host, level, clicked) {
            return None;
        }
        let holder = Holder::Player(event.player);
        let bound = WIRE_BINDING
            .get_existing(host.attachments(), holder)
            .ok()
            .flatten()
            .flatten();
        let Some(bound) = bound else {
            let _ = WIRE_BINDING.set(host.attachments(), holder, Some(clicked));
            say(host, event.player, "Bound to connector");
            return Some(InteractionResult::Success);
        };
        if bound == clicked {
            let _ = WIRE_BINDING.remove(host.attachments(), holder);
            say(
                host,
                event.player,
                "You cannot connect a connector to itself",
            );
            return Some(InteractionResult::Fail);
        }
        if !wire_reaches(bound, clicked, MAX_WIRE_LENGTH) {
            say(
                host,
                event.player,
                "Too far away! Maximum wire length is 16 blocks",
            );
            return Some(InteractionResult::Fail);
        }
        if !is_connector(&*host, level, bound) {
            let _ = WIRE_BINDING.remove(host.attachments(), holder);
            say(host, event.player, "Unbound from connector");
            return Some(InteractionResult::Fail);
        }
        let existing = read_links(&*host, level, clicked);
        if existing
            .iter()
            .any(|link| link.other(clicked) == Some(bound))
        {
            let _ = WIRE_BINDING.remove(host.attachments(), holder);
            say(host, event.player, "These connectors are already connected");
            return Some(InteractionResult::Fail);
        }
        let Some(link) = Link::new(bound, clicked, WireKind::Copper) else {
            let _ = WIRE_BINDING.remove(host.attachments(), holder);
            return Some(InteractionResult::Fail);
        };
        save_link(host, level, link);
        let _ = WIRE_BINDING.remove(host.attachments(), holder);
        consume_one(host, event);
        say(host, event.player, "Connected connector");
        Some(InteractionResult::Consume)
    }
}

/// The connector's own half: its block entity payload and the wrench's mode
/// cycle (upstream `ElectricalConnectorBlock.onWrenched`).
struct ConnectorPart;

#[mod_api::horizon_part]
impl BlockEntityPart for ConnectorPart {}

#[mod_api::horizon_part]
impl BlockPart for ConnectorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        if stack.item().id(&*host) != WRENCH {
            return None;
        }
        let state = host.block_state_string(event.state).unwrap_or_default();
        let next = if state.contains("mode=pull") {
            INERT
        } else {
            PULL
        };
        let pos = event.click.pos;
        Some(if host.set_block_property(pos, MODE, next) {
            InteractionResult::Success
        } else {
            InteractionResult::Fail
        })
    }
}

/// The basic motor's block entity: an empty part (its kinetic handler reads
/// the FE amount from the entity's saved compound).
struct MotorPart;

#[mod_api::horizon_part]
impl BlockEntityPart for MotorPart {}

#[mod_api::horizon_part]
impl BlockPart for MotorPart {}

/// The kinetic axis a motor facing state names.
fn motor_direction(axis: &str) -> Option<Direction> {
    match axis {
        "up" => Some(Direction::Up),
        "down" => Some(Direction::Down),
        "north" => Some(Direction::North),
        "south" => Some(Direction::South),
        "east" => Some(Direction::East),
        "west" => Some(Direction::West),
        _ => None,
    }
}

/// Reads the motor's FE amount from a saved block entity compound.
fn decode_motor_energy(data: &Compound) -> u32 {
    match data.get(&MOTOR_ENERGY.into()) {
        Some(Tag::Int(value)) if *value >= 0 => *value as u32,
        Some(Tag::Long(value)) if *value >= 0 => u32::try_from(*value).unwrap_or(u32::MAX),
        _ => 0,
    }
}

/// Whether `pos` holds this port's basic motor.
fn is_basic_motor(host: &dyn Host, level: LevelRef, pos: ConnectorPos) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == BASIC_MOTOR)
}

/// Reads a motor's FE from its block entity's saved compound.
fn motor_energy_from(host: &dyn Host, level: LevelRef, pos: ConnectorPos) -> u32 {
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let Some(data) = entity.data(host) else {
        return 0;
    };
    decode_motor_energy(&data)
}

/// Writes a motor's FE into its block entity's saved compound.
fn write_motor_energy(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: ConnectorPos,
    energy: u32,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let stored = i32::try_from(energy).unwrap_or(i32::MAX);
    let mut saved = Compound::new();
    saved.insert(MOTOR_ENERGY.into(), Tag::Int(stored));
    entity.merge_data(host, saved).unwrap_or(false)
}

/// The kinetic handler a basic motor answers its network with: a shaft along
/// the facing axis generating the default 16 rpm while its FE buffer is not
/// empty. A dry motor still answers a node (at 0 rpm, 0 SU), so its network
/// connects to it and resolves 0.0.
struct MotorKineticHandler {
    axis: Direction,
    energy: u32,
}

impl KineticHandler for MotorKineticHandler {
    fn kinetic(&self, _host: &mut dyn ServerHost) -> Option<KineticNode> {
        let speed = motor_kinetic_speed(self.energy);
        let capacity = motor_kinetic_capacity(self.energy);
        Some(KineticNode::shaft(self.axis).generating(speed, capacity))
    }
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declares the connector's and motor's block entities, attaches the
    /// copper wire's linking use and the connector's own part, and registers
    /// the motor's kinetic source on the pin's `horizon:kinetic` capability.
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        let wire = r.item_key(COPPER_WIRE);
        r.item_part(wire, CopperWirePart);
        let kind = r
            .block_entity_type("electrical_connector")
            .blocks(&[CONNECTOR])
            .build();
        if let Err(error) = r.block_entity_part(&kind, ConnectorPart) {
            cx.refuse(&format!(
                "createnewage: the connector part was refused: {error}"
            ));
        }
        let motor_block = r.block_key(BASIC_MOTOR);
        let motor_kind = r
            .block_entity_type("basic_motor")
            .blocks(&[BASIC_MOTOR])
            .build();
        if let Err(error) = r.block_entity_part(&motor_kind, MotorPart) {
            cx.refuse(&format!(
                "createnewage: the motor part was refused: {error}"
            ));
        }
        r.block_capability(&KINETIC, &motor_block, |host, at, _state, entity| {
            let facing = at
                .level
                .block_property(&*host, at.pos, "facing")
                .unwrap_or_else(|| "north".into());
            let axis = motor_axis(&facing).and_then(motor_direction)?;
            let energy = entity
                .and_then(|entity| entity.data(&*host))
                .map_or(0, |data| decode_motor_energy(&data));
            Some(Box::new(MotorKineticHandler { axis, energy }))
        });
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new(
            "createnewage connector paths <from:block_pos> <to:block_pos>",
        ));
        event.commands.push(Command::new(
            "createnewage motor charge <pos:block_pos> <amount:integer>",
        ));
        event
            .commands
            .push(Command::new("createnewage motor readout <pos:block_pos>"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let invocation = event.command;
        let literals: Vec<&str> = invocation.literals.iter().map(String::as_str).collect();
        if literals == ["createnewage", "motor", "charge"] {
            let Some(pos) = block_pos(invocation, "pos") else {
                reply(host, "usage: /createnewage motor charge <pos> <amount>");
                return Flow::Cancel;
            };
            let Some(CommandArgumentValue::Integer(amount)) = invocation.argument("amount") else {
                reply(host, "usage: /createnewage motor charge <pos> <amount>");
                return Flow::Cancel;
            };
            let dimension = invocation.dimension.id(host);
            let Some(level) = dimension.as_deref().and_then(|id| host.level(id)) else {
                reply(host, "createnewage: that dimension is not loaded");
                return Flow::Cancel;
            };
            if !is_basic_motor(&*host, level, pos) {
                reply(host, "createnewage motor: no basic_motor at that position");
                return Flow::Cancel;
            }
            let current = motor_energy_from(&*host, level, pos);
            let added = u32::try_from(*amount).unwrap_or(0);
            let next = motor_energy_after_charge(current, added, BASIC_MOTOR_CAPACITY);
            if !write_motor_energy(host, level, pos, next) {
                reply(
                    host,
                    "createnewage motor: could not write the motor's energy",
                );
                return Flow::Cancel;
            }
            let line = format!("createnewage motor energy={next}");
            reply(host, &line);
            return Flow::Cancel;
        }
        if literals == ["createnewage", "motor", "readout"] {
            let Some(pos) = block_pos(invocation, "pos") else {
                reply(host, "usage: /createnewage motor readout <pos>");
                return Flow::Cancel;
            };
            let dimension = invocation.dimension.id(host);
            let Some(level) = dimension.as_deref().and_then(|id| host.level(id)) else {
                reply(host, "createnewage: that dimension is not loaded");
                return Flow::Cancel;
            };
            if !is_basic_motor(&*host, level, pos) {
                reply(host, "createnewage motor: no basic_motor at that position");
                return Flow::Cancel;
            }
            let energy = motor_energy_from(&*host, level, pos);
            let speed = kinetic_speed_at(host, level, pos);
            let line = motor_readout(speed, energy);
            reply(host, &line);
            return Flow::Cancel;
        }
        if literals != ["createnewage", "connector", "paths"] {
            return Flow::Continue;
        }
        let from = block_pos(invocation, "from");
        let to = block_pos(invocation, "to");
        let (Some(from), Some(to)) = (from, to) else {
            reply(host, "usage: /createnewage connector paths <from> <to>");
            return Flow::Cancel;
        };
        let dimension = invocation.dimension.id(host);
        let Some(level) = dimension.as_deref().and_then(|id| host.level(id)) else {
            reply(host, "createnewage: that dimension is not loaded");
            return Flow::Cancel;
        };
        let (graph, connectors) = collect_network(host, level, from);
        let path = graph.find_path(from, to, MAX_PATHFINDING_DEPTH);
        let conductivity = path
            .as_deref()
            .map_or(0, |path| graph.path_conductivity(path));
        let paths = if path.is_some() { 1 } else { 0 };
        let line = format!(
            "createnewage connector paths={paths} conductivity={conductivity} connectors={connectors}"
        );
        reply(host, &line);
        Flow::Cancel
    }
}
