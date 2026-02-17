use std::ops::{Index, IndexMut};

pub fn main() {
    let mut board: Board = Default::default();
    println!("Hello, world!");
}

#[repr(C)]
pub union Board {
    pub bits: u64,
    pub rows: [u8; 8],
}

impl Default for Board {
    fn default() -> Self {
        Board { bits: 0 }
    }
}

impl IndexMut<usize> for Board {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe { &mut self.rows[index] }
    }
}

impl Index<usize> for Board {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        unsafe { &self.rows[index] }
    }
}

impl Board {
    fn from_bytes(rows: [u8; 8]) -> Self {
        Self { rows }
    }

    fn blast(&mut self) {
        let mut cols_to_blast = self[0];
        for i in 1..8 {
            cols_to_blast &= self[i];
        }
        for i in 0..8 {
            if self[i] == 255 {
                self[i] = 0;
            }
            self[i] &= !cols_to_blast;
        }
    }

    fn print(&self) {
        println!("┌────────────────┐");
        for i in 0..8 {
            print!("│");
            for j in 0..8 {
                if (self[i] << j) & 0b10000000 != 0 {
                    print!("[]");
                } else {
                    print!("  ");
                }
            }
            println!("│");
        }
        println!("└────────────────┘");
    }
}

#[test]
fn test_blast() {
    let mut board = Board::from_bytes([
        0b11111111, //
        0b11111111, //
        0b11000000, //
        0b11000000, //
        0b11000000, //
        0b11000011, //
        0b11000011, //
        0b11001111,
    ]);
    board.print();
    board.blast();
    board.print();
}

pub struct Piece {
    pub bits: u64,
    pub w: u8,
    pub h: u8,
}

impl Piece {
    fn from_bytes(rows: [u8; 8]) -> Piece {
        let mut min_row = 255;
        let mut max_row = 0;
        let mut min_col = 255;
        let mut max_col = 0;
        for i in 0..8 {
            if rows[i] != 0 {
                min_row = min_row.min(i as u8);
                max_row = max_row.max(i as u8);
                min_col = min_col.min(rows[i].leading_zeros() as u8);
                max_col = max_col.max(7 - rows[i].trailing_zeros() as u8);
            }
        }
        if min_row == 255 {
            Piece {
                bits: 0,
                w: 0,
                h: 0,
            }
        } else {
            Piece {
                bits: u64::from_ne_bytes(rows) >> (min_row * 8) << min_col,
                w: max_col + 1 - min_col,
                h: max_row + 1 - min_row,
            }
        }
    }

    fn print(&self) {
        let rows = &Board { bits: self.bits };
        print!("┌");
        for i in 0..self.w {
            print!("╌╌");
        }
        println!("┐");
        for i in 0..self.h {
            print!("┊");
            let row_shifted = self.bits >> (i * 8);
            for j in 0..self.w {
                if (row_shifted << j) & 0b10000000 != 0 {
                    print!("[]");
                } else {
                    print!("  ");
                }
            }
            println!("┊");
        }
        print!("└");
        for i in 0..self.w {
            print!("╌╌");
        }
        println!("┘");
    }
}

#[test]
fn test_piece_from_bytes() {
    let piece = Piece::from_bytes([
        0b01100000, //
        0b11000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000,
    ]);
    piece.print();
    println!("size: ({},{})", piece.w, piece.h);
    let piece = Piece::from_bytes([
        0b00000000, //
        0b00000000, //
        0b01100000, //
        0b11000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000,
    ]);
    piece.print();
    println!("size: ({},{})", piece.w, piece.h);
    let piece = Piece::from_bytes([
        0b00000000, //
        0b00001000, //
        0b00001000, //
        0b00001000, //
        0b00001000, //
        0b00001000, //
        0b00001000, //
        0b00000000,
    ]);
    piece.print();
    println!("size: ({},{})", piece.w, piece.h);
}
