use std::ops::{Index, IndexMut};

pub fn main() {
    let mut board: Board = Default::default();
    println!("Hello, world!");
}

#[derive(Clone, Copy)]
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

    fn score(&self) -> u32 {
        unsafe { self.bits }.count_zeros()
    }

    fn place_piece(&self, piece: Piece) -> PlacePieceIterator {
        PlacePieceIterator::new(*self, piece)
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

#[derive(Clone, Copy)]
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
                    print!("()");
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

struct PlacePieceIterator {
    board: Board,
    piece: Piece,
    row_shifted_piece: u64,
    blocks_in_top_row_of_piece: u8,
    end_col: u8,
    i: u8,
    j: u8,
}

impl PlacePieceIterator {
    pub fn new(board: Board, piece: Piece) -> PlacePieceIterator {
        let piece_rows = u64::to_ne_bytes(piece.bits);
        let piece_row = piece_rows[0];
        let blocks_in_top_row_of_piece = piece_rows[0].count_ones() as u8;

        for i in 0..=(8 - piece.h) {
            let board_row = board[i as _];
            if blocks_in_top_row_of_piece > board_row.count_zeros() as u8 {
                continue;
            }
            let start_col =
                (board_row.leading_ones() as i32 - piece_row.leading_zeros() as i32).max(0);
            let end_col = (piece_row.trailing_zeros() as i32 - board_row.trailing_ones() as i32)
                .min(8 - piece.w as i32);
            let row_shifted_piece = piece.bits << (i * 8);
            if start_col <= end_col {
                let j = start_col as u8;
                return PlacePieceIterator {
                    board,
                    piece,
                    blocks_in_top_row_of_piece,
                    row_shifted_piece,
                    end_col: end_col as u8,
                    i,
                    j,
                };
            }
        }

        return PlacePieceIterator {
            board,
            piece,
            blocks_in_top_row_of_piece,
            row_shifted_piece: 0,
            end_col: 0,
            i: 8,
            j: 8,
        };
    }
}

impl Iterator for PlacePieceIterator {
    type Item = (Board, PlacedPiece);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            loop {
                if self.j > self.end_col {
                    break; // Advance row
                }
                // Lock in placed bits
                let placed_piece_bits = self.row_shifted_piece >> self.j;
                let x = self.j;
                let y = self.i;
                // Advance column
                self.j += 1;
                // Try to place pice on the board
                if (unsafe { self.board.bits } & placed_piece_bits) == 0 {
                    // println!("Placing piece at ({},{})", self.j - 1, self.i);
                    let mut new_board = Board {
                        bits: unsafe { self.board.bits } | placed_piece_bits,
                    };
                    new_board.blast();
                    let placed_piece = PlacedPiece {
                        piece: self.piece,
                        x,
                        y,
                    };
                    return Some((new_board, placed_piece));
                }
            }
            // Advance row
            let mut board_row;
            loop {
                if self.i >= (8 - self.piece.h) {
                    return None;
                }
                self.i += 1;
                board_row = self.board[self.i as _];
                if self.blocks_in_top_row_of_piece <= board_row.count_zeros() as u8 {
                    let piece_top_row = self.piece.bits.to_ne_bytes()[0];
                    let start_col = (board_row.leading_ones() as i32
                        - piece_top_row.leading_zeros() as i32)
                        .max(0);
                    let end_col = (piece_top_row.trailing_zeros() as i32
                        - board_row.trailing_ones() as i32)
                        .min(8 - self.piece.w as i32);
                    if start_col <= end_col {
                        // Continue on this row
                        self.j = start_col as u8;
                        self.end_col = end_col as u8;
                        self.row_shifted_piece = self.piece.bits << (self.i * 8);
                        break;
                    }
                }
            }
        }
    }
}

