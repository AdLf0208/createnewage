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
}
