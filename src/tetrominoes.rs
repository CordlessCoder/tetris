use std::fmt::{Debug, UpperHex, Write};

// A 5x5 bitmask used for representing a shape
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Shape(u32);

const SIZE: u8 = 5;

// const I: Shape = Shape::from_text(
//     "
//     .....
//     .....
//     .####
//     .....
//     .....
//     "
//     );

const fn keep_n_upper_bits(bits: u8, mask: u32) -> u32 {
    if bits >= 32 {
        return mask;
    }
    mask & ((1 << bits) - 1)
}

const fn mask_for_bit(row: u8, column: u8) -> u32 {
    assert!(row < SIZE);
    assert!(column < SIZE);
    let bit_number = row * SIZE + column;
    1 << bit_number
}

const fn splat_rows(row: u8) -> u32 {
    let row = row as u32;
    row | (row << SIZE) | (row << (SIZE * 2)) | (row << (SIZE * 3)) | (row << (SIZE * 4))
}

fn gather_column(mask: u32, column: u8) -> u8 {
    const fn extract_bit(mask: u32, bit: u8) -> u8 {
        ((mask >> bit) & 1) as u8
    }

    let mask = mask >> column;
    extract_bit(mask, 0)
        | extract_bit(mask, SIZE) << 1
        | extract_bit(mask, SIZE * 2) << 2
        | extract_bit(mask, SIZE * 3) << 3
        | extract_bit(mask, SIZE * 4) << 4
}

impl Shape {
    pub const fn new(bits: u32) -> Self {
        Self(bits)
    }
    pub const fn set_bit(&mut self, row: u8, column: u8, value: bool) {
        let masked_bit = mask_for_bit(row, column);
        if value {
            self.0 |= masked_bit;
        } else {
            self.0 &= !masked_bit;
        }
    }
    pub const fn set_row(&mut self, row: u8, bits: u8) {
        self.0 &= !(((1 << SIZE) - 1) << (row * SIZE));
        self.0 |= (bits as u32) << (row * SIZE);
    }
    pub const fn is_set(&self, row: u8, column: u8) -> bool {
        let masked_bit = mask_for_bit(row, column);
        (self.0 & masked_bit) != 0
    }
    pub const fn from_text(text: &str) -> Self {
        let mut text = text.as_bytes().trim_ascii();
        let mut shape = Shape::new(0);

        let mut row = 0;
        while row < SIZE {
            let mut column = 0;
            while column < SIZE {
                let current;
                (current, text) = text.split_first().unwrap();
                let enabled = match current {
                    b'#' => true,
                    b'.' => false,
                    _ => panic!("Unexpected character in shape string"),
                };
                shape.set_bit(row, column, enabled);

                column += 1;
            }
            text = text.trim_ascii();
            row += 1;
        }

        shape
    }
    pub const fn as_shifted_left(self) -> Self {
        let Self(mut mask) = self;
        mask >>= 1;
        mask &= 0b01111_01111_01111_01111_01111;
        Self(mask)
    }
    pub const fn as_shifted_right(self) -> Self {
        let Self(mut mask) = self;
        mask <<= 1;
        mask &= 0b11110_11110_11110_11110_11110;
        Self(mask)
    }
    pub const fn as_shifted_up(self) -> Self {
        let Self(mut mask) = self;
        mask >>= 5;
        Self(mask)
    }
    pub const fn as_shifted_down(self) -> Self {
        let Self(mut mask) = self;
        mask <<= 5;
        mask = keep_n_upper_bits(25, mask);
        Self(mask)
    }
    pub const fn flip_columns(self) -> Self {
        let shape = self.0;
        let mut flipped = 0;
        flipped |= keep_n_upper_bits(SIZE, shape >> (SIZE * 4));
        flipped |= keep_n_upper_bits(SIZE, shape >> (SIZE * 3)) << SIZE;
        flipped |= keep_n_upper_bits(SIZE, shape >> (SIZE * 2)) << (SIZE * 2);
        flipped |= keep_n_upper_bits(SIZE, shape >> SIZE) << (SIZE * 3);
        flipped |= keep_n_upper_bits(SIZE, shape) << (SIZE * 4);
        Shape(flipped)
    }
    pub const fn flip_rows_and_columns(self) -> Self {
        let shape = self.0;
        Shape(shape.reverse_bits() >> (32 - SIZE * SIZE))
    }
    pub const fn flip_rows(self) -> Self {
        self.flip_rows_and_columns().flip_columns()
    }
    pub fn rotated_cw(self) -> Self {
        let shape = self.0;
        let mut rotated = Shape::new(0);
        rotated.set_row(0, gather_column(shape, 0));
        rotated.set_row(1, gather_column(shape, 1));
        rotated.set_row(2, gather_column(shape, 2));
        rotated.set_row(3, gather_column(shape, 3));
        rotated.set_row(4, gather_column(shape, 4));
        rotated.flip_rows()
    }
    pub fn rotated_ccw(self) -> Self {
        self.rotated_cw().flip_rows_and_columns()
    }
}

impl UpperHex for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..SIZE {
            for column in 0..SIZE {
                let displayed = if self.is_set(row, column) { "##" } else { ".." };
                f.write_str(displayed)?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    }
}
