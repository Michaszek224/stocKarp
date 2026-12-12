#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Black,
    White,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Piece {
    kind: Kind,
    color: Color,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Board {
    squares: [Option<Piece>; 64],
}

impl Board {
    //file -> column a-h
    //rank -> row 1-8

    fn new() -> Self {
        Self {
            squares: [None; 64],
        }
    }

    fn display(&self) {
        for rank in (0..8).rev() {
            for file in 0..8 {
                let letter = match self.get(file, rank) {
                    Some(value) => value.to_char(),
                    None => '.',
                };

                print!("{letter}");
            }
            println!();
        }
    }

    fn set(&mut self, file: usize, rank: usize, piece: Piece) {
        let position = Self::index(file, rank);
        self.squares[position] = Some(piece);
    }

    fn get(&self, file: usize, rank: usize) -> Option<Piece> {
        let position = Self::index(file, rank);
        self.squares[position]
    }

    fn index(file: usize, rank: usize) -> usize {
        rank * 8 + file
    }

    fn parse_square(square: &str) -> Option<(usize, usize)> {
        match square.as_bytes() {
            &[file @ b'a'..=b'h', rank @ b'1'..=b'8'] => {
                let file = (file - b'a') as usize;
                let rank = (rank - b'1') as usize;
                Some((file, rank))
            }
            _ => None,
        }
    }

    fn get_at(&self, square: &str) -> Option<Piece> {
        let (file, rank) = Self::parse_square(square)?;
        self.get(file, rank)
    }

    fn set_at(&mut self, square: &str, piece: Piece) {
        let (file, rank) = Self::parse_square(square).expect("invalid square");
        self.set(file, rank, piece);
    }
}

impl Piece {
    fn to_char(self) -> char {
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

    fn from_char(c: char) -> Option<Piece> {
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

fn main() {
    let mut our_board = Board::new();
    our_board.set_at(
        "e1",
        Piece {
            kind: Kind::King,
            color: Color::White,
        },
    );
    our_board.set_at(
        "e8",
        Piece {
            kind: Kind::King,
            color: Color::Black,
        },
    );
    our_board.display();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_squares() {
        assert_eq!(Board::parse_square("a1"), Some((0, 0)));
        assert_eq!(Board::parse_square("h8"), Some((7, 7)));
        assert_eq!(Board::parse_square("e4"), Some((4, 3)));
    }

    #[test]
    fn parse_invalid_squares() {
        assert_eq!(Board::parse_square("z9"), None);
        assert_eq!(Board::parse_square("e"), None);
        assert_eq!(Board::parse_square("e10"), None);
        assert_eq!(Board::parse_square(""), None);
    }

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
}
