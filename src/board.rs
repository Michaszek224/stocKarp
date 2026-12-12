use std::fmt;

use crate::piece::Piece;
use crate::square::Square;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    squares: [Option<Piece>; 64],
}

impl Board {
    //file -> column a-h
    //rank -> row 1-8

    pub fn new() -> Self {
        Self {
            squares: [None; 64],
        }
    }

    pub fn set(&mut self, sq: Square, piece: Piece) {
        let position = sq.index();
        self.squares[position] = Some(piece);
    }

    pub fn get(&self, sq: Square) -> Option<Piece> {
        let position = sq.index();
        self.squares[position]
    }

    pub fn get_at(&self, square: &str) -> Option<Piece> {
        let sq = Square::parse(square)?;
        self.get(sq)
    }

    pub fn set_at(&mut self, square: &str, piece: Piece) {
        let sq = Square::parse(square).expect("invalid square");
        self.set(sq, piece);
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for rank in (0..8).rev() {
            for file in 0..8 {
                let sq = Square::new(file, rank).expect("Invalid square position");
                let letter = match self.get(sq) {
                    Some(value) => value.to_char(),
                    None => '.',
                };

                write!(f, "{letter}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piece::{Color, Kind};

    #[test]
    fn display_test() {
        let mut test_board = Board::new();
        test_board.set_at(
            "e1",
            Piece {
                kind: Kind::King,
                color: Color::White,
            },
        );
        test_board.set_at(
            "e8",
            Piece {
                kind: Kind::King,
                color: Color::Black,
            },
        );

        assert_eq!(
            test_board.to_string(),
            "....k...\n\
            ........\n\
            ........\n\
            ........\n\
            ........\n\
            ........\n\
            ........\n\
            ....K...\n"
        );
    }
}
