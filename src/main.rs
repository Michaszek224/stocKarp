mod board;
mod error;
mod eval;
mod movegen;
mod moves;
mod perft;
mod piece;
mod position;
mod search;
mod square;

use crate::{movegen::legal_moves, position::Position};

fn main() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let fen_board = Position::from_fen(fen).expect("Invalid FEN");

    println!("{fen_board}");

    println!("Moves:");
    let moves = legal_moves(&fen_board);

    for mv in moves {
        println!("{mv}");
    }
}
