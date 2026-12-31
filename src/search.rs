use crate::{
    eval::evaluate,
    movegen::{GameStatus, game_status, legal_moves},
    moves::Move,
    position::Position,
};

const MATE: i32 = 100_000;
const INFINITY: i32 = 1_000_000;

pub fn best_move(position: &Position, depth: usize) -> Option<Move> {
    assert!(depth > 0, "Depth must be at least 1");
    let mut best_score = -INFINITY;
    let mut best_move = None;

    for mv in legal_moves(position) {
        let next = position.make_move(mv);
        let nmax = -negamax(&next, depth - 1);

        if nmax > best_score {
            best_score = nmax;
            best_move = Some(mv);
        }
    }

    best_move
}

fn negamax(position: &Position, depth: usize) -> i32 {
    match game_status(position) {
        GameStatus::Checkmate => return -MATE,
        GameStatus::Stalemate | GameStatus::FiftyMoves | GameStatus::InsufficientMaterial => {
            return 0;
        }
        GameStatus::Ongoing => {}
    }

    if depth == 0 {
        return evaluate(position);
    }

    let mut best = -INFINITY;
    for mv in legal_moves(position) {
        let next = position.make_move(mv);
        let nmax = -negamax(&next, depth - 1);
        if nmax > best {
            best = nmax;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    mod best_move {
        use super::*;

        #[test]
        fn a1a8() {
            let position = Position::from_fen("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
            assert_eq!(best_move(&position, 1), Move::parse("a1a8"));
        }

        #[test]
        fn d1d5() {
            let position = Position::from_fen("4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1").unwrap();
            assert_eq!(best_move(&position, 2), Move::parse("d1d5"));
        }

        #[test]
        fn no_move() {
            let position = Position::from_fen("R5k1/5ppp/8/8/8/8/8/4K3 b - - 0 1").unwrap();
            assert_eq!(best_move(&position, 1), None);
        }

        #[test]
        fn h8h7() {
            let position = Position::from_fen("7k/5K2/8/8/8/8/8/6Q1 b - - 0 1").unwrap();
            assert_eq!(best_move(&position, 2), Move::parse("h8h7"));
        }

        #[test]
        #[should_panic(expected = "Depth must be at least 1")]
        fn depth_0_panics() {
            let position = Position::from_fen("7k/5K2/8/8/8/8/8/6Q1 b - - 0 1").unwrap();
            best_move(&position, 0);
        }
    }

    mod negamax {
        use super::*;

        #[test]
        fn white_checkmate() {
            let position = Position::from_fen("R5k1/5ppp/8/8/8/8/8/4K3 b - - 0 1").unwrap();
            assert_eq!(negamax(&position, 1), -MATE);
        }

        #[test]
        fn start_position() {
            let position =
                Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                    .unwrap();
            assert_eq!(negamax(&position, 1), 0);
        }

        #[test]
        fn start_position_black_without_queen() {
            let position =
                Position::from_fen("rnb1kbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                    .unwrap();
            assert_eq!(negamax(&position, 0), 900);
        }

        #[test]
        fn white_checkmate_in_1() {
            let position = Position::from_fen("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
            assert_eq!(negamax(&position, 1), MATE);
        }

        #[test]
        fn checkmate_at_depth_0() {
            let position = Position::from_fen("R5k1/5ppp/8/8/8/8/8/4K3 b - - 0 1").unwrap();
            assert_eq!(negamax(&position, 0), -MATE);
        }

        #[test]
        fn stalemate() {
            let position = Position::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
            assert_eq!(negamax(&position, 3), 0);
        }

        #[test]
        fn white_takes_free_queen() {
            let position = Position::from_fen("4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1").unwrap();
            assert_eq!(negamax(&position, 1), 500);
        }

        #[test]
        fn black_takes_free_queen() {
            let position = Position::from_fen("3rk3/8/8/8/3Q4/8/8/4K3 b - - 0 1").unwrap();
            assert_eq!(negamax(&position, 1), 500);
        }

        #[test]
        fn black_checkmate_in_1() {
            let position = Position::from_fen("r3k3/8/8/8/8/8/5PPP/6K1 b - - 0 1").unwrap();
            assert_eq!(negamax(&position, 1), MATE);
        }

        #[test]
        fn defended_pawn_depth_1_and_2() {
            let position = Position::from_fen("4k3/8/2p5/3p4/8/8/8/3QK3 w - - 0 1").unwrap();
            assert_eq!(negamax(&position, 1), 800);
            assert_eq!(negamax(&position, 2), 700);
        }

        #[test]
        fn black_cannot_avoid_checkmate() {
            let position = Position::from_fen("7k/5K2/8/8/8/8/8/6Q1 b - - 0 1").unwrap();
            assert_eq!(negamax(&position, 2), -MATE);
        }

        #[test]
        fn white_checkmate_in_2_depth_2_and_3() {
            let position = Position::from_fen("6k1/8/8/8/8/8/R7/1R2K3 w - - 0 1").unwrap();
            assert_eq!(negamax(&position, 2), 1000);
            assert_eq!(negamax(&position, 3), MATE);
        }
    }
}
