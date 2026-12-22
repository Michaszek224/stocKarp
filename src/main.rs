mod board;
mod error;
mod movegen;
mod moves;
mod piece;
mod position;
mod square;

use crate::position::Position;

fn main() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let fen_board = Position::from_fen(fen).expect("Invalid FEN");

    print!("{fen_board}");
}
