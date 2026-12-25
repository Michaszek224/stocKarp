use std::fmt;

use crate::error::FenError;
use crate::piece::{Color, Kind, Piece};
use crate::square::Square;

///rank -> index of FEN segment (0 = first segment = 8th rank)
///file 0 = a. rank 0 = first row (whites)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    squares: [Option<Piece>; 64],
}

impl Board {
    pub fn new() -> Self {
        Self {
            squares: [None; 64],
        }
    }

    pub fn from_placement(placement: &str) -> Result<Board, FenError> {
        let mut our_board = Board::new();
        let ranks: Vec<&str> = placement.split('/').collect();
        if ranks.len() != 8 {
            return Err(FenError::WrongRankNumber { count: ranks.len() });
        }
        for (i, rank_str) in ranks.iter().enumerate() {
            let rank = 7 - i;
            let mut file = 0;
            for c in rank_str.chars() {
                match c.to_digit(10) {
                    Some(number @ 1..=8) => file += number as usize,
                    Some(_) => return Err(FenError::InvalidChar { c, rank: i }),
                    None => match Piece::from_char(c) {
                        Some(piece) => {
                            let sq = Square::new(file as u8, rank as u8)
                                .ok_or(FenError::TooLongRank { rank: i })?;
                            our_board.set(sq, piece);
                            file += 1;
                        }
                        None => return Err(FenError::InvalidChar { c, rank: i }),
                    },
                }
            }
            if file > 8 {
                return Err(FenError::TooLongRank { rank: i });
            } else if file < 8 {
                return Err(FenError::TooShortRank { rank: i });
            }
        }

        Ok(our_board)
    }

    pub fn set(&mut self, sq: Square, piece: Piece) {
        let position = sq.index();
        self.squares[position] = Some(piece);
    }

    pub fn get(&self, sq: Square) -> Option<Piece> {
        let position = sq.index();
        self.squares[position]
    }

    pub fn clear(&mut self, sq: Square) {
        let position = sq.index();
        self.squares[position] = None;
    }

    pub fn find_king(&self, color: Color) -> Option<Square> {
        for rank in (0..8).rev() {
            for file in 0..8 {
                let sq = Square::new(file, rank).expect("Invalid square");
                if self.get(sq)
                    == Some(Piece {
                        kind: Kind::King,
                        color,
                    })
                {
                    return Some(sq);
                }
            }
        }
        None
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

    fn piece(c: char) -> Piece {
        Piece::from_char(c).unwrap()
    }

    #[test]
    fn display_test() {
        let mut test_board = Board::new();
        test_board.set(Square::parse("e1").unwrap(), piece('K'));
        test_board.set(Square::parse("e8").unwrap(), piece('k'));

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

    mod fen {
        use super::*;

        #[test]
        fn correct_direction() {
            let fen_board = Board::from_placement("8/8/8/8/8/8/8/K7").unwrap();

            assert_eq!(
                fen_board.get(Square::parse("a1").unwrap()),
                Some(piece('K'))
            );
        }

        #[test]
        fn correct_column() {
            let fen_board = Board::from_placement("8/8/8/8/8/8/8/7K").unwrap();

            assert_eq!(
                fen_board.get(Square::parse("h1").unwrap()),
                Some(piece('K'))
            );
        }

        #[test]
        fn correct_spacing_pieces() {
            let fen_board = Board::from_placement("8/8/8/8/8/8/8/3K4").unwrap();

            assert_eq!(
                fen_board.get(Square::parse("d1").unwrap()),
                Some(piece('K'))
            );
        }

        #[test]
        fn correct_two_kings() {
            let fen_board = Board::from_placement("4k3/8/8/8/8/8/8/4K3").unwrap();

            assert_eq!(
                fen_board.get(Square::parse("e1").unwrap()),
                Some(piece('K'))
            );
            assert_eq!(
                fen_board.get(Square::parse("e8").unwrap()),
                Some(piece('k'))
            );
        }

        #[test]
        fn correct_start_position() {
            let fen_board =
                Board::from_placement("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR").unwrap();

            assert_eq!(
                fen_board.to_string(),
                "rnbqkbnr\n\
                pppppppp\n\
                ........\n\
                ........\n\
                ........\n\
                ........\n\
                PPPPPPPP\n\
                RNBQKBNR\n"
            );
        }

        #[test]
        fn too_small_rank_count() {
            assert_eq!(
                Board::from_placement("8/8/8/8/8/8/8"),
                Err(FenError::WrongRankNumber { count: 7 })
            );
        }

        #[test]
        fn too_big_rank_count() {
            assert_eq!(
                Board::from_placement("8/8/8/8/8/8/8/8/8"),
                Err(FenError::WrongRankNumber { count: 9 })
            );
        }

        #[test]
        fn short_rank() {
            assert_eq!(
                Board::from_placement("7/8/8/8/8/8/8/8"),
                Err(FenError::TooShortRank { rank: 0 })
            );
        }

        #[test]
        fn long_rank_char() {
            assert_eq!(
                Board::from_placement("ppppppppp/8/8/8/8/8/8/8"),
                Err(FenError::TooLongRank { rank: 0 })
            );
        }

        #[test]
        fn long_rank_number() {
            assert_eq!(
                Board::from_placement("p8/8/8/8/8/8/8/8"),
                Err(FenError::TooLongRank { rank: 0 })
            );
        }

        #[test]
        fn invalid_char() {
            assert_eq!(
                Board::from_placement("rnbqxbnr/8/8/8/8/8/8/8"),
                Err(FenError::InvalidChar { c: 'x', rank: 0 })
            );
        }

        #[test]
        fn number_9_in_rank() {
            assert_eq!(
                Board::from_placement("9/8/8/8/8/8/8/8"),
                Err(FenError::InvalidChar { c: '9', rank: 0 })
            );
        }

        #[test]
        fn number_0_in_rank() {
            assert_eq!(
                Board::from_placement("08/8/8/8/8/8/8/8"),
                Err(FenError::InvalidChar { c: '0', rank: 0 })
            );
        }
    }

    #[test]
    fn delete_piece() {
        let mut board = Board::new();
        let sq = Square::parse("a1").unwrap();
        board.set(sq, Piece::from_char('R').unwrap());
        assert_eq!(board.get(sq), Piece::from_char('R'));
        board.clear(sq);
        assert_eq!(board.get(sq), None);
    }

    mod find_king {
        use super::*;

        #[test]
        fn white_king_a4() {
            let mut board = Board::new();
            board.set(
                Square::parse("a4").unwrap(),
                Piece {
                    kind: Kind::King,
                    color: Color::White,
                },
            );
            assert_eq!(board.find_king(Color::White), Square::parse("a4"));
        }

        #[test]
        fn black_king_e7() {
            let mut board = Board::new();
            board.set(
                Square::parse("e7").unwrap(),
                Piece {
                    kind: Kind::King,
                    color: Color::Black,
                },
            );
            assert_eq!(board.find_king(Color::Black), Square::parse("e7"));
        }

        #[test]
        fn black_king_e7_and_white_a4() {
            let mut board = Board::new();
            board.set(
                Square::parse("e7").unwrap(),
                Piece {
                    kind: Kind::King,
                    color: Color::Black,
                },
            );
            board.set(
                Square::parse("a4").unwrap(),
                Piece {
                    kind: Kind::King,
                    color: Color::White,
                },
            );
            assert_eq!(board.find_king(Color::Black), Square::parse("e7"));
            assert_eq!(board.find_king(Color::White), Square::parse("a4"));
        }
    }
}
