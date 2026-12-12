mod board;
mod piece;
mod square;

use board::Board;
use piece::{Color, Kind, Piece};

fn main() {
    let mut our_board = Board::new();
    our_board.set_at(
        "e1",
        Piece {
            kind: Kind::King,
            color: Color::White,
        },
    );
    our_board.set_at(
        "e8",
        Piece {
            kind: Kind::King,
            color: Color::Black,
        },
    );

    print!("{our_board}");
}
