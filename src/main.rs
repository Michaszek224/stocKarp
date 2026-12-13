mod board;
mod piece;
mod square;

use board::Board;

fn main() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
    let fen_board = Board::from_fen(fen).expect("Invalid fen");

    print!("{fen_board}");
}
