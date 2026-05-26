//! # Game
//!
//! Contains the logic of the game logic.

use crate::game::tetriminos::{RGB, Tetrimino, TetriminoShape};
use rand::seq::SliceRandom;
use std::ops::Sub;

pub mod tetriminos;

pub const MATRIX_CELL_DIMENSION: i8 = 10;
pub const MATRIX_ROW_DIMENSION: i8 = 20;

type Grid = [[Option<(u8, u8, u8)>; MATRIX_CELL_DIMENSION as usize]; MATRIX_ROW_DIMENSION as usize];
pub struct Game {
    level: u8,
    next_queue: Vec<Tetrimino>,
    current_tetrimino: Option<Tetrimino>,
    last_update: std::time::Instant,
    grid: Grid,
    is_game_over: bool,
}

impl Default for Game {
    fn default() -> Self {
        Game {
            level: 1,
            next_queue: Game::generate_tetriminos(),
            current_tetrimino: None,
            last_update: std::time::Instant::now(),
            grid: [[None; MATRIX_CELL_DIMENSION as usize]; MATRIX_ROW_DIMENSION as usize],
            is_game_over: false,
        }
    }
}

impl Game {
    pub fn start(&mut self) {
        if let Some(mut tetrimino) = self.next_queue.pop() {
            let (i, j) = tetrimino.starting_position();
            tetrimino.i = i;
            tetrimino.j = j;

            self.current_tetrimino = Some(tetrimino);
        }
    }

    pub fn update(&mut self) {
        if self.is_game_over {
            return;
        }
        let drop_speed: f32 = self.calculate_drop_speed_seconds(self.level);
        if self.last_update.elapsed().as_secs_f32() < drop_speed {
            return;
        }
        self.last_update = std::time::Instant::now();

        self.normal_drop();
    }

    pub fn current_tetrimino(&self) -> &Tetrimino {
        self.current_tetrimino.as_ref().unwrap()
    }

