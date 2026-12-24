#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Black,
    White,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    pub color: Color,
}

impl Piece {
    pub fn to_char(self) -> char {
        let figure = match self.kind {
            Kind::King => 'K',
            Kind::Queen => 'Q',
            Kind::Rook => 'R',
            Kind::Bishop => 'B',
            Kind::Knight => 'N',
            Kind::Pawn => 'P',
        };
        if self.color == Color::Black {
            figure.to_ascii_lowercase()
        } else {
            figure
        }
    }

    pub fn from_char(c: char) -> Option<Piece> {
        let color = if c.is_ascii_uppercase() {
            Color::White
        } else {
            Color::Black
        };

        let kind = match c.to_ascii_uppercase() {
            'K' => Kind::King,
            'Q' => Kind::Queen,
            'R' => Kind::Rook,
            'B' => Kind::Bishop,
            'N' => Kind::Knight,
            'P' => Kind::Pawn,
            _ => return None,
        };

        Some(Piece { kind, color })
    }
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::Black => Color::White,
            Color::White => Color::Black,
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn valid_char_conversion_test() {
        for c in "KQRNBPkqrnbp".chars() {
            let piece = Piece::from_char(c).unwrap();
            assert_eq!(piece.to_char(), c);
        }
    }

    #[test]
    fn invalid_char_conversion_test() {
        for c in "xX1 /.".chars() {
            assert_eq!(Piece::from_char(c), None);
        }
    }

    #[test]
    fn black_opposite() {
        let color = Color::Black;
        assert_eq!(color.opposite(), Color::White);
    }

    #[test]
    fn white_opposite() {
        let color = Color::White;
        assert_eq!(color.opposite(), Color::Black);
    }
}
