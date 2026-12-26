use crate::{
    board::Board,
    error::FenError,
    moves::Move,
    piece::{Color, Kind, Piece},
    square::Square,
};
use std::fmt;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct CastlingRights {
    bits: u8,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Position {
    board: Board,
    active_color: Color,
    castling: CastlingRights,
    en_passant: Option<Square>,
    halfmove_clock: u8,
    fullmove_number: usize,
}

impl CastlingRights {
    const WHITE_KINGSIDE: u8 = 0b0001;
    const WHITE_QUEENSIDE: u8 = 0b0010;
    const BLACK_KINGSIDE: u8 = 0b0100;
    const BLACK_QUEENSIDE: u8 = 0b1000;

    fn add(&mut self, bit: u8) {
        self.bits |= bit
    }

    fn has(&self, bit: u8) -> bool {
        self.bits & bit != 0
    }

    fn parse(field: &str) -> Result<CastlingRights, FenError> {
        let mut castling = CastlingRights { bits: 0 };
        if field != "-" {
            if field.is_empty() {
                return Err(FenError::InvalidCastling);
            }
            for c in field.chars() {
                let bit = match c {
                    'K' => CastlingRights::WHITE_KINGSIDE,
                    'k' => CastlingRights::BLACK_KINGSIDE,
                    'Q' => CastlingRights::WHITE_QUEENSIDE,
                    'q' => CastlingRights::BLACK_QUEENSIDE,
                    _ => return Err(FenError::InvalidCastling),
                };
                castling.add(bit);
            }
        }
        Ok(castling)
    }

    fn remove(&mut self, bit: u8) {
        self.bits &= !bit
    }

    fn lost_on(sq: Square) -> u8 {
        match (sq.file(), sq.rank()) {
            (0, 0) => CastlingRights::WHITE_QUEENSIDE, // a1
            (7, 0) => CastlingRights::WHITE_KINGSIDE,  // h1
            (0, 7) => CastlingRights::BLACK_QUEENSIDE, // a8
            (7, 7) => CastlingRights::BLACK_KINGSIDE,  // h8
            (4, 0) => CastlingRights::WHITE_KINGSIDE | CastlingRights::WHITE_QUEENSIDE, // e1
            (4, 7) => CastlingRights::BLACK_KINGSIDE | CastlingRights::BLACK_QUEENSIDE, // e8
            _ => 0b0000,
        }
    }
}

impl Position {
    pub fn from_fen(fen: &str) -> Result<Position, FenError> {
        //example of fen:
        //rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1
        // | position | color | castling | en_passant | halfmove | fullmove |
        let fields: Vec<&str> = fen.split(" ").collect();

        if fields.len() != 6 {
            return Err(FenError::WrongFieldNumber {
                count: fields.len(),
            });
        }

        let board = Board::from_placement(fields[0])?;

        let active_color = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(FenError::InvalidSideToMove),
        };

        let castling = CastlingRights::parse(fields[2])?;

        let en_passant = match fields[3] {
            "-" => None,
            square => Some(Square::parse(square).ok_or(FenError::InvalidEnPassant)?),
        };

        let halfmove_clock = fields[4]
            .parse::<u8>()
            .map_err(|_| FenError::InvalidHalfmoveClock)?;
        let fullmove_number = fields[5]
            .parse::<usize>()
            .map_err(|_| FenError::InvalidFullmoveNumber)?;

        Ok(Position {
            board,
            active_color,
            castling,
            en_passant,
            halfmove_clock,
            fullmove_number,
        })
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn active_color(&self) -> Color {
        self.active_color
    }

    pub fn en_passant(&self) -> Option<Square> {
        self.en_passant
    }

    pub fn halfmove_clock(&self) -> u8 {
        self.halfmove_clock
    }

    pub fn make_move(&self, mv: Move) -> Position {
        let mut next = self.clone();

        let Some(piece) = self.board().get(mv.from) else {
            panic!("no piece on {}", mv.from);
        };

        next.board.clear(mv.from);

        let placed = match mv.promotion {
            Some(kind) => Piece {
                kind,
                color: piece.color,
            },
            None => piece,
        };
        next.board.set(mv.to, placed);

        if Some(mv.to) == next.en_passant && piece.kind == Kind::Pawn {
            next.board.clear(
                Square::new(mv.to.file(), mv.from.rank())
                    .expect("caputered pawn square is on the board"),
            );
        }

        if mv.from.rank().abs_diff(mv.to.rank()) == 2 && piece.kind == Kind::Pawn {
            next.en_passant = Square::new(mv.to.file(), (mv.from.rank() + mv.to.rank()) / 2);
        } else {
            next.en_passant = None;
        }

        next.active_color = next.active_color.opposite();

        if piece.kind == Kind::Pawn || self.board.get(mv.to).is_some() {
            next.halfmove_clock = 0
        } else {
            next.halfmove_clock += 1
        }

        if self.active_color == Color::Black {
            next.fullmove_number += 1;
        }

        next.castling.remove(CastlingRights::lost_on(mv.to));
        next.castling.remove(CastlingRights::lost_on(mv.from));

        if piece.kind == Kind::King && mv.from.file().abs_diff(mv.to.file()) == 2 {
            let rank = mv.from.rank();
            let (rook_from, rook_to) = if mv.to.file() == 2 {
                (Square::new(0, rank), Square::new(3, rank))
            } else {
                (Square::new(7, rank), Square::new(5, rank))
            };

            next.board
                .clear(rook_from.expect("Rook square is on the board"));
            next.board.set(
                rook_to.expect("Rook square is on the board"),
                Piece {
                    kind: Kind::Rook,
                    color: piece.color,
                },
            );
        }

        next
    }

    pub fn has_kingside_right(&self) -> bool {
        match self.active_color {
            Color::White => self.castling.has(CastlingRights::WHITE_KINGSIDE),
            Color::Black => self.castling.has(CastlingRights::BLACK_KINGSIDE),
        }
    }

    pub fn has_queenside_right(&self) -> bool {
        match self.active_color {
            Color::White => self.castling.has(CastlingRights::WHITE_QUEENSIDE),
            Color::Black => self.castling.has(CastlingRights::BLACK_QUEENSIDE),
        }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.board)?;
        match self.active_color {
            Color::Black => writeln!(f, "Black to move")?,
            Color::White => writeln!(f, "White to move")?,
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::piece::{Kind, Piece};

    use super::*;

    mod reading_castling_rights {
        use super::*;

        #[test]
        fn correct_white_kingside() {
            let white_kingside = CastlingRights { bits: 0b0001 };
            assert!(white_kingside.has(CastlingRights::WHITE_KINGSIDE))
        }

        #[test]
        fn correct_white_queenside() {
            let white_queenside = CastlingRights { bits: 0b0011 };
            assert!(white_queenside.has(CastlingRights::WHITE_QUEENSIDE))
        }

        #[test]
        fn correct_black_kingside() {
            let black_kingside = CastlingRights { bits: 0b0100 };
            assert!(black_kingside.has(CastlingRights::BLACK_KINGSIDE))
        }

        #[test]
        fn correct_black_queenside() {
            let black_queenside = CastlingRights { bits: 0b1000 };
            assert!(black_queenside.has(CastlingRights::BLACK_QUEENSIDE))
        }

        #[test]
        fn invalid_black_queenside() {
            let black_queenside = CastlingRights { bits: 0b1000 };
            assert!(!black_queenside.has(CastlingRights::WHITE_QUEENSIDE))
        }

        #[test]
        fn invalid_white_queenside() {
            let white_queenside = CastlingRights { bits: 0b1101 };
            assert!(!white_queenside.has(CastlingRights::WHITE_QUEENSIDE))
        }
    }

    mod adding_castling_rights {
        use super::*;

        #[test]
        fn add_first_right() {
            let mut rights = CastlingRights { bits: 0 };
            rights.add(CastlingRights::BLACK_QUEENSIDE);
            assert_eq!(rights.bits, CastlingRights::BLACK_QUEENSIDE)
        }

        #[test]
        fn add_two_rights() {
            let mut rights = CastlingRights { bits: 0 };
            rights.add(CastlingRights::BLACK_QUEENSIDE);
            rights.add(CastlingRights::WHITE_QUEENSIDE);
            assert_eq!(rights.bits, 0b1010)
        }
    }

    mod castling_rights_from_fen {
        use super::*;

        #[test]
        fn all_four_rights() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
            assert_eq!(position.unwrap().castling.bits, 0b1111)
        }

        #[test]
        fn only_kingside_rights() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w Kk - 0 1");
            assert_eq!(position.unwrap().castling.bits, 0b0101)
        }

        #[test]
        fn no_rights() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w - - 0 1");
            assert_eq!(position.unwrap().castling.bits, 0b0000)
        }

        #[test]
        fn invalid_rights() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkx - 0 1");
            assert_eq!(position, Err(FenError::InvalidCastling))
        }

        #[test]
        fn invalid_rights_with_dash() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w K- - 0 1");
            assert_eq!(position, Err(FenError::InvalidCastling))
        }

        #[test]
        fn empty_rights_without_dash() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w  - 0 1");
            assert_eq!(position, Err(FenError::InvalidCastling))
        }
    }

    mod active_color {
        use super::*;

        #[test]
        fn white_to_move() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
            assert_eq!(position.unwrap().active_color, Color::White)
        }

        #[test]
        fn black_to_move() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1");
            assert_eq!(position.unwrap().active_color, Color::Black)
        }

        #[test]
        fn invalid_side_to_move() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR f KQkq - 0 1");
            assert_eq!(position, Err(FenError::InvalidSideToMove))
        }
    }

    mod en_passant {
        use super::*;

        #[test]
        fn no_en_passant_correct() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
            assert_eq!(position.unwrap().en_passant, None)
        }

        #[test]
        fn correct_en_passant() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1");
            assert_eq!(position.unwrap().en_passant, Square::parse("e3"))
        }

        #[test]
        fn incorrect_en_passant() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq z9 0 1");
            assert_eq!(position, Err(FenError::InvalidEnPassant));
        }
    }

    mod clocks {
        use super::*;

        #[test]
        fn correct_clocks() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 1 11")
                    .unwrap();
            assert_eq!(position.halfmove_clock, 1);
            assert_eq!(position.fullmove_number, 11);
        }

        #[test]
        fn incorrect_halfmove() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - a 11");
            assert_eq!(position, Err(FenError::InvalidHalfmoveClock));
        }

        #[test]
        fn incorrect_fullmove() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 1 a");
            assert_eq!(position, Err(FenError::InvalidFullmoveNumber));
        }
    }

    #[test]
    fn invalid_field_number() {
        let position = Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR");
        assert_eq!(position, Err(FenError::WrongFieldNumber { count: 1 }))
    }

    #[test]
    fn invalid_board_in_fen() {
        let position =
            Position::from_fen("rbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        assert_eq!(position, Err(FenError::TooShortRank { rank: 0 }))
    }

    #[test]
    fn board_from_fen() {
        let position =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        assert_eq!(
            position.board().get(Square::parse("e1").unwrap()),
            Some(Piece {
                kind: Kind::King,
                color: Color::White
            }),
        );
    }

    #[test]
    fn active_color_from_fen() {
        let position =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        assert_eq!(position.active_color(), Color::White);
    }

    mod make_move {
        use super::*;

        #[test]
        fn start_postion_e2e4() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                    .unwrap();
            let from = Square::parse("e2").unwrap();
            let to = Square::parse("e4").unwrap();
            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::White,
                    kind: Kind::Pawn
                })
            );
            assert_eq!(next.active_color, Color::Black);
        }

        #[test]
        fn black_move_rook_attak_a8_a1() {
            let position = Position::from_fen("r7/8/8/8/8/8/8/RNBQKBNR b KQkq - 0 1").unwrap();
            let from = Square::parse("a8").unwrap();
            let to = Square::parse("a1").unwrap();
            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::Black,
                    kind: Kind::Rook
                })
            );
            assert_eq!(next.active_color, Color::White);
        }

        #[test]
        fn pawn_move_promotion_c7c8() {
            let position = Position::from_fen("8/2P5/8/8/8/8/8/RNBQKBNR w KQkq - 0 1").unwrap();
            let from = Square::parse("c7").unwrap();
            let to = Square::parse("c8").unwrap();
            let next = position.make_move(Move::with_promotion(from, to, Kind::Queen));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::White,
                    kind: Kind::Queen
                })
            );
            assert_eq!(next.active_color, Color::Black);
        }

        #[test]
        fn black_pawn_move_promotion_e2e1_into_bishop() {
            let position = Position::from_fen("8/8/8/8/8/8/4p3/R6R b KQkq - 0 1").unwrap();
            let from = Square::parse("e2").unwrap();
            let to = Square::parse("e1").unwrap();
            let next = position.make_move(Move::with_promotion(from, to, Kind::Bishop));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::Black,
                    kind: Kind::Bishop
                })
            );
            assert_eq!(next.active_color, Color::White);
        }
    }

    mod move_en_passant {
        use super::*;

        #[test]
        fn white_e2_e4() {
            let position = Position::from_fen("8/8/8/8/8/8/4P3/8 w KQkq - 0 1").unwrap();
            let from = Square::parse("e2").unwrap();
            let to = Square::parse("e4").unwrap();
            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::White,
                    kind: Kind::Pawn
                })
            );
            assert_eq!(next.active_color, Color::Black);
            assert_eq!(next.en_passant, Square::parse("e3"));
        }

        #[test]
        fn black_e7_e5() {
            let position = Position::from_fen("8/4p3/8/8/8/8/8/8 b KQkq - 0 1").unwrap();
            let from = Square::parse("e7").unwrap();
            let to = Square::parse("e5").unwrap();
            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::Black,
                    kind: Kind::Pawn
                })
            );
            assert_eq!(next.active_color, Color::White);
            assert_eq!(next.en_passant, Square::parse("e6"));
        }

        #[test]
        fn black_rook_e7_e5() {
            let position = Position::from_fen("8/4r3/8/8/8/8/8/8 b KQkq - 0 1").unwrap();
            let from = Square::parse("e7").unwrap();
            let to = Square::parse("e5").unwrap();
            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::Black,
                    kind: Kind::Rook
                })
            );
            assert_eq!(next.active_color, Color::White);
            assert_eq!(next.en_passant, None);
        }

        #[test]
        fn white_pawn_attack_e5d6() {
            let position = Position::from_fen("8/8/8/3pP3/8/8/8/8 w KQkq d6 0 1").unwrap();
            let from = Square::parse("e5").unwrap();
            let to = Square::parse("d6").unwrap();
            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::White,
                    kind: Kind::Pawn
                })
            );
            assert_eq!(next.board.get(from), None);
            assert_eq!(next.board.get(Square::parse("d5").unwrap()), None);
            assert_eq!(next.active_color, Color::Black);
            assert_eq!(next.en_passant, None);
        }

        #[test]
        fn white_horse_attack_e4d6() {
            let position = Position::from_fen("8/8/8/3p4/4N3/8/8/8 w KQkq d6 0 1").unwrap();
            let from = Square::parse("e4").unwrap();
            let to = Square::parse("d6").unwrap();
            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.board().get(from), None);
            assert_eq!(
                next.board().get(to),
                Some(Piece {
                    color: Color::White,
                    kind: Kind::Knight
                })
            );
            assert_eq!(
                next.board.get(Square::parse("d5").unwrap()).unwrap(),
                Piece {
                    color: Color::Black,
                    kind: Kind::Pawn
                }
            );
            assert_eq!(next.active_color, Color::Black);
            assert_eq!(next.en_passant, None);
        }
    }

    mod clocks_change_after_move {
        use super::*;

        #[test]
        fn white_rook_move() {
            let position = Position::from_fen("R7/8/8/8/8/8/8/8 w KQkq - 5 10").unwrap();
            let from = Square::parse("a8").unwrap();
            let to = Square::parse("a2").unwrap();
            let next = position.make_move(Move::new(from, to));

            assert_eq!(next.halfmove_clock, 6);
            assert_eq!(next.fullmove_number, 10);
        }

        #[test]
        fn black_rook_move() {
            let position = Position::from_fen("r7/8/8/8/8/8/8/8 b KQkq - 5 10").unwrap();
            let from = Square::parse("a8").unwrap();
            let to = Square::parse("a2").unwrap();
            let next = position.make_move(Move::new(from, to));

            assert_eq!(next.halfmove_clock, 6);
            assert_eq!(next.fullmove_number, 11);
        }

        #[test]
        fn white_pawn_move() {
            let position = Position::from_fen("8/8/8/8/8/8/P7/8 w KQkq - 5 10").unwrap();
            let from = Square::parse("a2").unwrap();
            let to = Square::parse("a3").unwrap();
            let next = position.make_move(Move::new(from, to));

            assert_eq!(next.halfmove_clock, 0);
            assert_eq!(next.fullmove_number, 10);
        }

        #[test]
        fn black_rook_attack() {
            let position = Position::from_fen("r7/8/8/8/8/8/P7/8 b KQkq - 5 10").unwrap();
            let from = Square::parse("a8").unwrap();
            let to = Square::parse("a2").unwrap();
            let next = position.make_move(Move::new(from, to));

            assert_eq!(next.halfmove_clock, 0);
            assert_eq!(next.fullmove_number, 11);
        }
    }

    mod remove_caslting_rights {
        use super::*;

        #[test]
        fn remove_black_kingside() {
            let mut castling_rights = CastlingRights { bits: 0b1111 };
            castling_rights.remove(CastlingRights::BLACK_KINGSIDE);
            assert_eq!(castling_rights.bits, 0b1011);
        }

        #[test]
        fn remove_white_kingside() {
            let mut castling_rights = CastlingRights { bits: 0b0001 };
            castling_rights.remove(CastlingRights::WHITE_KINGSIDE);
            assert_eq!(castling_rights.bits, 0b0000);
        }

        #[test]
        fn castling_delete_already_deleted() {
            let mut castling_rights = CastlingRights { bits: 0b0010 };
            castling_rights.remove(CastlingRights::WHITE_KINGSIDE);
            assert_eq!(castling_rights.bits, 0b0010);
        }
    }

    mod move_and_remove_castle_rights {
        use super::*;

        #[test]
        fn move_e1_e2() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();

            let from = Square::parse("e1").unwrap();
            let to = Square::parse("e2").unwrap();

            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.castling.bits, 0b1100);
        }

        #[test]
        fn move_a1_a2() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();

            let from = Square::parse("a1").unwrap();
            let to = Square::parse("a2").unwrap();

            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.castling.bits, 0b1101);
        }

        #[test]
        fn move_h1_h2() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();

            let from = Square::parse("h1").unwrap();
            let to = Square::parse("h2").unwrap();

            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.castling.bits, 0b1110);
        }

        #[test]
        fn move_e8e7() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();

            let from = Square::parse("e8").unwrap();
            let to = Square::parse("e7").unwrap();

            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.castling.bits, 0b0011);
        }

        #[test]
        fn move_a1_a8() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();

            let from = Square::parse("a1").unwrap();
            let to = Square::parse("a8").unwrap();

            let next = position.make_move(Move::new(from, to));
            assert_eq!(next.castling.bits, 0b0101);
        }
    }

    mod castling_move {
        use super::*;

        #[test]
        fn white_kingside() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();

            let from = Square::parse("e1").unwrap();
            let to = Square::parse("g1").unwrap();
            let from_rook = Square::parse("h1").unwrap();
            let to_rook = Square::parse("f1").unwrap();

            let next = position.make_move(Move::new(from, to));

            assert_eq!(next.board.get(from), None);
            assert_eq!(
                next.board.get(to),
                Some(Piece {
                    kind: Kind::King,
                    color: Color::White
                })
            );
            assert_eq!(next.board.get(from_rook), None);
            assert_eq!(
                next.board.get(to_rook),
                Some(Piece {
                    kind: Kind::Rook,
                    color: Color::White
                })
            );
            assert_eq!(next.castling.bits, 0b1100);
        }

        #[test]
        fn white_queenside() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();

            let from = Square::parse("e1").unwrap();
            let to = Square::parse("c1").unwrap();
            let from_rook = Square::parse("a1").unwrap();
            let to_rook = Square::parse("d1").unwrap();

            let next = position.make_move(Move::new(from, to));

            assert_eq!(next.board.get(from), None);
            assert_eq!(
                next.board.get(to),
                Some(Piece {
                    kind: Kind::King,
                    color: Color::White
                })
            );
            assert_eq!(next.board.get(from_rook), None);
            assert_eq!(
                next.board.get(to_rook),
                Some(Piece {
                    kind: Kind::Rook,
                    color: Color::White
                })
            );
            assert_eq!(next.castling.bits, 0b1100);
        }

        #[test]
        fn black_kingside() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();

            let from = Square::parse("e8").unwrap();
            let to = Square::parse("g8").unwrap();
            let from_rook = Square::parse("h8").unwrap();
            let to_rook = Square::parse("f8").unwrap();

            let next = position.make_move(Move::new(from, to));

            assert_eq!(next.board.get(from), None);
            assert_eq!(
                next.board.get(to),
                Some(Piece {
                    kind: Kind::King,
                    color: Color::Black
                })
            );
            assert_eq!(next.board.get(from_rook), None);
            assert_eq!(
                next.board.get(to_rook),
                Some(Piece {
                    kind: Kind::Rook,
                    color: Color::Black
                })
            );
            assert_eq!(next.castling.bits, 0b0011);
        }

        #[test]
        fn black_queenside() {
            let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();

            let from = Square::parse("e8").unwrap();
            let to = Square::parse("c8").unwrap();
            let from_rook = Square::parse("a8").unwrap();
            let to_rook = Square::parse("d8").unwrap();

            let next = position.make_move(Move::new(from, to));

            assert_eq!(next.board.get(from), None);
            assert_eq!(
                next.board.get(to),
                Some(Piece {
                    kind: Kind::King,
                    color: Color::Black
                })
            );
            assert_eq!(next.board.get(from_rook), None);
            assert_eq!(
                next.board.get(to_rook),
                Some(Piece {
                    kind: Kind::Rook,
                    color: Color::Black
                })
            );
            assert_eq!(next.castling.bits, 0b0011);
        }
    }
}
