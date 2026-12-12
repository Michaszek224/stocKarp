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
                    Some(value) => {
                        let figure = match value.kind {
                            Kind::King => 'K',
                            Kind::Queen => 'Q',
                            Kind::Rook => 'R',
                            Kind::Bishop => 'B',
                            Kind::Knight => 'N',
                            Kind::Pawn => 'P',
                        };
                        if value.color == Color::Black {
                            figure.to_ascii_lowercase()
                        } else {
                            figure
                        }
                    }
                    None => '.',
                };

                print!("{letter}");
            }
            println!();
        }
    }

    fn set(&mut self, file: usize, rank: usize, piece: Piece) {
        let position = Self::index(file, rank);
        self.squares[position] = Option::Some(piece);
    }

    fn get(&self, file: usize, rank: usize) -> Option<Piece> {
        let position = Self::index(file, rank);
        self.squares[position]
    }

    fn index(file: usize, rank: usize) -> usize {
        rank * 8 + file
    }

    fn parse(square: &str) -> Option<(usize, usize)> {
        //Parsing from a1-h8 to 00-77

        match square.as_bytes() {
            &[file @ b'a'..=b'h', rank @ b'1'..=b'8'] => {
                let file = (file - b'a') as usize;
                let rank = (rank - b'1') as usize;
                Some((file, rank))
            }
            _ => None,
        }
    }
}

fn main() {
    let mut our_board = Board::new();
    our_board.set(
        4,
        0,
        Piece {
            kind: Kind::King,
            color: Color::White,
        },
    );
    our_board.set(
        4,
        7,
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
        assert_eq!(Board::parse("a1"), Some((0, 0)));
        assert_eq!(Board::parse("h8"), Some((7, 7)));
        assert_eq!(Board::parse("e4"), Some((4, 3)));
    }

    #[test]
    fn parse_invalid_squares() {
        assert_eq!(Board::parse("z9"), None);
        assert_eq!(Board::parse("e"), None);
        assert_eq!(Board::parse("e10"), None);
        assert_eq!(Board::parse(""), None);
    }
}
