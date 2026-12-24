use std::fmt;

use crate::{piece::Kind, square::Square};

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promotion: Option<Kind>,
}

impl Move {
    pub fn parse(input: &str) -> Option<Move> {
        let from = Square::parse(input.get(0..2)?)?;
        let to = Square::parse(input.get(2..4)?)?;
        let promotion = match input.get(4..)? {
            "" => None,
            "q" => Some(Kind::Queen),
            "r" => Some(Kind::Rook),
            "b" => Some(Kind::Bishop),
            "n" => Some(Kind::Knight),
            _ => return None,
        };

        Some(Move {
            from,
            to,
            promotion,
        })
    }

    pub fn new(from: Square, to: Square) -> Move {
        Move {
            from,
            to,
            promotion: None,
        }
    }

    pub fn with_promotion(from: Square, to: Square, kind: Kind) -> Move {
        Move {
            from,
            to,
            promotion: Some(kind),
        }
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let promotion = match self.promotion {
            Some(Kind::Queen) => "q",
            Some(Kind::Rook) => "r",
            Some(Kind::Knight) => "n",
            Some(Kind::Bishop) => "b",
            Some(Kind::King | Kind::Pawn) => unreachable!(),
            None => "",
        };
        write!(f, "{}{}{}", self.from, self.to, promotion)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_promotion() {
        let input = "e2e4";
        let from = Square::parse("e2").unwrap();
        let to = Square::parse("e4").unwrap();
        let promotion = None;
        assert_eq!(
            Move::parse(input).unwrap(),
            Move {
                from,
                to,
                promotion,
            }
        )
    }

    #[test]
    fn with_promotion() {
        let input = "e7e8q";
        let from = Square::parse("e7").unwrap();
        let to = Square::parse("e8").unwrap();
        let promotion = Some(Kind::Queen);
        assert_eq!(
            Move::parse(input).unwrap(),
            Move {
                from,
                to,
                promotion,
            }
        )
    }

    #[test]
    fn invalid_move() {
        for input in ["", "e2", "e2e9", "e7e8k", "e2e4qq"] {
            assert_eq!(Move::parse(input), None, "input: {input}");
        }
    }

    #[test]
    fn display_correct() {
        for input in ["e2e4", "e7e8q", "a7a8r", "h2h1b", "c7c8n"] {
            assert_eq!(Move::parse(input).unwrap().to_string(), input);
        }
    }
}
