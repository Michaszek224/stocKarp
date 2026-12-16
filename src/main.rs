mod board;
mod error;
mod piece;
mod position;
mod square;

use board::Board;

fn main() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
    let fen_board = Board::from_placement(fen).expect("Invalid fen");

    print!("{fen_board}");
}
