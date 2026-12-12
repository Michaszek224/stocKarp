#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct Square {
    index: u8,
}

impl Square {
    pub fn new(file: u8, rank: u8) -> Option<Square> {
        Some(Square {
            index: rank * 8 + file,
        })
    }

    pub fn parse(square: &str) -> Option<Square> {
        match square.as_bytes() {
            &[file @ b'a'..=b'h', rank @ b'1'..=b'8'] => {
                let file = file - b'a';
                let rank = rank - b'1';
                Self::new(file, rank)
            }
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        self.index as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_squares() {
        assert_eq!(Square::parse("a1"), Square::new(0, 0));
        assert_eq!(Square::parse("h8"), Square::new(7, 7));
        assert_eq!(Square::parse("e4"), Square::new(4, 3));
    }

    #[test]
    fn parse_invalid_squares() {
        assert_eq!(Square::parse("z9"), None);
        assert_eq!(Square::parse("e"), None);
        assert_eq!(Square::parse("e10"), None);
        assert_eq!(Square::parse(""), None);
    }
}
