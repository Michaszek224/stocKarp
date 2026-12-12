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
                let position = Self::index(file, rank);
                let letter = match self.squares[position] {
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

    println!("{:?}", our_board.get(4, 0));
    println!("{:?}", our_board.get(4, 2));
    println!("{:?}", our_board.get(4, 7));
}