    pub fn next_tetrimino(&self) -> &Tetrimino {
        self.next_queue.last().unwrap()
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    pub fn is_game_over(&self) -> bool {
        self.is_game_over
    }

    /// Returns the current level of the game.
    ///
    /// TODO: Level is between 1 and 15, but not supported yet
    pub fn level(&self) -> u8 {
        assert!(self.level >= 1, "Level must be greater than 0");
        assert!(self.level <= 15, "Level must be less than 16");
        1
    }

    pub fn move_left(&mut self) {
        if let Some(tetrimino) = &self.current_tetrimino
            && self.collides(tetrimino, tetrimino.i - 1, tetrimino.j)
        {
            return;
        }
        if let Some(tetrimino) = &mut self.current_tetrimino {
            tetrimino.i -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if let Some(tetrimino) = &self.current_tetrimino
            && self.collides(tetrimino, tetrimino.i + 1, tetrimino.j)
        {
            return;
        }
        if let Some(tetrimino) = &mut self.current_tetrimino {
            tetrimino.i += 1;
        }
    }

    pub fn move_down(&mut self) {
        // TODO: Implement soft drop based on drop speed
        self.normal_drop()
    }

    pub fn rotate(&mut self) {
        if let Some(tetrimino) = self.current_tetrimino.clone() {
            let mut rotated = tetrimino.clone();
            match rotated.shape {
                TetriminoShape::TwoByTwo(_) => return, // O doesn't rotate
                TetriminoShape::ThreeByThree(shape) => {
                    let mut new_shape = [[0; 3]; 3];
                    for r in 0..3 {
                        for c in 0..3 {
                            new_shape[c][2 - r] = shape[r][c];
                        }
                    }
                    rotated.shape = TetriminoShape::ThreeByThree(new_shape);
                }
                TetriminoShape::FourByFour(shape) => {
                    let mut new_shape = [[0; 4]; 4];
                    for r in 0..4 {
                        for c in 0..4 {
                            new_shape[c][3 - r] = shape[r][c];
                        }
                    }
                    rotated.shape = TetriminoShape::FourByFour(new_shape);
                }
            }
            if !self.collides(&rotated, rotated.i, rotated.j) {
                self.current_tetrimino = Some(rotated);
            }
        }
    }

    fn normal_drop(&mut self) {
        let Some(tetrimino) = &self.current_tetrimino else {
            return;
        };

        if self.collides(tetrimino, tetrimino.i, tetrimino.j + 1) {
            self.lock_tetrimino(tetrimino.clone());
            self.spawn_tetrimino();

            return;
        }

        if let Some(t) = &mut self.current_tetrimino {
            t.j += 1;
        }
    }

    pub fn hard_drop(&mut self) {
        let Some(tetrimino) = &self.current_tetrimino else {
            return;
        };

        let mut drops = 0;
        while !self.collides(tetrimino, tetrimino.i, tetrimino.j + drops + 1)
            && drops < MATRIX_ROW_DIMENSION
        {
            drops += 1;
        }

        if let Some(t) = &mut self.current_tetrimino {
            t.j += drops;
        }

        self.schedule_next_update();
    }

    fn collides(&self, tetrimino: &Tetrimino, new_i: i8, new_j: i8) -> bool {
        match &tetrimino.shape {
            TetriminoShape::TwoByTwo(shape) => self.collides_shape(shape, new_i, new_j),
            TetriminoShape::ThreeByThree(shape) => self.collides_shape(shape, new_i, new_j),
            TetriminoShape::FourByFour(shape) => self.collides_shape(shape, new_i, new_j),
        }
    }

    fn collides_shape<const N: usize>(&self, shape: &[[u8; N]; N], new_i: i8, new_j: i8) -> bool {
        for (row_index, row) in shape.iter().enumerate() {
            for (column_index, column) in row.iter().enumerate() {
                if *column == 1 {
                    let grid_i = new_i + column_index as i8;
                    let grid_j = new_j + row_index as i8;

                    if !(0..MATRIX_CELL_DIMENSION).contains(&grid_i)
                        || grid_j >= MATRIX_ROW_DIMENSION
                    {
                        return true;
                    }
                    if grid_j >= 0 && self.grid[grid_j as usize][grid_i as usize].is_some() {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn lock_tetrimino(&mut self, tetrimino: Tetrimino) {
        let color = tetrimino.color_rgb;
        let i = tetrimino.i;
        let j = tetrimino.j;

        match &tetrimino.shape {
            TetriminoShape::TwoByTwo(shape) => self.lock_shape(shape, i, j, color),
            TetriminoShape::ThreeByThree(shape) => self.lock_shape(shape, i, j, color),
            TetriminoShape::FourByFour(shape) => self.lock_shape(shape, i, j, color),
        }

        self.clear_lines();
    }

    fn lock_shape<const N: usize>(
        &mut self,
        shape: &[[u8; N]; N],
        origin_i: i8,
        origin_j: i8,
        color: RGB,
    ) {
        for (row_index, row) in shape.iter().enumerate() {
            for (column_index, column) in row.iter().enumerate() {
                if *column == 1 {
                    let grid_i = origin_i + column_index as i8;
                    let grid_j = origin_j + row_index as i8;

                    if (0..MATRIX_ROW_DIMENSION).contains(&grid_j)
                        && (0..MATRIX_CELL_DIMENSION).contains(&grid_i)
                    {
                        self.grid[grid_j as usize][grid_i as usize] = Some(color);
                    } else {
                        self.is_game_over = true;
                    }
                }
            }
        }
    }

    fn clear_lines(&mut self) {
        for row_index in (0..MATRIX_ROW_DIMENSION as usize).rev() {
            let mut need_clear_line = true;
            for column_index in 0..MATRIX_CELL_DIMENSION as usize {
                if self.grid[row_index][column_index].is_none() {
                    need_clear_line = false;
                    break;
                }
            }
            if need_clear_line {
                for r2 in (1..=row_index).rev() {
                    self.grid[r2] = self.grid[r2 - 1];
                }
                self.grid[0] = [None; MATRIX_CELL_DIMENSION as usize];
                self.clear_lines(); // Check again for the same line index
                return;
            }
        }
    }

    fn spawn_tetrimino(&mut self) {
        if let Some(mut tetrimino) = self.next_queue.pop() {
            let (i, j) = tetrimino.starting_position();
            tetrimino.i = i;
            tetrimino.j = j;

            if self.collides(&tetrimino, i, j) || self.collides(&tetrimino, i, j + 1) {
                self.is_game_over = true;
            }

            self.current_tetrimino = Some(tetrimino);
        }
        if self.next_queue.is_empty() {
            self.next_queue = Game::generate_tetriminos();
        }
    }

    /// Forces update on the next update cycle.
    fn schedule_next_update(&mut self) {
        self.last_update = std::time::Instant::now().sub(std::time::Duration::from_secs_f32(10.0));
    }

    /// Tetris uses a “bag” system to determine the sequence of Tetriminos that appear during game
    /// play. This system allows for equal distribution among the seven Tetriminos.
    ///
    /// The seven different Tetriminos are placed into a virtual bag, then shuffled into a random order.
    /// This order is the sequence that the bag “feeds” the Next Queue. Every time a new Tetrimino is
    /// generated and starts its fall within the Matrix, the Tetrimino at the front of the line in the bag is
    /// placed at the end of the Next Queue, pushing all Tetriminos in the Next Queue forward by one.
    /// The bag is refilled and reshuffled once it is empty.
    fn generate_tetriminos() -> Vec<Tetrimino> {
        let mut virtual_bag = vec![
            Tetrimino::new_o(),
            Tetrimino::new_i(),
            Tetrimino::new_t(),
            Tetrimino::new_l(),
            Tetrimino::new_j(),
            Tetrimino::new_s(),
            Tetrimino::new_z(),
        ];

        let mut rng = rand::rng();
        virtual_bag.shuffle(&mut rng);

        virtual_bag
    }

    /// Once a Tetrimino is generated, it immediately drops one row (if no existing Block is in its path).
    /// From here, it begins its descent to the bottom of the Matrix. The Tetrimino will fall at its normal
    /// Fall Speed whether or not it is being manipulated by the player. The normal Fall Speed is defined here
    /// to be the time it takes a Tetrimino to fall by one line. The current level of the game determines
    /// the normal Fall Speed.
    fn calculate_drop_speed_seconds(&self, level: u8) -> f32 {
        (0.8 - ((level - 1) as f32 * 0.007)).powf((level - 1) as f32)
    }
}

impl Tetrimino {
    /// Tetriminos are all generated North Facing (just as they appear in the Next Queue) on the 21st
    /// and 22nd rows, just above the Skyline. There are 10 cells across the Matrix, and every Tetrimino
    /// that is three Minos wide is generated on the 4th cell across and stretches to the 6th. This
    /// includes the T-Tetrimino, L-Tetrimino, J-Tetrimino, S-Tetrimino and Z-Tetrimino. The I-Tetrimino and
    /// O-Tetrimino are exactly centered at generation. The I-Tetrimino is generated on the 21st row
    /// (not 22nd), stretching from the 4th to 7th cells. The O-Tetrimino is generated on the 5th and
    /// 6th cell.
    pub fn starting_position(&self) -> (i8, i8) {
        match self.shape {
            TetriminoShape::ThreeByThree(_) => ((MATRIX_CELL_DIMENSION / 2) - 2, -2),
            TetriminoShape::FourByFour(_) => ((MATRIX_CELL_DIMENSION / 2) - 2, -2),
            TetriminoShape::TwoByTwo(_) => ((MATRIX_CELL_DIMENSION / 2) - 1, -2),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_default_starts_with_queue_and_no_current() {
        let g = Game::default();
        assert!(
            !g.next_queue.is_empty(),
            "Next queue should be prefilled on default"
        );
        assert!(
            g.current_tetrimino.is_none(),
            "No current tetrimino before start"
        );
    }

    #[test]
    fn starting_position_for_three_by_three_is_centered() {
        let t = Tetrimino::new_t();
        let (i, j) = t.starting_position();
        let expected_i = (MATRIX_CELL_DIMENSION / 2) - 2;
        assert_eq!(
            i, expected_i,
            "Expected T tetrimino to spawn centered horizontally"
        );
        assert_eq!(
            j, -2,
            "Expected T tetrimino to spawn just above the visible matrix"
        );
    }

    #[test]
    fn hard_drop_moves_tetrimino_down() {
        let mut g = Game::default();
        // place a tetrimino in current so hard_drop has an effect
        g.current_tetrimino = Some(g.next_queue.pop().unwrap());

        let before_j = g.current_tetrimino().j;
        g.hard_drop();
        let after_j = g.current_tetrimino().j;

        assert!(
            after_j >= before_j,
            "hard_drop should not move tetrimino up (before: {}, after: {})",
            before_j,
            after_j
        );
    }

    #[test]
    fn initial_level_is_one() {
        let g = Game::default();

        assert_eq!(g.level, 1, "Expected Game::level() to be level 1");
    }

    #[test]
    #[should_panic(expected = "Level must be greater than 0")]
    fn level_method_panics_on_invalid_level() {
        let mut g = Game::default();

        // Level isn't supported yet, so changing it will panic
        g.level = 0;
        g.level();
    }
}
