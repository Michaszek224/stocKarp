#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct Square {
    index: u8,
}

impl Square {
    pub fn new(file: usize, rank: usize) -> Option<Square> {
        if file > 7 || rank > 7 {
            return None;
        }
        Some(Square {
            index: (rank * 8 + file) as u8,
        })
    }

    pub fn parse(square: &str) -> Option<Square> {
        match square.as_bytes() {
            &[file @ b'a'..=b'h', rank @ b'1'..=b'8'] => {
                let file = (file - b'a') as usize;
                let rank = (rank - b'1') as usize;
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

    #[test]
    fn valid_new_squares() {
        assert_eq!(Square::new(0, 0).unwrap().index(), 0);
        assert_eq!(Square::new(7, 7).unwrap().index(), 63);
        assert_eq!(Square::new(3, 4).unwrap().index(), 35);
        assert_eq!(Square::new(4, 3).unwrap().index(), 28);
    }

    #[test]
    fn invalid_new_squares() {
        assert_eq!(Square::new(8, 0), None);
        assert_eq!(Square::new(3, 8), None);
        assert_eq!(Square::new(8, 8), None);
    }
}
