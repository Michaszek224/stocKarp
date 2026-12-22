use crate::{moves::Move, position::Position, square::Square};

const KNIGHT_OFFSETS: [(i8, i8); 8] = [
    (1, 2),
    (-1, 2),
    (1, -2),
    (-1, -2),
    (2, 1),
    (-2, 1),
    (2, -1),
    (-2, -1),
];

pub fn knight_moves(position: &Position, from: Square) -> Vec<Move> {
    let mut results = Vec::new();

    for (file_delta, rank_delta) in KNIGHT_OFFSETS {
        let Some(to) = from.offset(file_delta, rank_delta) else {
            continue;
        };

        if let Some(piece) = position.board().get(to)
            && position.active_color() == piece.color
        {
            continue;
        }

        let our_move = Move {
            from,
            to,
            promotion: None,
        };
        results.push(our_move);
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    mod knight_moves {
        use super::*;

        fn assert_knight_moves(fen: &str, from: &str, expected_moves: &[&str]) {
            let position = Position::from_fen(fen).unwrap();
            let s = Square::parse(from).unwrap();
            let moves = knight_moves(&position, s);

            assert_eq!(expected_moves.len(), moves.len(), "got: {moves:?}");
            for mv in expected_moves {
                let mv = Move::parse(mv).unwrap();
                assert!(moves.contains(&mv), "missing move: {mv}");
            }
        }

        #[test]
        fn knight_in_corner_a1() {
            assert_knight_moves("8/8/8/8/8/8/8/N7 w - - 0 1", "a1", &["a1b3", "a1c2"]);
        }

        #[test]
        fn knight_in_corner_a1_with_ally() {
            assert_knight_moves("8/8/8/8/8/1R6/8/N7 w - - 0 1", "a1", &["a1c2"]);
        }

        #[test]
        fn knight_in_corner_a1_enemy() {
            assert_knight_moves("8/8/8/8/8/1r6/8/N7 w - - 0 1", "a1", &["a1c2", "a1b3"]);
        }

        #[test]
        fn black_knight_in_corner_ally() {
            assert_knight_moves("8/8/8/8/8/1r6/8/n7 b - - 0 1", "a1", &["a1c2"]);
        }

        #[test]
        fn knight_in_center_all_moves() {
            assert_knight_moves(
                "8/8/8/8/3N4/8/8/8 w - - 0 1",
                "d4",
                &[
                    "d4c6", "d4e6", "d4f5", "d4f3", "d4e2", "d4c2", "d4b3", "d4b5",
                ],
            );
        }

        #[test]
        fn knight_h4() {
            assert_knight_moves(
                "8/8/8/8/7N/8/8/8 w - - 0 1",
                "h4",
                &["h4g6", "h4f5", "h4f3", "h4g2"],
            );
        }
    }
}
