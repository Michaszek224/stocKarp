mod board;
mod error;
mod movegen;
mod moves;
mod piece;
mod position;
mod square;

use crate::{movegen::pseudo_legal_moves, position::Position};

fn main() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let fen_board = Position::from_fen(fen).expect("Invalid FEN");

    println!("{fen_board}");

    println!("Moves:");
    let moves = pseudo_legal_moves(&fen_board);

    for mv in moves {
        println!("{mv}");
    }
}
