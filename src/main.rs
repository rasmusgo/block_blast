pub fn main() {
    let mut board: [u8; 8] = [0; 8];
    println!("Hello, world!");
}

pub fn blast(board: &mut [u8; 8]) {
    let mut cols_to_blast = board[0];
    for i in 1..8 {
        cols_to_blast &= board[i];
    }
    for i in 0..8 {
        if board[i] == 255 {
            board[i] = 0;
        }
        board[i] &= !cols_to_blast;
    }
}

fn print_board(board: &[u8; 8]) {
    println!("┌────────────────┐");
    for i in 0..8 {
        print!("│");
        for j in 0..8 {
            if (board[i] << j) & 0b10000000 != 0 {
                print!("[]");
            } else {
                print!("  ");
            }
        }
        println!("│");
    }
    println!("└────────────────┚");
}

#[test]
fn test_blast() {
    let mut board = [
        0b11111111, //
        0b11111111, //
        0b11000000, //
        0b11000000, //
        0b11000000, //
        0b11000011, //
        0b11000011, //
        0b11001111,
    ];
    print_board(&board);
    blast(&mut board);
    print_board(&board);
}
