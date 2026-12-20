#[derive(Debug, PartialEq)]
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
    fn value(&self) -> u8 {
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
    fn value(&self) -> u8 {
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
}