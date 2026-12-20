use std::cmp::PartialEq;
use tauri::AppHandle;
use crate::x32_osc::{CommandError, CommandResult, ConnectionManager};
use crate::x32_osc::patch_model::patch_types::{InputAuxBlock, InputBlock};
use crate::x32_osc::patch_model::patch_types::InputAuxBlock::UIN1_6;
use crate::x32_osc::patch_model::patch_types::InputBlock::UIN1_8;

mod patch_types;

#[derive(Debug)]
struct InputModel {
    block_1: InputBlock,
    block_9: InputBlock,
    block_17: InputBlock,
    block_25: InputBlock,
    block_aux: InputAuxBlock,
    user_in: [u8; 32],
}

impl InputModel {
    fn new() -> Self {
        InputModel {
            // Initialize all inputs to OFF using first user patch block
            block_1: UIN1_8,
            block_9: UIN1_8,
            block_17: UIN1_8,
            block_25: UIN1_8,
            block_aux: UIN1_6,
            user_in: [0; 32],
        }
    }

    fn convert(grid_patch: Vec<u8>) -> CommandResult<Self> {
        let mut blocks: [u8; 5] = [0; 5];
        let mut user_blocks_used: [bool; 4] = [false; 4];
        let mut user: [u8; 32] = [0; 32];

        // Normal Input Blocks, use user inputs only where needed to leave them for auxes
        for i in 0..4 {
            let valid_block = {
                // Block starts at a multiple of 8
                if (grid_patch[i*8]-1)%8 == 0 {
                    let mut valid = true;
                    for j in 1..8 {
                        // Block must have 8 consecutive patch selections
                        if (grid_patch[i*8+j] == grid_patch[i*8+j-1]+1) {
                            continue;
                        } else {
                            valid = false;
                            break;
                        }
                    }
                    valid
                } else {
                    false
                }
            };

            if valid_block {
                blocks[i] = grid_patch[i*8] / 8;
            } else {
                user_blocks_used[i] = true;
                for j in 0..8 {
                    user[i*8+j] = grid_patch[i*8+j];
                }
            }
        }

        let valid_aux_block = {
            // Block starts at a multiple of 8
            if (grid_patch[32]-1)%8 == 0 {
                let mut valid = true;
                let mut last_off = false;
                let mut num_patched = 1;
                for j in 1..6 {
                    // Block must have 2, 4, or 6 consecutive patch selections
                    if (grid_patch[32+j] == grid_patch[32+j-1]+1 && !last_off) {
                        num_patched += 1;
                        continue;
                    } else if grid_patch[32+j] == 0 {
                        last_off = true;
                        continue;
                    } else {
                        valid = false;
                        break;
                    }
                }
                valid && (num_patched % 2) == 0
            } else {
                false
            }
        };

        if valid_aux_block {
            blocks[4] = grid_patch[32] / 8;
        } else {
            if user_blocks_used.iter().all(|x| *x) {
                return Err(CommandError::InvalidOp("Not enough user blocks to patch! Please patch at least one block of inputs or aux inputs in order!".to_owned()));
            }

            let idx = user_blocks_used.iter().position(|x| !(*x)).expect("Should have unused user blocks, not all were used above.");

            for j in 0..6 {
                user[idx*8+j] = grid_patch[32+j];
            }
        }

        Ok(InputModel {
            block_1: blocks[0],
            block_9: blocks[1],
            block_17: blocks[2],
            block_25: blocks[3],
            block_aux: blocks[4],
            user_in: user.clone(),
        })
    }
}

impl PartialEq<Self> for InputModel {
    fn eq(&self, other: &Self) -> bool {
        self.block_1 == other.block_1
        && self.block_9 == other.block_9
        && self.block_17 == other.block_17
        && self.block_25 == other.block_25
        && self.block_aux == other.block_aux
        && self.user_in == other.user_in
    }
}

struct PatchModel {
    event_handle: AppHandle,
    connection_manager: ConnectionManager,
    input_model: InputModel,
}

impl PatchModel {
    fn new(event_handle: AppHandle, connection_manager: ConnectionManager) -> Self {
        PatchModel {
            event_handle,
            connection_manager,
            input_model: InputModel::new(),
        }
    }

