//! # Tetriminos (tetri-mee-nohs)
//!
//! n. geometric Tetris® shape formed by four Minos connected along their sides.
//! A total of seven possible Tetriminos can be made using four Minos, each represented by a unique color.

#[derive(Debug, PartialEq, Clone)]
pub enum TetriminoKind {
    /// O-Tetrimino: yellow; a square shape; four blocks in a 2×2 square.
    O,
    /// I-Tetrimino: light blue; shaped like a capital I; four blocks in a straight line.
    I,
    /// T-Tetrimino: purple; shaped like a capital T; a row of three blocks with one added
    /// above the center.
    T,
    /// L-Tetrimino: orange; shaped like a capital L; a row of three blocks with one added
    /// above the right side.
    L,
    /// J-Tetrimino: dark blue; shaped like a capital J; a row of three blocks with one added
    /// above the left side.
    J,
    /// S-Tetrimino: green; shaped like a capital S; two stacked horizontal dominoes with the
    /// top one offset to the right.
    S,
    /// Z-Tetrimino: red; shaped like a capital Z; two stacked horizontal dominoes with the top
    /// one offset to the left.
    Z,
}

pub type RGB = (u8, u8, u8);

#[derive(Debug, Clone)]
pub struct Tetrimino {
    pub kind: TetriminoKind,
    pub shape: TetriminoShape,
    pub color_rgb: RGB,
    pub i: i8,
    pub j: i8,
}

#[derive(Debug, PartialEq, Clone)]
pub enum TetriminoShape {
    ThreeByThree([[u8; 3]; 3]), // T, S, Z, L, J
    FourByFour([[u8; 4]; 4]),   // I
    TwoByTwo([[u8; 2]; 2]),
}
impl Tetrimino {
    pub fn new_o() -> Self {
        Self {
            kind: TetriminoKind::O,
            shape: TetriminoShape::TwoByTwo([[1, 1], [1, 1]]),
            color_rgb: (255, 255, 0),
            i: 0,
            j: 0,
        }
    }
    pub fn new_i() -> Self {
        Self {
            kind: TetriminoKind::I,
            shape: TetriminoShape::FourByFour([
                [0, 0, 0, 0],
                [1, 1, 1, 1],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
            ]),
            color_rgb: (0, 0, 255),
            i: 0,
            j: 0,
        }
    }
    pub fn new_t() -> Self {
        Self {
            kind: TetriminoKind::T,
            shape: TetriminoShape::ThreeByThree([[0, 1, 0], [1, 1, 1], [0, 0, 0]]),
            color_rgb: (128, 0, 128),
            i: 0,
            j: 0,
        }
    }

    pub fn new_l() -> Self {
        Self {
            kind: TetriminoKind::L,
            shape: TetriminoShape::ThreeByThree([[0, 0, 1], [1, 1, 1], [0, 0, 0]]),
            color_rgb: (255, 165, 0),
            i: 0,
            j: 0,
        }
    }

    pub fn new_j() -> Self {
        Self {
            kind: TetriminoKind::J,
            shape: TetriminoShape::ThreeByThree([[1, 0, 0], [1, 1, 1], [0, 0, 0]]),
            color_rgb: (0, 0, 100),
            i: 0,
            j: 0,
        }
    }
    pub fn new_s() -> Self {
        Self {
            kind: TetriminoKind::S,
            shape: TetriminoShape::ThreeByThree([[0, 1, 1], [1, 1, 0], [0, 0, 0]]),
            color_rgb: (0, 128, 0),
            i: 0,
            j: 0,
        }
    }

    pub fn new_z() -> Self {
        Self {
            kind: TetriminoKind::Z,
            shape: TetriminoShape::ThreeByThree([[1, 1, 0], [0, 1, 1], [0, 0, 0]]),
            color_rgb: (128, 0, 0),
            i: 0,
            j: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_o_shape_color_and_position() {
        let t = Tetrimino::new_o();
        assert_eq!(t.kind, TetriminoKind::O);
        match t.shape {
            TetriminoShape::TwoByTwo(s) => assert_eq!(s, [[1, 1], [1, 1]]),
            _ => panic!("O tetrimino has wrong shape variant"),
        }
        assert_eq!(t.color_rgb, (255, 255, 0));
        assert_eq!(t.i, 0);
        assert_eq!(t.j, 0);
    }

    #[test]
    fn test_new_i_shape() {
        let t = Tetrimino::new_i();
        assert_eq!(t.kind, TetriminoKind::I);
        match t.shape {
            TetriminoShape::FourByFour(s) => {
                assert_eq!(s[1], [1, 1, 1, 1]);
                // ensure other rows are zero as expected
                assert_eq!(s[0], [0, 0, 0, 0]);
                assert_eq!(s[2], [0, 0, 0, 0]);
                assert_eq!(s[3], [0, 0, 0, 0]);
            }
            _ => panic!("I tetrimino has wrong shape variant"),
        }
        assert_eq!(t.color_rgb, (0, 0, 255));
    }

    #[test]
    fn test_new_shapes_count_four_blocks() {
        let variants = vec![
            Tetrimino::new_t(),
            Tetrimino::new_l(),
            Tetrimino::new_j(),
            Tetrimino::new_s(),
            Tetrimino::new_z(),
        ];

        for t in variants {
            // Count the number of 1s in the shape; all tetriminos use either 3x3 or 4x4 or 2x2
            let count = match t.shape {
                TetriminoShape::ThreeByThree(s) => {
                    s.iter().flatten().copied().map(|v| v as u32).sum::<u32>()
                }
                TetriminoShape::FourByFour(s) => {
                    s.iter().flatten().copied().map(|v| v as u32).sum::<u32>()
                }
                TetriminoShape::TwoByTwo(s) => {
                    s.iter().flatten().copied().map(|v| v as u32).sum::<u32>()
                }
            };
            assert_eq!(count, 4, "tetrimino does not contain exactly 4 blocks");
        }
    }
}
