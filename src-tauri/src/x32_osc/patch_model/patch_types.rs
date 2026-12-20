#[derive(Debug, PartialEq, Clone, Copy)]
pub enum InputBlock {
    IN1_8,
    IN9_16,
    IN17_24,
    IN25_32,
    A1_8,
    A9_16,
    A17_24,
    A25_32,
    A33_40,
    A41_48,
    B1_8,
    B9_16,
    B17_24,
    B25_32,
    B33_40,
    B41_48,
    CARD1_8,
    CARD9_16,
    CARD17_24,
    CARD25_32,
    UIN1_8,
    UIN9_16,
    UIN17_24,
    UIN25_32
}

impl InputBlock {
    pub fn value(&self) -> u8 {
        match self {
            InputBlock::IN1_8 => {0}
            InputBlock::IN9_16 => {1}
            InputBlock::IN17_24 => {2}
            InputBlock::IN25_32 => {3}
            InputBlock::A1_8 => {4}
            InputBlock::A9_16 => {5}
            InputBlock::A17_24 => {6}
            InputBlock::A25_32 => {7}
            InputBlock::A33_40 => {8}
            InputBlock::A41_48 => {9}
            InputBlock::B1_8 => {10}
            InputBlock::B9_16 => {11}
            InputBlock::B17_24 => {12}
            InputBlock::B25_32 => {13}
            InputBlock::B33_40 => {14}
            InputBlock::B41_48 => {15}
            InputBlock::CARD1_8 => {16}
            InputBlock::CARD9_16 => {17}
            InputBlock::CARD17_24 => {18}
            InputBlock::CARD25_32 => {19}
            InputBlock::UIN1_8 => {20}
            InputBlock::UIN9_16 => {21}
            InputBlock::UIN17_24 => {22}
            InputBlock::UIN25_32 => {23}
        }
    }

    /// Maps user routing numbers (used for 1 by 1 patching throughout the app) to
    /// the correct regular patching block. Matching enum variant or an error is returned.
    pub fn starting_at(start_num: u8) -> Result<Self, String> {
        match start_num {
            1 => Ok(InputBlock::IN1_8),
            9 => Ok(InputBlock::IN9_16),
            17 => Ok(InputBlock::IN17_24),
            25 => Ok(InputBlock::IN25_32),
            33 => Ok(InputBlock::A1_8),
            41 => Ok(InputBlock::A9_16),
            49 => Ok(InputBlock::A17_24),
            57 => Ok(InputBlock::A25_32),
            65 => Ok(InputBlock::A33_40),
            73 => Ok(InputBlock::A41_48),
            81 => Ok(InputBlock::B1_8),
            89 => Ok(InputBlock::B9_16),
            97 => Ok(InputBlock::B17_24),
            105 => Ok(InputBlock::B25_32),
            113 => Ok(InputBlock::B33_40),
            121 => Ok(InputBlock::B41_48),
            129 => Ok(InputBlock::CARD1_8),
            137 => Ok(InputBlock::CARD9_16),
            145 => Ok(InputBlock::CARD17_24),
            153 => Ok(InputBlock::CARD25_32),
            _ => Err(format!("Invalid start_num for regular block: {}", start_num))
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum InputAuxBlock {
    AUX1_6,
    IN1_2,
    IN1_4,
    IN1_6,
    A1_2,
    A1_4,
    A1_6,
    B1_2,
    B1_4,
    B1_6,
    CARD1_2,
    CARD1_4,
    CARD1_6,
    UIN1_2,
    UIN1_4,
    UIN1_6
}

impl InputAuxBlock {
    pub fn value(&self) -> u8 {
        match self {
            InputAuxBlock::AUX1_6 => {0}
            InputAuxBlock::IN1_2 => {1}
            InputAuxBlock::IN1_4 => {2}
            InputAuxBlock::IN1_6 => {3}
            InputAuxBlock::A1_2 => {4}
            InputAuxBlock::A1_4 => {5}
            InputAuxBlock::A1_6 => {6}
            InputAuxBlock::B1_2 => {7}
            InputAuxBlock::B1_4 => {8}
            InputAuxBlock::B1_6 => {9}
            InputAuxBlock::CARD1_2 => {10}
            InputAuxBlock::CARD1_4 => {11}
            InputAuxBlock::CARD1_6 => {12}
            InputAuxBlock::UIN1_2 => {13}
            InputAuxBlock::UIN1_4 => {14}
            InputAuxBlock::UIN1_6 => {15}
        }
    }

    /// Checks whether a starting user input aligned number is valid for the AUX block.
    /// Cannot return enum variant since it also depends on length of the patch.
    pub(crate) fn validate_start_num(start_num: u8) -> Result<(), String> {
        match start_num {
            161 | 1 | 33 | 81 | 129 => Ok(()),
            _ => Err(format!("Invalid start_num for aux block: {}", start_num))
        }
    }
    
    pub fn matching(start_num: u8, len: u8) -> Result<Self, String> {
        match (start_num, len) {
            (161, 6) => Ok(InputAuxBlock::AUX1_6),
            (1, 2) => Ok(InputAuxBlock::IN1_2),
            (1, 4) => Ok(InputAuxBlock::IN1_4),
            (1, 6) => Ok(InputAuxBlock::IN1_6),
            (33, 2) => Ok(InputAuxBlock::A1_2),
            (33, 4) => Ok(InputAuxBlock::A1_4),
            (33, 6) => Ok(InputAuxBlock::A1_6),
            (81, 2) => Ok(InputAuxBlock::B1_2),
            (81, 4) => Ok(InputAuxBlock::B1_4),
            (81, 6) => Ok(InputAuxBlock::B1_6),
            (129, 2) => Ok(InputAuxBlock::CARD1_2),
            (131, 4) => Ok(InputAuxBlock::CARD1_4),
            (131, 6) => Ok(InputAuxBlock::CARD1_6),
            _ => Err(format!("Invalid start_num for aux block: {}", start_num))
        }
    }
}