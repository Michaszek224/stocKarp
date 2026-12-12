mod board;
mod piece;
mod square;

use board::Board;
use piece::{Color, Kind, Piece};
use square::Square;

fn main() {
    let mut our_board = Board::new();

    let white_king = Square::new(4, 0).expect("invalid square");
    let black_king = Square::new(4, 7).expect("invalid square");

    our_board.set(
        white_king,
        Piece {
            kind: Kind::King,
            color: Color::White,
        },
    );
    our_board.set(
        black_king,
        Piece {
            kind: Kind::King,
            color: Color::Black,
        },
    );

    print!("{our_board}");
}
