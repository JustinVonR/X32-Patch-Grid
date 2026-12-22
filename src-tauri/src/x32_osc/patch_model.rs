use std::cmp::PartialEq;
use rosc::{OscMessage, OscType};
use crate::x32_osc::{CommandError, CommandResult, PatchType, X32OscMessage};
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

    fn update(&mut self, new: Self) {
        self.block_1 = new.block_1.clone();
        self.block_9 = new.block_9.clone();
        self.block_17 = new.block_17.clone();
        self.block_25 = new.block_25.clone();
        self.block_aux = new.block_aux.clone();
        self.user_in = new.user_in.clone();
    }

    fn convert(grid_patch: Vec<u8>) -> CommandResult<Self> {
        ui_inputs_valid(&grid_patch)?;

        let mut user_block_assigned = [false; 4];
        let mut ip_blocks = [InputBlock::UIN1_8; 4];
        let mut aux_block = InputAuxBlock::AUX1_6;
        let mut user_in = [0; 32];

        // Check whether AUX ins can be patched as a block, assign first user block if needed
        let mut aux_needs_user = true;
        {let aux_ins = &grid_patch[32..38];
        if let Ok(n) = num_consecutive(aux_ins) {
            if let Ok(block_val) = InputAuxBlock::matching(aux_ins[0], n) {
                aux_block = block_val;
                aux_needs_user = false;
            }
        }

        if aux_needs_user {
            let needed_len = aux_ins.iter().rposition(|&x| x > 0u8).unwrap_or_else(|| 5) + 1;
            user_block_assigned[0] = true;
            aux_block = match needed_len {
                1 | 2 => InputAuxBlock::UIN1_2,
                3 | 4 => InputAuxBlock::UIN1_4,
                _ => InputAuxBlock::UIN1_6
            };

            let block_len = if needed_len % 2 == 0 {needed_len} else {needed_len + 1};

            for i in 0..block_len {
                user_in[i] = aux_ins[i];
            }
        }}

        // Check normal input blocks to see if they can be patched as a block
        for i in 0..ip_blocks.len() {
            let curr_block = &grid_patch[(i*8)..(i*8+8)];
            let mut needs_user = true;
            if let Ok(8) = num_consecutive(curr_block) {
                if let Ok(block_val) = InputBlock::starting_at(curr_block[0]) {
                    needs_user = false;
                    ip_blocks[i] = block_val;
                }
            }

            if needs_user {
                let block_used =
                    if !user_block_assigned[i] {
                        user_block_assigned[i] = true;
                        i
                    } else if let Some(n) = user_block_assigned.iter().position(|x| !(*x)) {
                        user_block_assigned[n] = true;
                        n
                    } else {
                        return Err(CommandError::InvalidOp("Patch requires too many user input blocks. \
                        Please patch at least one group of 8 inputs as a sequential block.".to_owned()));
                    };

                let block_num = block_used.clone();
                ip_blocks[i] = match block_num {
                    0 => UIN1_8,
                    1 => UIN9_16,
                    2 => UIN17_24,
                    3 => UIN25_32,
                    _ => unreachable!()
                };

                for j in 0..curr_block.len() {
                    user_in[block_used*8 + j] = curr_block[j];
                }
            }
        }

        Ok(
            InputModel {
                block_1: ip_blocks[0],
                block_9: ip_blocks[1],
                block_17: ip_blocks[2],
                block_25: ip_blocks[3],
                block_aux: aux_block,
                user_in,
            }
        )
    }

    fn get_changes_osc(&self, new: &Self) -> CommandResult<Vec<X32OscMessage>> {
        let mut messages = vec![];

        if self.block_1 != new.block_1 {
            let msg = OscMessage {
                addr: "/config/routing/IN/1-8".to_string(),
                args: vec![OscType::Int(new.block_1.value() as i32)],
            };
            messages.push(X32OscMessage::new(msg)?)
        }

        if self.block_9 != new.block_9 {
            let msg = OscMessage {
                addr: "/config/routing/IN/9-16".to_string(),
                args: vec![OscType::Int(new.block_9.value() as i32)],
            };
            messages.push(X32OscMessage::new(msg)?)
        }

        if self.block_17 != new.block_17 {
            let msg = OscMessage {
                addr: "/config/routing/IN/17-24".to_string(),
                args: vec![OscType::Int(new.block_17.value() as i32)],
            };
            messages.push(X32OscMessage::new(msg)?)
        }

        if self.block_25 != new.block_25 {
            let msg = OscMessage {
                addr: "/config/routing/IN/25-32".to_string(),
                args: vec![OscType::Int(new.block_25.value() as i32)],
            };
            messages.push(X32OscMessage::new(msg)?)
        }

        if self.block_aux != new.block_aux {
            let msg = OscMessage {
                addr: "/config/routing/IN/AUX".to_string(),
                args: vec![OscType::Int(new.block_aux.value() as i32)],
            };
            messages.push(X32OscMessage::new(msg)?)
        }

        for i in 0..new.user_in.len() {
            if self.user_in[i] != new.user_in[i] {
                let msg = OscMessage {
                    addr: format!("/config/userrout/in/{:02}", i+1),
                    args: vec![OscType::Int(new.user_in[i] as i32)],
                };
                messages.push(X32OscMessage::new(msg)?)
            }
        }

        Ok(messages)
    }
}