    fn update_from_ui() {

    }

    fn update_from_console() {

    }
}

mod tests {
    use crate::x32_osc::patch_model::InputModel;
    use crate::x32_osc::patch_model::patch_types::InputAuxBlock::*;
    use crate::x32_osc::patch_model::patch_types::InputBlock::*;

    #[test]
    fn valid_ui_inputs() -> Result<(), String> {
        let valid = [
            ([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 161, 162, 163, 164, 165, 166],
             InputModel{
                block_1: IN1_8,
                block_9: IN9_16,
                block_17: IN17_24,
                block_25: IN25_32,
                block_aux: AUX1_6,
                user_in: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]}
            ),
            ([33, 34, 35, 36, 37, 38, 39, 40, 81, 82, 83, 84, 85, 86, 87, 88, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 161, 162, 163, 164, 165, 166],
             InputModel{
                 block_1: A1_8,
                 block_9: B1_8,
                 block_17: IN1_8,
                 block_25: IN9_16,
                 block_aux: AUX1_6,
                 user_in: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]}
            ),
            ([33, 34, 35, 36, 37, 38, 39, 40, 35, 38, 40, 33, 35, 36, 37, 34, 41, 42, 43, 44, 45, 46, 47, 48, 45, 46, 41, 42, 48, 50, 1, 2, 129, 130, 131, 132, 0, 0],
             InputModel{
                 block_1: A1_8,
                 block_9: UIN9_16,
                 block_17: A9_16,
                 block_25: UIN25_32,
                 block_aux: CARD1_4,
                 user_in: [0, 0, 0, 0, 0, 0, 0, 0, 35, 38, 40, 33, 35, 36, 37, 34, 0, 0, 0, 0, 0, 0, 0, 0, 45, 46, 41, 42, 48, 50, 1, 2]}
            ),
            ([33, 34, 35, 36, 37, 38, 39, 40, 35, 38, 40, 33, 35, 36, 37, 34, 41, 42, 43, 44, 45, 46, 47, 48, 45, 46, 41, 42, 48, 50, 1, 2, 129, 130, 131, 132, 133, 134],
             InputModel{
                 block_1: A1_8,
                 block_9: UIN9_16,
                 block_17: A9_16,
                 block_25: UIN25_32,
                 block_aux: CARD1_6,
                 user_in: [0, 0, 0, 0, 0, 0, 0, 0, 35, 38, 40, 33, 35, 36, 37, 34, 0, 0, 0, 0, 0, 0, 0, 0, 45, 46, 41, 42, 48, 50, 1, 2]}
            ),
            ([161, 162, 163, 164, 165, 166, 0, 0, 35, 38, 40, 33, 35, 36, 37, 34, 41, 42, 43, 44, 45, 46, 47, 48, 45, 46, 41, 42, 48, 50, 1, 2, 1, 3, 5, 7, 9, 12],
             InputModel{
                 block_1: UIN9_16,
                 block_9: UIN17_24,
                 block_17: A9_16,
                 block_25: UIN25_32,
                 block_aux: UIN1_6,
                 user_in: [1, 3, 5, 7, 9, 12, 0, 0, 161, 162, 163, 164, 165, 166, 0, 0, 35, 38, 40, 33, 35, 36, 37, 34, 45, 46, 41, 42, 48, 50, 1, 2]}
            ),
        ];
        for (input, expected) in valid.iter() {
            let result = InputModel::convert(input.to_vec())?;
            assert_eq!(result, *expected);
        }
        Ok(())
    }

    #[test]
    fn invalid_ui_inputs() -> Result<(), String> {
        let invalid = [
            [1, 2, 1, 3, 1, 5, 6, 8, 9, 1, 11, 12, 14, 14, 15, 16, 17, 15, 19, 20, 21, 22, 23, 24, 25, 10, 12, 28, 29, 30, 31, 32, 1, 2, 3, 1, 2, 3],
        ];
        for input in invalid.iter() {
            let result = InputModel::convert(input.to_vec());
            assert!(result.is_err());
        }
        Ok(())
    }

    #[test]
    fn console_inputs_to_grid() -> Result<(), String> {
        Ok(())
    }
}