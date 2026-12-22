use std::fmt;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct Square {
    index: u8,
}

impl Square {
    pub fn new(file: u8, rank: u8) -> Option<Square> {
        if file > 7 || rank > 7 {
            return None;
        }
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

    pub fn file(self) -> u8 {
        self.index % 8
    }

    pub fn rank(self) -> u8 {
        self.index / 8
    }

    pub fn index(self) -> usize {
        self.index as usize
    }

    pub fn offset(self, file_delta: i8, rank_delta: i8) -> Option<Square> {
        let file = self.file().checked_add_signed(file_delta)?;
        let rank = self.rank().checked_add_signed(rank_delta)?;

        Square::new(file, rank)
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}{}", (self.file() + b'a') as char, self.rank() + 1)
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

    #[test]
    fn display_correct() {
        for s in ["a1", "e3", "h8", "a8", "h1"] {
            assert_eq!(Square::parse(s).unwrap().to_string(), s);
        }
    }

    #[test]
    fn file_correct() {
        let s = Square::parse("e4").unwrap();
        assert_eq!(s.file(), 4);
    }

    #[test]
    fn rank_correct() {
        let s = Square::parse("e4").unwrap();
        assert_eq!(s.rank(), 3);
    }

    mod offset {
        use super::*;

        #[test]
        fn a1_plus_1_plus_2() {
            let sq = Square::parse("a1").unwrap();
            let sq_with_offset = sq.offset(1, 2).unwrap();
            let expected = Square::parse("b3").unwrap();
            assert_eq!(sq_with_offset, expected);
        }

        #[test]
        fn a1_minus_1_plus_2() {
            let sq = Square::parse("a1").unwrap();
            let sq_with_offset = sq.offset(-1, 2);
            assert_eq!(sq_with_offset, None);
        }

        #[test]
        fn h4_plus_1_plus_2() {
            let sq = Square::parse("h4").unwrap();
            let sq_with_offset = sq.offset(1, 2);
            assert_eq!(sq_with_offset, None);
        }
    }
}
