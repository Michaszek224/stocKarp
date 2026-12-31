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

use crate::{
    movegen::{GameStatus, game_status},
    position::Position,
    search::best_move,
};

fn main() {
    let start_fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let mut position = Position::from_fen(start_fen).expect("Position should be valid");

    for _ in 0..200 {
        if game_status(&position) != GameStatus::Ongoing {
            break;
        }

        let mv = best_move(&position, 3).expect("ongoing game has a legal move");
        position = position.make_move(mv);
        print!("{mv} ");
    }
    println!();

    println!("{}", position);
    println!("{:?}", game_status(&position));
}
