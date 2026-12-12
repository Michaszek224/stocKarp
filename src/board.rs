use std::fmt;

use crate::piece::Piece;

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

    pub fn set(&mut self, file: usize, rank: usize, piece: Piece) {
        let position = Self::index(file, rank);
        self.squares[position] = Some(piece);
    }

    pub fn get(&self, file: usize, rank: usize) -> Option<Piece> {
        let position = Self::index(file, rank);
        self.squares[position]
    }

    fn index(file: usize, rank: usize) -> usize {
        rank * 8 + file
    }

    fn parse_square(square: &str) -> Option<(usize, usize)> {
        match square.as_bytes() {
            &[file @ b'a'..=b'h', rank @ b'1'..=b'8'] => {
                let file = (file - b'a') as usize;
                let rank = (rank - b'1') as usize;
                Some((file, rank))
            }
            _ => None,
        }
    }

    pub fn get_at(&self, square: &str) -> Option<Piece> {
        let (file, rank) = Self::parse_square(square)?;
        self.get(file, rank)
    }

    pub fn set_at(&mut self, square: &str, piece: Piece) {
        let (file, rank) = Self::parse_square(square).expect("invalid square");
        self.set(file, rank, piece);
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for rank in (0..8).rev() {
            for file in 0..8 {
                let letter = match self.get(file, rank) {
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
    fn parse_valid_squares() {
        assert_eq!(Board::parse_square("a1"), Some((0, 0)));
        assert_eq!(Board::parse_square("h8"), Some((7, 7)));
        assert_eq!(Board::parse_square("e4"), Some((4, 3)));
    }

    #[test]
    fn parse_invalid_squares() {
        assert_eq!(Board::parse_square("z9"), None);
        assert_eq!(Board::parse_square("e"), None);
        assert_eq!(Board::parse_square("e10"), None);
        assert_eq!(Board::parse_square(""), None);
    }

    #[test]
    fn display_test() {
        let mut test_board = Board::new();
        test_board.set_at(
            "e1",
            Piece {
                kind: crate::piece::Kind::King,
                color: crate::piece::Color::White,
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
