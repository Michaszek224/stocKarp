use crate::{
    board::Board,
    moves::Move,
    piece::{Color, Kind, Piece},
    position::Position,
    square::Square,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameStatus {
    Ongoing,
    Checkmate,
    Stalemate,
    FiftyMoves,
    InsufficientMaterial,
}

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

const KING_OFFSETS: [(i8, i8); 8] = [
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
];

const ROOK_DIRECTIONS: [(i8, i8); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

const BISHOP_DIRECTIONS: [(i8, i8); 4] = [(-1, 1), (1, 1), (1, -1), (-1, -1)];

const QUEEN_DIRECTIONS: [(i8, i8); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (-1, 1),
    (1, 1),
    (1, -1),
    (-1, -1),
];

const PROMOTION_KINDS: [Kind; 4] = [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight];

fn step_moves(position: &Position, from: Square, offsets: &[(i8, i8)]) -> Vec<Move> {
    let mut results = Vec::new();

    for &(file_delta, rank_delta) in offsets {
        let Some(to) = from.offset(file_delta, rank_delta) else {
            continue;
        };

        if let Some(piece) = position.board().get(to)
            && position.active_color() == piece.color
        {
            continue;
        }

        results.push(Move::new(from, to));
    }
    results
}

fn slide_moves(position: &Position, from: Square, directions: &[(i8, i8)]) -> Vec<Move> {
    let mut results = Vec::new();

    for &(file_delta, rank_delta) in directions {
        let mut current = from;

        while let Some(to) = current.offset(file_delta, rank_delta) {
            match position.board().get(to) {
                None => {
                    results.push(Move::new(from, to));
                    current = to;
                }

                Some(piece) if piece.color == position.active_color() => break,
                Some(_) => {
                    results.push(Move::new(from, to));
                    break;
                }
            }
        }
    }
    results
}

fn knight_moves(position: &Position, from: Square) -> Vec<Move> {
    step_moves(position, from, &KNIGHT_OFFSETS)
}

fn king_moves(position: &Position, from: Square) -> Vec<Move> {
    step_moves(position, from, &KING_OFFSETS)
}

fn rook_moves(position: &Position, from: Square) -> Vec<Move> {
    slide_moves(position, from, &ROOK_DIRECTIONS)
}

fn bishop_moves(position: &Position, from: Square) -> Vec<Move> {
    slide_moves(position, from, &BISHOP_DIRECTIONS)
}

fn queen_moves(position: &Position, from: Square) -> Vec<Move> {
    slide_moves(position, from, &QUEEN_DIRECTIONS)
}

fn push_pawn_move(results: &mut Vec<Move>, from: Square, to: Square) {
    if to.rank() == 0 || to.rank() == 7 {
        for kind in PROMOTION_KINDS {
            results.push(Move::with_promotion(from, to, kind));
        }
    } else {
        results.push(Move::new(from, to));
    }
}

fn pawn_moves(position: &Position, from: Square) -> Vec<Move> {
    let mut results = Vec::new();

    let (direction, start_rank) = match position.active_color() {
        Color::White => (1, 1),
        Color::Black => (-1, 6),
    };
    let mut moves = vec![direction];

    if from.rank() == start_rank {
        moves.push(direction * 2);
    }

    for rank_delta in moves {
        let Some(to) = from.offset(0, rank_delta) else {
            continue;
        };

        if position.board().get(to).is_some() {
            break;
        }
        push_pawn_move(&mut results, from, to);
    }

    for file_delta in [-1, 1] {
        let Some(to) = from.offset(file_delta, direction) else {
            continue;
        };

        if let Some(piece) = position.board().get(to)
            && piece.color != position.active_color()
        {
            push_pawn_move(&mut results, from, to);
        } else if position.en_passant() == Some(to) {
            push_pawn_move(&mut results, from, to);
        }
    }

    results
}

fn castling_moves(position: &Position, from: Square) -> Vec<Move> {
    let mut results = Vec::new();
    let rank = from.rank();
    let enemy_color = position.active_color().opposite();

    let b_square = Square::new(1, rank).expect("Square should exist");
    let c_square = Square::new(2, rank).expect("Square should exist");
    let d_square = Square::new(3, rank).expect("Square should exist");
    let e_square = Square::new(4, rank).expect("Square should exist");
    let f_square = Square::new(5, rank).expect("Square should exist");
    let g_square = Square::new(6, rank).expect("Square should exist");

    let kingside_castling_rights = position.has_kingside_right();
    let kingside_squares_between_are_empty =
        position.board().get(f_square).is_none() && position.board().get(g_square).is_none();

    if kingside_castling_rights
        && kingside_squares_between_are_empty
        && !is_attacked(position.board(), e_square, enemy_color)
        && !is_attacked(position.board(), f_square, enemy_color)
    {
        results.push(Move::new(from, g_square));
    }

    let queenside_castling_rights = position.has_queenside_right();
    let queenside_squares_between_are_empty = position.board().get(b_square).is_none()
        && position.board().get(c_square).is_none()
        && position.board().get(d_square).is_none();

    if queenside_castling_rights
        && queenside_squares_between_are_empty
        && !is_attacked(position.board(), d_square, enemy_color)
        && !is_attacked(position.board(), e_square, enemy_color)
    {
        results.push(Move::new(from, c_square));
    }

    results
}

fn pseudo_legal_moves(position: &Position) -> Vec<Move> {
    let mut results = Vec::new();
    for rank in (0..8).rev() {
        for file in 0..8 {
            let from = Square::new(file, rank).expect("Invalid square position");

            let Some(piece) = position.board().get(from) else {
                continue;
            };

            if piece.color != position.active_color() {
                continue;
            }

            match piece.kind {
                Kind::King => {
                    results.extend(king_moves(position, from));
                    results.extend(castling_moves(position, from));
                }
                Kind::Queen => results.extend(queen_moves(position, from)),
                Kind::Rook => results.extend(rook_moves(position, from)),
                Kind::Knight => results.extend(knight_moves(position, from)),
                Kind::Pawn => results.extend(pawn_moves(position, from)),
                Kind::Bishop => results.extend(bishop_moves(position, from)),
            }
        }
    }
    results
}

fn is_attacked_offsets(
    offsets: &[(i8, i8)],
    kind: Kind,
    sq: Square,
    board: &Board,
    by: Color,
) -> bool {
    for &(file_delta, rank_delta) in offsets {
        let Some(from) = sq.offset(file_delta, rank_delta) else {
            continue;
        };
        let check_sq = board.get(from);
        let piece = Piece { kind, color: by };
        if check_sq == Some(piece) {
            return true;
        }
    }
    false
}

fn is_attacked_lines(
    offsets: &[(i8, i8)],
    kind: Kind,
    sq: Square,
    board: &Board,
    by: Color,
) -> bool {
    for &(file_delta, rank_delta) in offsets {
        let mut current = sq;

        while let Some(to) = current.offset(file_delta, rank_delta) {
            match board.get(to) {
                Some(piece)
                    if piece.color == by && (piece.kind == kind || piece.kind == Kind::Queen) =>
                {
                    return true;
                }
                None => {
                    current = to;
                }
                Some(_) => break,
            }
        }
    }
    false
}

pub fn is_attacked(board: &Board, sq: Square, by: Color) -> bool {
    let pawn_offsets = match by {
        Color::White => [(-1, -1), (1, -1)],
        Color::Black => [(-1, 1), (1, 1)],
    };
    is_attacked_offsets(&KNIGHT_OFFSETS, Kind::Knight, sq, board, by)
        || is_attacked_offsets(&KING_OFFSETS, Kind::King, sq, board, by)
        || is_attacked_offsets(&pawn_offsets, Kind::Pawn, sq, board, by)
        || is_attacked_lines(&BISHOP_DIRECTIONS, Kind::Bishop, sq, board, by)
        || is_attacked_lines(&ROOK_DIRECTIONS, Kind::Rook, sq, board, by)
}

pub fn legal_moves(position: &Position) -> Vec<Move> {
    let mut results = Vec::new();
    for mv in pseudo_legal_moves(position) {
        let next = position.make_move(mv);
        let king_sq = next
            .board()
            .find_king(position.active_color())
            .expect("No king on board");
        if !is_attacked(next.board(), king_sq, next.active_color()) {
            results.push(mv);
        }
    }
    results
}

fn is_insufficient_material(board: &Board) -> bool {
    let mut pieces = 0;
    for file in 0..8 {
        for rank in (0..8).rev() {
            let Some(piece) = board.get(Square::new(file, rank).expect("Square should exist"))
            else {
                continue;
            };
            match piece.kind {
                Kind::Queen | Kind::Rook | Kind::Pawn => return false,
                Kind::King => continue,
                Kind::Bishop | Kind::Knight => pieces += 1,
            }
        }
    }

    pieces <= 1
}

pub fn game_status(position: &Position) -> GameStatus {
    if legal_moves(position).is_empty() {
        let king_sq = position
            .board()
            .find_king(position.active_color())
            .expect("No king on board");

        if is_attacked(
            position.board(),
            king_sq,
            position.active_color().opposite(),
        ) {
            return GameStatus::Checkmate;
        } else {
            return GameStatus::Stalemate;
        }
    }

    if is_insufficient_material(position.board()) {
        return GameStatus::InsufficientMaterial;
    }

    if position.halfmove_clock() >= 100 {
        return GameStatus::FiftyMoves;
    }

    GameStatus::Ongoing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_moves(
        generate: fn(&Position, Square) -> Vec<Move>,
        fen: &str,
        from: &str,
        expected_moves: &[&str],
    ) {
        let position = Position::from_fen(fen).unwrap();
        let s = Square::parse(from).unwrap();
        let moves = generate(&position, s);

        assert_eq!(expected_moves.len(), moves.len(), "got: {moves:?}");
        for mv in expected_moves {
            let mv = Move::parse(mv).unwrap();
            assert!(moves.contains(&mv), "missing move: {mv}");
        }
    }

    mod knight_moves {
        use super::*;

        #[test]
        fn knight_in_corner_a1() {
            assert_moves(
                knight_moves,
                "8/8/8/8/8/8/8/N7 w - - 0 1",
                "a1",
                &["a1b3", "a1c2"],
            );
        }

        #[test]
        fn knight_in_corner_a1_with_ally() {
            assert_moves(
                knight_moves,
                "8/8/8/8/8/1R6/8/N7 w - - 0 1",
                "a1",
                &["a1c2"],
            );
        }

        #[test]
        fn knight_in_corner_a1_enemy() {
            assert_moves(
                knight_moves,
                "8/8/8/8/8/1r6/8/N7 w - - 0 1",
                "a1",
                &["a1c2", "a1b3"],
            );
        }

        #[test]
        fn black_knight_in_corner_ally() {
            assert_moves(
                knight_moves,
                "8/8/8/8/8/1r6/8/n7 b - - 0 1",
                "a1",
                &["a1c2"],
            );
        }

        #[test]
        fn knight_in_center_all_moves() {
            assert_moves(
                knight_moves,
                "8/8/8/8/3N4/8/8/8 w - - 0 1",
                "d4",
                &[
                    "d4c6", "d4e6", "d4f5", "d4f3", "d4e2", "d4c2", "d4b3", "d4b5",
                ],
            );
        }

        #[test]
        fn knight_h4() {
            assert_moves(
                knight_moves,
                "8/8/8/8/7N/8/8/8 w - - 0 1",
                "h4",
                &["h4g6", "h4f5", "h4f3", "h4g2"],
            );
        }
    }

    mod king_moves {
        use super::*;

        #[test]
        fn king_a1_corner() {
            assert_moves(
                king_moves,
                "8/8/8/8/8/8/8/K7 w - - 0 1",
                "a1",
                &["a1a2", "a1b1", "a1b2"],
            );
        }

        #[test]
        fn king_at_c4() {
            assert_moves(
                king_moves,
                "8/8/8/8/2K5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4d5", "c4d4", "c4d3", "c4c5", "c4c3", "c4b5", "c4b4", "c4b3",
                ],
            );
        }

        #[test]
        fn king_at_c4_enemy() {
            assert_moves(
                king_moves,
                "8/8/8/3b4/2K5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4d5", "c4d4", "c4d3", "c4c5", "c4c3", "c4b5", "c4b4", "c4b3",
                ],
            );
        }

        #[test]
        fn king_at_c4_ally() {
            assert_moves(
                king_moves,
                "8/8/8/3B4/2K5/8/8/8 w - - 0 1",
                "c4",
                &["c4d4", "c4d3", "c4c5", "c4c3", "c4b5", "c4b4", "c4b3"],
            );
        }
    }

    mod rook_moves {
        use super::*;

        #[test]
        fn rook_c4() {
            assert_moves(
                rook_moves,
                "8/8/8/8/2R5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a4", "c4b4", "c4d4", "c4e4", "c4f4", "c4g4", "c4h4", "c4c1", "c4c2", "c4c3",
                    "c4c5", "c4c6", "c4c7", "c4c8",
                ],
            );
        }

        #[test]
        fn rook_c4_with_ally() {
            assert_moves(
                rook_moves,
                "8/8/8/8/2R1B3/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a4", "c4b4", "c4d4", "c4c1", "c4c2", "c4c3", "c4c5", "c4c6", "c4c7", "c4c8",
                ],
            );
        }

        #[test]
        fn rook_c4_with_enemy() {
            assert_moves(
                rook_moves,
                "8/8/8/8/2R1b3/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a4", "c4b4", "c4d4", "c4e4", "c4c1", "c4c2", "c4c3", "c4c5", "c4c6", "c4c7",
                    "c4c8",
                ],
            );
        }
    }

    mod bishop_moves {
        use super::*;

        #[test]
        fn bishop_c4() {
            assert_moves(
                bishop_moves,
                "8/8/8/8/2B5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a6", "c4b5", "c4d3", "c4e2", "c4f1", "c4a2", "c4b3", "c4d5", "c4e6", "c4f7",
                    "c4g8",
                ],
            );
        }

        #[test]
        fn bishop_c4_with_ally() {
            assert_moves(
                bishop_moves,
                "8/8/4R3/8/2B5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a6", "c4b5", "c4d3", "c4e2", "c4f1", "c4a2", "c4b3", "c4d5",
                ],
            );
        }

        #[test]
        fn bishop_c4_with_enemy() {
            assert_moves(
                bishop_moves,
                "8/8/4r3/8/2B5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a6", "c4b5", "c4d3", "c4e2", "c4f1", "c4a2", "c4b3", "c4d5", "c4e6",
                ],
            );
        }
    }

    mod queen_moves {
        use super::*;

        #[test]
        fn queen_c4() {
            assert_moves(
                queen_moves,
                "8/8/8/8/2Q5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a6", "c4b5", "c4d3", "c4e2", "c4f1", "c4a2", "c4b3", "c4d5", "c4e6", "c4f7",
                    "c4g8", "c4a4", "c4b4", "c4d4", "c4e4", "c4f4", "c4g4", "c4h4", "c4c1", "c4c2",
                    "c4c3", "c4c5", "c4c6", "c4c7", "c4c8",
                ],
            );
        }

        #[test]
        fn queen_c4_with_ally_diagonal() {
            assert_moves(
                queen_moves,
                "8/8/4R3/8/2Q5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a6", "c4b5", "c4d3", "c4e2", "c4f1", "c4a2", "c4b3", "c4d5", "c4a4", "c4b4",
                    "c4d4", "c4e4", "c4f4", "c4g4", "c4h4", "c4c1", "c4c2", "c4c3", "c4c5", "c4c6",
                    "c4c7", "c4c8",
                ],
            );
        }

        #[test]
        fn queen_c4_with_enemy_diagonal() {
            assert_moves(
                queen_moves,
                "8/8/4r3/8/2Q5/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a6", "c4b5", "c4d3", "c4e2", "c4f1", "c4a2", "c4b3", "c4d5", "c4e6", "c4a4",
                    "c4b4", "c4d4", "c4e4", "c4f4", "c4g4", "c4h4", "c4c1", "c4c2", "c4c3", "c4c5",
                    "c4c6", "c4c7", "c4c8",
                ],
            );
        }

        #[test]
        fn queen_c4_with_ally_horizontal() {
            assert_moves(
                queen_moves,
                "8/8/8/8/2Q1R3/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a6", "c4b5", "c4d3", "c4e2", "c4f1", "c4a2", "c4b3", "c4d5", "c4e6", "c4f7",
                    "c4g8", "c4a4", "c4b4", "c4d4", "c4c1", "c4c2", "c4c3", "c4c5", "c4c6", "c4c7",
                    "c4c8",
                ],
            );
        }

        #[test]
        fn queen_c4_with_enemy_horizontal() {
            assert_moves(
                queen_moves,
                "8/8/8/8/2Q1r3/8/8/8 w - - 0 1",
                "c4",
                &[
                    "c4a6", "c4b5", "c4d3", "c4e2", "c4f1", "c4a2", "c4b3", "c4d5", "c4e6", "c4f7",
                    "c4g8", "c4a4", "c4b4", "c4d4", "c4e4", "c4c1", "c4c2", "c4c3", "c4c5", "c4c6",
                    "c4c7", "c4c8",
                ],
            );
        }
    }

    mod pawn_moves {
        use super::*;

        #[test]
        fn white_pawn_forward_start() {
            assert_moves(
                pawn_moves,
                "8/8/8/8/8/8/2P5/8 w - - 0 1",
                "c2",
                &["c2c3", "c2c4"],
            );
        }

        #[test]
        fn black_pawn_forward_start() {
            assert_moves(
                pawn_moves,
                "8/2p5/8/8/8/8/8/8 b - - 0 1",
                "c7",
                &["c7c6", "c7c5"],
            );
        }

        #[test]
        fn white_cant_move() {
            assert_moves(pawn_moves, "8/8/8/8/2p5/2P5/8/8 w - - 0 1", "c3", &[]);
        }

        #[test]
        fn pawn_move_center_c3() {
            assert_moves(pawn_moves, "8/8/8/8/8/2P5/8/8 w - - 0 1", "c3", &["c3c4"]);
        }

        #[test]
        fn pawn_center_c3_enemy_c5() {
            assert_moves(pawn_moves, "8/8/8/2p5/8/2P5/8/8 w - - 0 1", "c3", &["c3c4"]);
        }

        #[test]
        fn white_pawn_forward_start_enemy_c3() {
            assert_moves(pawn_moves, "8/8/8/8/8/2p5/2P5/8 w - - 0 1", "c2", &[]);
        }

        #[test]
        fn white_pawn_forward_start_enemy_c4() {
            assert_moves(pawn_moves, "8/8/8/8/2p5/8/2P5/8 w - - 0 1", "c2", &["c2c3"]);
        }

        #[test]
        fn white_pawn_c3_attack_single() {
            assert_moves(
                pawn_moves,
                "8/8/8/8/3p4/2P5/8/8 w - - 0 1",
                "c3",
                &["c3c4", "c3d4"],
            );
        }

        #[test]
        fn white_pawn_c3_ally_d4() {
            assert_moves(pawn_moves, "8/8/8/8/3P4/2P5/8/8 w - - 0 1", "c3", &["c3c4"]);
        }

        #[test]
        fn white_pawn_a3_enemy_b4() {
            assert_moves(
                pawn_moves,
                "8/8/8/8/1p6/P7/8/8 w - - 0 1",
                "a3",
                &["a3a4", "a3b4"],
            );
        }

        #[test]
        fn white_pawn_c3_attack_single_cant_move_forward() {
            assert_moves(
                pawn_moves,
                "8/8/8/8/2pp4/2P5/8/8 w - - 0 1",
                "c3",
                &["c3d4"],
            );
        }

        #[test]
        fn white_pawn_c3_attack_double() {
            assert_moves(
                pawn_moves,
                "8/8/8/8/1p1p4/2P5/8/8 w - - 0 1",
                "c3",
                &["c3c4", "c3d4", "c3b4"],
            );
        }

        #[test]
        fn black_pawn_c7_attack_single() {
            assert_moves(
                pawn_moves,
                "8/2p5/1P6/8/8/8/8/8 b - - 0 1",
                "c7",
                &["c7c6", "c7c5", "c7b6"],
            );
        }
    }

    mod pawn_promotion {
        use super::*;

        #[test]
        fn white_c7() {
            assert_moves(
                pawn_moves,
                "8/2P5/8/8/8/8/8/8 w - - 0 1",
                "c7",
                &["c7c8q", "c7c8r", "c7c8n", "c7c8b"],
            );
        }

        #[test]
        fn white_c7_enemy_c8_d8() {
            assert_moves(
                pawn_moves,
                "2pp4/2P5/8/8/8/8/8/8 w - - 0 1",
                "c7",
                &["c7d8q", "c7d8r", "c7d8n", "c7d8b"],
            );
        }

        #[test]
        fn white_c7_enemy_b8_d8() {
            assert_moves(
                pawn_moves,
                "1p1p4/2P5/8/8/8/8/8/8 w - - 0 1",
                "c7",
                &[
                    "c7c8q", "c7c8r", "c7c8n", "c7c8b", "c7d8q", "c7d8r", "c7d8n", "c7d8b",
                    "c7b8q", "c7b8r", "c7b8n", "c7b8b",
                ],
            );
        }

        #[test]
        fn black_c2() {
            assert_moves(
                pawn_moves,
                "8/8/8/8/8/8/2p5/8 b - - 0 1",
                "c2",
                &["c2c1q", "c2c1r", "c2c1n", "c2c1b"],
            );
        }
    }

    mod pawn_en_passant {
        use super::*;

        #[test]
        fn white_e5_en_passant_d6() {
            assert_moves(
                pawn_moves,
                "8/8/8/3pP3/8/8/8/8 w - d6 0 1",
                "e5",
                &["e5e6", "e5d6"],
            );
        }

        #[test]
        fn black_e4_en_passant_d3() {
            assert_moves(
                pawn_moves,
                "8/8/8/8/3Pp3/8/8/8 b - d3 0 1",
                "e4",
                &["e4e3", "e4d3"],
            );
        }

        #[test]
        fn white_e5_no_en_passant() {
            assert_moves(pawn_moves, "8/8/8/3pP3/8/8/8/8 w - - 0 1", "e5", &["e5e6"]);
        }

        #[test]
        fn white_a5_too_far_to_en_passant() {
            assert_moves(pawn_moves, "8/8/8/P2p4/8/8/8/8 w - d6 0 1", "a5", &["a5a6"]);
        }
    }

    mod castling_moves {
        use super::*;

        #[test]
        fn white_castlings() {
            assert_moves(
                castling_moves,
                "4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1",
                "e1",
                &["e1g1", "e1c1"],
            );
        }

        #[test]
        fn white_only_queenside() {
            assert_moves(
                castling_moves,
                "4k3/8/8/8/8/8/8/R3KB1R w KQ - 0 1",
                "e1",
                &["e1c1"],
            );
        }

        #[test]
        fn white_king_checked() {
            assert_moves(
                castling_moves,
                "4k3/8/8/8/4r3/8/8/R3K2R w KQ - 0 1",
                "e1",
                &[],
            );
        }

        #[test]
        fn white_f1_is_under_attack() {
            assert_moves(
                castling_moves,
                "4k3/8/8/8/5r2/8/8/R3K2R w KQ - 0 1",
                "e1",
                &["e1c1"],
            );
        }

        #[test]
        fn white_b1_is_under_attack() {
            assert_moves(
                castling_moves,
                "4k3/8/8/8/1r6/8/8/R3K2R w KQ - 0 1",
                "e1",
                &["e1g1", "e1c1"],
            );
        }

        #[test]
        fn white_no_rights() {
            assert_moves(castling_moves, "4k3/8/8/8/8/8/8/R3K2R w - - 0 1", "e1", &[]);
        }
    }

    mod pseudo_legal_moves {
        use super::*;

        #[test]
        fn white_start() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                    .unwrap();
            assert_eq!(pseudo_legal_moves(&position).len(), 20);
        }

        #[test]
        fn black_start() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1")
                    .unwrap();
            assert_eq!(pseudo_legal_moves(&position).len(), 20);
        }

        #[test]
        fn every_piece() {
            let position = Position::from_fen("8/8/8/8/8/8/1P6/RNBQK3 w - - 0 1").unwrap();
            assert_eq!(pseudo_legal_moves(&position).len(), 35);
        }
    }

    mod is_attacked {
        use super::*;

        fn assert_attacked(fen: &str, sq_under_attack: &str, by: Color, expected: bool) {
            let position = Position::from_fen(fen).unwrap();
            let sq_under_attack = Square::parse(sq_under_attack).unwrap();
            assert_eq!(is_attacked(position.board(), sq_under_attack, by), expected);
        }

        #[test]
        fn black_knight_c2_check_e1() {
            assert_attacked("8/8/8/8/8/8/2n5/4R3 b - - 0 1", "e1", Color::Black, true);
        }

        #[test]
        fn white_knight_c2_check_e1() {
            assert_attacked("8/8/8/8/8/8/2N5/4R3 b - - 0 1", "e1", Color::Black, false);
        }

        #[test]
        fn black_king_d2_check_e1() {
            assert_attacked("8/8/8/8/8/8/3k4/4R3 b - - 0 1", "e1", Color::Black, true);
        }

        #[test]
        fn black_rook_e8_check_e1() {
            assert_attacked("4r3/8/8/8/8/8/8/4R3 b - - 0 1", "e1", Color::Black, true);
        }

        #[test]
        fn black_rook_e8_check_e1_blocked() {
            assert_attacked("4r3/8/8/8/4R3/8/8/4R3 b - - 0 1", "e1", Color::Black, false);
        }

        #[test]
        fn black_bishop_h4_check_e1() {
            assert_attacked("8/8/8/8/7b/8/8/4R3 b - - 0 1", "e1", Color::Black, true);
        }

        #[test]
        fn black_hetman_h4_check_e1() {
            assert_attacked("8/8/8/8/7q/8/8/4R3 b - - 0 1", "e1", Color::Black, true);
        }

        #[test]
        fn black_hetman_h4_check_e1_blocked() {
            assert_attacked("8/8/8/8/7q/6p1/8/4R3 b - - 0 1", "e1", Color::Black, false);
        }

        #[test]
        fn black_rook_h4_check_e1() {
            assert_attacked("8/8/8/8/7r/8/8/4R3 b - - 0 1", "e1", Color::Black, false);
        }

        #[test]
        fn black_bishop_e8_check_e1() {
            assert_attacked("4b3/8/8/8/8/8/8/4R3 b - - 0 1", "e1", Color::Black, false);
        }

        #[test]
        fn white_queen_h4_white_rook_e1() {
            assert_attacked("8/8/8/8/7Q/8/8/4R3 b - - 0 1", "e1", Color::Black, false);
        }

        #[test]
        fn black_pawn_d2_check_e1() {
            assert_attacked("8/8/8/8/8/8/3p4/4R3 b - - 0 1", "e1", Color::Black, true);
        }

        #[test]
        fn black_pawn_e2_check_e1() {
            assert_attacked("8/8/8/8/8/8/4p3/4R3 b - - 0 1", "e1", Color::Black, false);
        }

        #[test]
        fn white_pawn_d2_check_e3() {
            assert_attacked("8/8/8/8/8/4r3/3P4/8 w - - 0 1", "e3", Color::White, true);
        }

        #[test]
        fn white_pawn_d2_check_e1() {
            assert_attacked("8/8/8/8/8/4r3/3P4/8 w - - 0 1", "e1", Color::White, false);
        }
    }

    mod legal_moves {
        use super::*;

        #[test]
        fn start() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                    .unwrap();
            assert_eq!(legal_moves(&position).len(), 20);
        }

        #[test]
        fn check() {
            let position = Position::from_fen("4r2k/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
            assert_eq!(legal_moves(&position).len(), 4);
        }

        #[test]
        fn rook_pin() {
            let position = Position::from_fen("4r2k/8/8/8/8/8/4R3/4K3 w - - 0 1").unwrap();
            assert_eq!(legal_moves(&position).len(), 10);
        }

        #[test]
        fn checkmate() {
            let position =
                Position::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3")
                    .unwrap();
            assert_eq!(legal_moves(&position).len(), 0);
        }

        #[test]
        fn pat() {
            let position = Position::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
            assert_eq!(legal_moves(&position).len(), 0);
        }
    }

    mod game_status {

        use super::*;

        #[test]
        fn szewczyk() {
            let position =
                Position::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3")
                    .unwrap();
            assert_eq!(game_status(&position), GameStatus::Checkmate);
        }

        #[test]
        fn stalemate() {
            let position = Position::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
            assert_eq!(game_status(&position), GameStatus::Stalemate);
        }

        #[test]
        fn start_position() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                    .unwrap();
            assert_eq!(game_status(&position), GameStatus::Ongoing);
        }

        #[test]
        fn check_but_not_end() {
            let position = Position::from_fen("4k3/8/8/8/4r3/8/8/R3K2R w KQ - 0 1").unwrap();
            assert_eq!(game_status(&position), GameStatus::Ongoing);
        }

        #[test]
        fn halfmove_clock_100() {
            let position = Position::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 100 80").unwrap();
            assert_eq!(game_status(&position), GameStatus::FiftyMoves);
        }

        #[test]
        fn halfmove_clock_99() {
            let position = Position::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 99 80").unwrap();
            assert_eq!(game_status(&position), GameStatus::Ongoing);
        }

        #[test]
        fn halfmove_clock_100_and_checkmate() {
            let position = Position::from_fen("R5k1/5ppp/8/8/8/8/8/4K3 b - - 100 80").unwrap();
            assert_eq!(game_status(&position), GameStatus::Checkmate);
        }

        #[test]
        fn only_kings() {
            let position = Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
            assert_eq!(game_status(&position), GameStatus::InsufficientMaterial);
        }

        #[test]
        fn one_knight() {
            let position = Position::from_fen("4k3/8/8/8/8/8/8/4KN2 w - - 0 1").unwrap();
            assert_eq!(game_status(&position), GameStatus::InsufficientMaterial);
        }

        #[test]
        fn one_pawn() {
            let position = Position::from_fen("4k3/8/8/8/8/8/P7/4K3 w - - 0 1").unwrap();
            assert_eq!(game_status(&position), GameStatus::Ongoing);
        }
    }
}
