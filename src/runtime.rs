//! Pure rules for the Create New Age slice-1 copper wire family: the two
//! vanilla crafting steps between `copper_wire` items and `copper_wire_block`.
//! No game types here — the data files carry the same shapes, and these tests
//! pin the counts the recipes must produce (4 wires <-> 1 block, upstream
//! `recipe/shaped/copper_wire_block.json` + `recipe/shapeless/copper_wire.json`).
//!
//! Wiring/energy behaviour is NOT here: it is
//! `blocked(parent-surface: create_reborn:electrical_connector)` (see notes).

/// The standalone wire item id under this port's own namespace.
pub const COPPER_WIRE: &str = "createnewage:copper_wire";

/// The placeable wire block id under this port's own namespace.
pub const COPPER_WIRE_BLOCK: &str = "createnewage:copper_wire_block";

/// Wires packed into one wire block (2x2 shaped recipe).
pub const WIRES_PER_BLOCK: u32 = 4;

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
    }
}
