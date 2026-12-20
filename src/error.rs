#[derive(Debug, PartialEq, Eq)]
pub enum FenError {
    WrongRankNumber { count: usize },
    InvalidChar { c: char, rank: usize },
    TooShortRank { rank: usize },
    TooLongRank { rank: usize },
    InvalidSideToMove,
    WrongFieldNumber { count: usize },
    InvalidCastling,
    InvalidEnPassant,
    InvalidHalfmoveClock,
    InvalidFullmoveNumber,
}
