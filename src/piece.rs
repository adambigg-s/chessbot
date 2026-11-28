use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
        Either,
        White,
        Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
        Pawn,
        Rook,
        Bishop,
        Knight,
        Queen,
        King,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Piece {
        class: Class,
        side: Side,
}

impl TryFrom<char> for Piece {
        type Error = anyhow::Error;

        fn try_from(value: char) -> Result<Self, Self::Error> {
                if value.is_lowercase() {
                        Ok(Piece {
                                class: match value {
                                        'p' => Class::Pawn,
                                        'r' => Class::Rook,
                                        'b' => Class::Bishop,
                                        'n' => Class::Knight,
                                        'q' => Class::Queen,
                                        'k' => Class::King,
                                        _ => {
                                                return Err(anyhow::anyhow!(
                                                        "Error parsing: {} as piece",
                                                        value
                                                ));
                                        }
                                },
                                side: Side::Black,
                        })
                } else {
                        Ok(Piece {
                                class: match value.to_ascii_lowercase() {
                                        'p' => Class::Pawn,
                                        'r' => Class::Rook,
                                        'b' => Class::Bishop,
                                        'n' => Class::Knight,
                                        'q' => Class::Queen,
                                        'k' => Class::King,
                                        _ => {
                                                return Err(anyhow::anyhow!(
                                                        "Error parsing: {} as piece",
                                                        value
                                                ));
                                        }
                                },
                                side: Side::White,
                        })
                }
        }
}

impl fmt::Display for Piece {
        fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                write!(
                        fmt,
                        "{}",
                        match self.side {
                                Side::White => match self.class {
                                        Class::Pawn => "\u{2659}",
                                        Class::Rook => "\u{2656}",
                                        Class::Bishop => "\u{2657}",
                                        Class::Knight => "\u{2658}",
                                        Class::Queen => "\u{2655}",
                                        Class::King => "\u{2654}",
                                },
                                Side::Black => match self.class {
                                        Class::Pawn => "\u{265F}",
                                        Class::Rook => "\u{265C}",
                                        Class::Bishop => "\u{265D}",
                                        Class::Knight => "\u{265E}",
                                        Class::Queen => "\u{265B}",
                                        Class::King => "\u{265A}",
                                },
                                Side::Either => {
                                        ""
                                }
                        },
                )
        }
}