#[test]
fn test_place_piece_iterator() {
    let board = Board::from_bytes([
        0b00111111, //
        0b00111111, //
        0b11000000, //
        0b11000000, //
        0b11000000, //
        0b11000011, //
        0b11000011, //
        0b11001111,
    ]);
    board.print();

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

    for (board, placed_piece) in board.place_piece(piece) {
        placed_piece.print();
        board.print();
    }
}

#[derive(Clone, Copy)]
pub struct PlacedPiece {
    pub piece: Piece,
    pub x: u8,
    pub y: u8,
}

impl PlacedPiece {
    fn print(&self) {
        let row_shifted_piece = self.piece.bits << (self.y * 8);
        let placed_piece_bits = row_shifted_piece >> self.x;
        println!("┌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┐");
        for i in 0..8 {
            print!("┊");
            let row = placed_piece_bits.to_ne_bytes()[i];
            for j in 0..8 {
                if (row << j) & 0b10000000 != 0 {
                    print!("()");
                } else {
                    print!("  ");
                }
            }
            println!("┊");
        }
        println!("└╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┘");
    }
}

pub struct Solution {
    pub board: Board,
    pub piece1: PlacedPiece,
    pub piece2: PlacedPiece,
    pub piece3: PlacedPiece,
    pub score: u32,
}

pub fn solve_triplet(
    board: Board,
    piece1: Piece,
    piece2: Piece,
    piece3: Piece,
) -> Option<Solution> {
    // Pick a solution with least number of blocks left
    let mut best_solution: Option<Solution> = None;
    // Try all combinations of placing pieces
    for (piece1, piece2, piece3) in [
        (piece1, piece2, piece3),
        (piece1, piece3, piece2),
        (piece2, piece1, piece3),
        (piece2, piece3, piece1),
        (piece3, piece1, piece2),
        (piece3, piece2, piece1),
    ] {
        if let Some(solution) = solve_ordered_triplet(board, piece1, piece2, piece3) {
            if let Some((prev_best_solution)) = &best_solution {
                if solution.board.score() > prev_best_solution.board.score() {
                    best_solution = Some(solution);
                }
            } else {
                best_solution = Some(solution);
            }
        }
    }
    best_solution
}

pub fn solve_ordered_triplet(
    board: Board,
    piece1: Piece,
    piece2: Piece,
    piece3: Piece,
) -> Option<Solution> {
    let mut best_solution: Option<Solution> = None;
    for (board1, piece1) in board.place_piece(piece1) {
        for (board2, piece2) in board1.place_piece(piece2) {
            for (board3, piece3) in board2.place_piece(piece3) {
                if let Some((prev_best_solution)) = &best_solution {
                    if board3.score() > prev_best_solution.score {
                        best_solution = Some(Solution {
                            board: board3,
                            piece1,
                            piece2,
                            piece3,
                            score: board3.score(),
                        });
                    }
                } else {
                    best_solution = Some(Solution {
                        board: board3,
                        piece1,
                        piece2,
                        piece3,
                        score: board3.score(),
                    });
                }
            }
        }
    }
    best_solution
}

#[test]
fn test_solve() {
    let board = Board::from_bytes([
        0b00111110, //
        0b00011110, //
        0b11111110, //
        0b11111110, //
        0b11111110, //
        0b11111010, //
        0b10001000, //
        0b10000000,
    ]);
    board.print();

    let piece1 = Piece::from_bytes([
        0b11000000, //
        0b11000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000,
    ]);
    piece1.print();
    let piece2 = Piece::from_bytes([
        0b11110000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000,
    ]);
    piece2.print();
    let piece3 = Piece::from_bytes([
        0b11100000, //
        0b11100000, //
        0b11100000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000, //
        0b00000000,
    ]);
    piece3.print();

    let solution = solve_triplet(board, piece1, piece2, piece3);
    if let Some(solution) = solution {
        println!("Found solution:");
        solution.piece1.print();
        solution.piece2.print();
        solution.piece3.print();
        solution.board.print();
    } else {
        println!("No solution found.");
    }
}
