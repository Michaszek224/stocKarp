use crate::{movegen::legal_moves, position::Position};

pub fn perft(position: &Position, depth: usize) -> u64 {
    if depth == 0 {
        return 1;
    }

    if depth == 1 {
        return legal_moves(position).len() as u64;
    }

    let mut nodes = 0;
    let moves = legal_moves(position);
    for mv in moves {
        let next = position.make_move(mv);
        nodes += perft(&next, depth - 1);
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const KIWIPETE_FEN: &str =
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

    #[test]
    fn depth_0() {
        let position = Position::from_fen(START_FEN).unwrap();
        assert_eq!(perft(&position, 0), 1);
    }

    #[test]
    fn depth_1() {
        let position = Position::from_fen(START_FEN).unwrap();
        assert_eq!(perft(&position, 1), 20);
    }

    #[test]
    fn depth_2() {
        let position = Position::from_fen(START_FEN).unwrap();
        assert_eq!(perft(&position, 2), 400);
    }

    #[test]
    fn depth_3() {
        let position = Position::from_fen(START_FEN).unwrap();
        assert_eq!(perft(&position, 3), 8902);
    }

    #[test]
    fn depth_4() {
        let position = Position::from_fen(START_FEN).unwrap();
        assert_eq!(perft(&position, 4), 197281);
    }

    #[test]
    #[ignore]
    fn depth_5() {
        let position = Position::from_fen(START_FEN).unwrap();
        assert_eq!(perft(&position, 5), 4865609);
    }

    #[test]
    fn pin_en_passant_depth_3() {
        let position = Position::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap();
        assert_eq!(perft(&position, 3), 2812);
    }

    #[test]
    fn pin_en_passant_depth_4() {
        let position = Position::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap();
        assert_eq!(perft(&position, 4), 43238);
    }

    #[test]
    fn promotions_depth_3() {
        let position = Position::from_fen("n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1").unwrap();
        assert_eq!(perft(&position, 3), 9483);
    }

    #[test]
    fn promotions_depth_4() {
        let position = Position::from_fen("n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1").unwrap();
        assert_eq!(perft(&position, 4), 182838);
    }

    #[test]
    fn castling_depth_1() {
        let position = Position::from_fen(KIWIPETE_FEN).unwrap();
        assert_eq!(perft(&position, 1), 48);
    }

    #[test]
    fn castling_depth_2() {
        let position = Position::from_fen(KIWIPETE_FEN).unwrap();
        assert_eq!(perft(&position, 2), 2039);
    }

    #[test]
    fn castling_depth_3() {
        let position = Position::from_fen(KIWIPETE_FEN).unwrap();
        assert_eq!(perft(&position, 3), 97862);
    }
}
