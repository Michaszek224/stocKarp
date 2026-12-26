use crate::{piece::Kind, position::Position, square::Square};

fn piece_value(kind: Kind) -> i32 {
    match kind {
        Kind::Pawn => 100,
        Kind::Knight => 320,
        Kind::Bishop => 330,
        Kind::Rook => 500,
        Kind::Queen => 900,
        Kind::King => 0,
    }
}

pub fn evaluate(position: &Position) -> i32 {
    let mut score = 0;

    for file in 0..8 {
        for rank in (0..8).rev() {
            let sq = Square::new(file, rank).expect("Square should exist");
            let Some(piece) = position.board().get(sq) else {
                continue;
            };

            let value = piece_value(piece.kind);

            if piece.color == position.active_color() {
                score += value;
            } else {
                score -= value;
            }
        }
    }

    score
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_position() {
        let position =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        assert_eq!(evaluate(&position), 0);
    }

    #[test]
    fn start_position_without_queen_white() {
        let position =
            Position::from_fen("rnb1kbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        assert_eq!(evaluate(&position), 900);
    }

    #[test]
    fn start_position_without_queen_black() {
        let position =
            Position::from_fen("rnb1kbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1").unwrap();
        assert_eq!(evaluate(&position), -900);
    }
}
