use std::cmp::PartialEq;
use tauri::AppHandle;
use crate::x32_osc::{CommandError, CommandResult, ConnectionManager};
use crate::x32_osc::patch_model::patch_types::{InputAuxBlock, InputBlock};
use crate::x32_osc::patch_model::patch_types::InputAuxBlock::*;
use crate::x32_osc::patch_model::patch_types::InputBlock::*;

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
        ui_inputs_valid(&grid_patch)?;

        let mut user_block_assigned = [false; 4];
        let mut ip_blocks = [InputBlock::UIN1_8; 4];
        let mut aux_block = InputAuxBlock::AUX1_6;

        // Check whether AUX needs user input space, make AUX patch
        // TODO: Maybe use slicing instead of iterating?
        let aux_start = grid_patch[32];
        let mut valid = true;
        let mut count = 0;
        let aux_valid_block = if InputAuxBlock::validate_start_num(aux_start).is_ok() {
            for i in 1..6 {
                if (grid_patch[32 + i] == grid_patch[32 + i - 1] + 1) && (grid_patch[32 + i - 1] != 0) {
                    count += 1;
                } else if grid_patch[32 + i] == 0 {
                    continue;
                } else {
                    valid = false;
                }
            }
            valid && InputAuxBlock::matching(aux_start, count).is_ok()
        } else { false };

        if aux_valid_block {
            aux_block = InputAuxBlock::matching(aux_start, count).expect("Already checked validity");
        } else {

        }

        // Check other blocks, use block patching if possible.
        // Try to use corresponding (same numbers) user input block first then fall back to next available


        Err(CommandError::InvalidOp("Convert not implemented".to_owned()))
    }
}

fn ui_inputs_valid(grid_patch: &Vec<u8>) -> CommandResult<()> {
    if grid_patch.len() != 38 {
        Err(CommandError::InvalidOp("Wrong number of inputs specified!".to_owned()))
    } else {
        let mut valid = true;

        for i in 0..grid_patch.len() {
            if grid_patch[i] > 168 {
                valid = false;
            }
        }
        if valid {
            Ok(())
        } else {
            Err(CommandError::InvalidOp("Input settings must match user input numbers (0-168)".to_owned()))
        }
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

fn ascending(patch: Vec<u8>, start: usize, len: usize) -> bool {
    for i in start..(start + len) {
        if patch[i] != patch[i - 1] + 1 {
            return false;
        }
    }
    true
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