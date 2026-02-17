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
    fn from_array(rows: [u8; 8]) -> Self {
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
    let mut board = Board::from_array([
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

pub struct PieceInfo {
    pub x: u8,
    pub y: u8,
    pub w: u8,
    pub h: u8,
}

pub fn analyze_piece(piece: &[u8; 8]) -> PieceInfo {
    let mut min_row = 255;
    let mut max_row = 0;
    let mut min_col = 255;
    let mut max_col = 0;
    for i in 0..8 {
        if piece[i] != 0 {
            min_row = min_row.min(i as u8);
            max_row = max_row.max(i as u8);
            min_col = min_col.min(piece[i].leading_zeros() as u8);
            max_col = max_col.max(7 - piece[i].trailing_zeros() as u8);
        }
    }
    if min_row == 255 {
        PieceInfo {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        }
    } else {
        PieceInfo {
            x: min_col,
            y: min_row,
            w: max_col + 1 - min_col,
            h: max_row + 1 - min_row,
        }
    }
}

#[test]
fn test_analyze_piece() {
    let piece = [
        0b01100000, //
        0b11000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000,
    ];
    Board::from_array(piece).print();
    let info = analyze_piece(&piece);
    println!("pos: ({},{}) size: ({},{})", info.x, info.y, info.w, info.h);
    let piece = [
        0b00000000, //
        0b00000000, //
        0b01100000, //
        0b11000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000,
    ];
    Board::from_array(piece).print();
    let info = analyze_piece(&piece);
    println!("pos: ({},{}) size: ({},{})", info.x, info.y, info.w, info.h);
    let piece = [
        0b00000000, //
        0b00001000, //
        0b00001000, //
        0b00001000, //
        0b00001000, //
        0b00001000, //
        0b00001000, //
        0b00000000,
    ];
    Board::from_array(piece).print();
    let info = analyze_piece(&piece);
    println!("pos: ({},{}) size: ({},{})", info.x, info.y, info.w, info.h);
}