fn num_consecutive(patch_block: &[u8]) -> CommandResult<u8> {
    let mut nonzero_count = 1;
    let mut valid = patch_block[0] != 0;
    if valid {
        let mut zero_found = false;
        for i in 1..patch_block.len() {
            if patch_block[i] == 0 {
                zero_found = true;
            } else if !zero_found && patch_block[i] == (patch_block[i - 1] + 1) {
                nonzero_count += 1;
            } else {
                valid = false;
            }
        }
    }
    if valid {
        Ok(nonzero_count)
    } else {
        Err(CommandError::InvalidOp("Cannot patch this input order with block patching".to_owned()))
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

pub struct PatchModel {
    input_model: InputModel,
}

impl PatchModel {
    pub fn new() -> Self {
        PatchModel {
            input_model: InputModel::new(),
        }
    }

    pub fn update_from_ui(&mut self, update_type: PatchType, ui_inputs: Vec<u8>) -> CommandResult<Vec<X32OscMessage>> {
        match update_type {
            PatchType::Input => {
                let new_input_model = InputModel::convert(ui_inputs)?;
                let changes_osc = self.input_model.get_changes_osc(&new_input_model)?;
                self.input_model.update(new_input_model);
                Ok(changes_osc)
            }
            PatchType::Output => {
                Ok(vec![])
            }
        }
    }

    pub fn update_from_console() {

    }
}

mod tests {
    use rosc::{OscMessage, OscType};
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
            ([161, 162, 163, 164, 165, 166, 0, 0, 35, 38, 40, 33, 35, 36, 37, 34, 1, 3, 5, 7, 9, 12, 15, 18, 45, 46, 41, 42, 48, 50, 1, 2, 1, 3, 5, 7, 0, 0],
             InputModel{
                 block_1: UIN9_16,
                 block_9: UIN17_24,
                 block_17: UIN1_8,
                 block_25: UIN25_32,
                 block_aux: UIN1_4,
                 user_in: [1, 3, 5, 7, 9, 12, 0, 0, 161, 162, 163, 164, 165, 166, 0, 0, 35, 38, 40, 33, 35, 36, 37, 34, 45, 46, 41, 42, 48, 50, 1, 2]}
            ),
            ([161, 162, 163, 164, 165, 166, 0, 0, 35, 38, 40, 33, 35, 36, 37, 34, 161, 162, 163, 164, 165, 166, 0, 0, 45, 46, 41, 42, 48, 50, 1, 2, 1, 3, 5, 7, 9, 12],
             InputModel{
                 block_1: UIN9_16,
                 block_9: UIN17_24,
                 block_17: UIN9_16,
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
            [1, 2, 1, 3, 1, 5, 6, 8, 9, 1, 11, 12, 14, 14, 15, 16, 17, 15, 19, 20, 21, 22, 23, 24, 25, 10, 12, 28, 29, 30, 31, 32, 1, 2, 3, 0, 0, 0],
            [170, 171, 1, 3, 1, 5, 6, 8, 9, 1, 11, 12, 14, 14, 15, 16, 17, 15, 19, 20, 21, 22, 23, 24, 25, 10, 12, 28, 29, 30, 31, 32, 1, 2, 3, 4, 5, 6],
            [1, 2, 4, 4, 5, 6, 7, 8, 9, 10, 12, 12, 13, 14, 15, 16, 17, 18, 18, 20, 21, 22, 23, 24, 161, 162, 163, 164, 165, 166, 167, 168, 1, 2, 3, 4, 5, 0],
        ];
        for input in invalid.iter() {
            let result = InputModel::convert(input.to_vec());
            assert!(result.is_err());
        }
        Ok(())
    }

    #[test]
    fn input_changes_osc() -> Result<(), String> {
                Ok(())
    }

    #[test]
    fn console_inputs_to_grid() -> Result<(), String> {
        Ok(())
    }
}