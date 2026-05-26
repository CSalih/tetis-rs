//! # Interface
//!
//! Contains the logic of the user interface.
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::render::WindowCanvas;
use std::time::Duration;

use crate::game::tetriminos::{Tetrimino, TetriminoShape};
use crate::game::{Game, MATRIX_CELL_DIMENSION, MATRIX_ROW_DIMENSION};

const WINDOW_WIDTH: u32 = 600;
const WINDOW_HEIGHT: u32 = 800;
const CELL_SIZE: u32 = 28;

const COLOR_BG_WINDOW: Color = Color::RGB(155, 155, 155);
const COLOR_BG_CELL: Color = Color::RGB(255, 255, 255);
const COLOR_FG_CELL: Color = Color::RGB(128, 128, 128);

pub struct SDLUserInterface {
    engine: Game,
}

impl SDLUserInterface {
    pub fn new(engine: Game) -> Self {
        SDLUserInterface { engine }
    }

    pub fn run(&mut self) {
        let sdl_context = sdl2::init().unwrap();
        let video_subsystem = sdl_context.video().unwrap();

        let window = video_subsystem
            .window("Tetris (csav4645)", WINDOW_WIDTH, WINDOW_HEIGHT)
            .position_centered()
            .build()
            .unwrap();

        let mut canvas = window.into_canvas().build().unwrap();

        self.engine.start();

        let mut event_pump = sdl_context.event_pump().unwrap();
        'running: loop {
            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit { .. }
                    | Event::KeyDown {
                        keycode: Some(Keycode::Escape),
                        ..
                    } => break 'running,
                    Event::KeyDown {
                        keycode: Some(Keycode::Left),
                        ..
                    } => {
                        self.engine.move_left();
                    }
                    Event::KeyDown {
                        keycode: Some(Keycode::Right),
                        ..
                    } => {
                        self.engine.move_right();
                    }
                    Event::KeyDown {
                        keycode: Some(Keycode::Down),
                        ..
                    } => {
                        self.engine.move_down();
                    }
                    Event::KeyDown {
                        keycode: Some(Keycode::Up),
                        ..
                    } => {
                        self.engine.rotate();
                    }
                    Event::KeyDown {
                        keycode: Some(Keycode::Space),
                        ..
                    } => {
                        self.engine.hard_drop();
                    }
                    _ => {}
                }
            }

            self.engine.update();
            if self.engine.is_game_over() {
                self.draw_game_over(&mut canvas);
            } else {
                self.draw_game(&mut canvas);
            }

            ::std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn draw_game(&self, renderer: &mut WindowCanvas) {
        renderer.set_draw_color(COLOR_BG_WINDOW);
        renderer.clear();

        let matrix_width = CELL_SIZE * MATRIX_CELL_DIMENSION as u32;
        let matrix_height = CELL_SIZE * MATRIX_ROW_DIMENSION as u32;

        let (w, h) = renderer.output_size().unwrap();
        let center_x = ((w) / 2) as i32;
        let center_y = ((h) / 2) as i32;

        let matrix_x_offset: i32 = center_x - (matrix_width as i32 / 2);
        let matrix_y_offset: i32 = center_y - (matrix_height as i32 / 2);

        // Draw box for matrix
        renderer.set_draw_color(COLOR_BG_CELL);
        renderer
            .fill_rect(sdl2::rect::Rect::new(
                matrix_x_offset,
                matrix_y_offset,
                matrix_width,
                matrix_height,
            ))
            .expect("Rendering target should draw");

        // Draw cells
        let grid = self.engine.grid();
        for (row_index, row) in grid.iter().enumerate() {
            for (cell_index, column) in row.iter().enumerate() {
                let cell_x: i32 = matrix_x_offset + (CELL_SIZE * cell_index as u32) as i32;
                let cell_y: i32 = matrix_y_offset + (CELL_SIZE * row_index as u32) as i32;

                let rect = sdl2::rect::Rect::new(cell_x, cell_y, CELL_SIZE, CELL_SIZE);

                if let Some(color_rbg) = column {
                    let color = Color::RGB(color_rbg.0, color_rbg.1, color_rbg.2);
                    renderer.set_draw_color(color);
                    renderer
                        .fill_rect(rect)
                        .expect("Rendering target should draw");
                    renderer.set_draw_color(COLOR_FG_CELL);
                    renderer
                        .draw_rect(rect)
                        .expect("Rendering target should draw");
                } else {
                    renderer.set_draw_color(COLOR_FG_CELL);
                    renderer
                        .draw_rect(rect)
                        .expect("Rendering target should draw");
                }
            }
        }

        // Draw next queue
        let start_x = matrix_x_offset + (matrix_width + CELL_SIZE) as i32;
        let start_y = matrix_y_offset;
        renderer.set_draw_color(COLOR_BG_CELL);
        let tetrimino = self.engine.next_tetrimino();
        let multiplier = match tetrimino.shape {
            TetriminoShape::TwoByTwo(_) => 2,
            TetriminoShape::ThreeByThree(_) => 3,
            TetriminoShape::FourByFour(_) => 4,
        };
        renderer
            .draw_rect(sdl2::rect::Rect::new(
                start_x,
                start_y,
                CELL_SIZE * multiplier,
                CELL_SIZE * multiplier,
            ))
            .expect("Rendering target should draw");
        self.render_tetrimino(renderer, tetrimino, start_x, start_y);

        // Draw current terimio position
        let tetrimino = self.engine.current_tetrimino();
        let x = matrix_x_offset + (CELL_SIZE as i32 * tetrimino.i as i32);
        let y = matrix_y_offset + (CELL_SIZE as i32 * tetrimino.j as i32);

        self.render_tetrimino(renderer, tetrimino, x, y);

        renderer.present();
    }

    fn draw_game_over(&self, renderer: &mut WindowCanvas) {
        let (w, h) = renderer.output_size().unwrap();
        let overlay_width = 300;
        let overlay_height = 100;
        let x = (w as i32 - overlay_width) / 2;
        let y = (h as i32 - overlay_height) / 2;

        // TODO: Load fonts and write "GAME OVER" text
        renderer.set_draw_color(Color::RGBA(0, 0, 0, 200));
        renderer
            .fill_rect(sdl2::rect::Rect::new(
                x,
                y,
                overlay_width as u32,
                overlay_height as u32,
            ))
            .expect("Rendering target should draw");

        renderer.set_draw_color(Color::RGB(255, 0, 0));
        renderer
            .draw_rect(sdl2::rect::Rect::new(
                x,
                y,
                overlay_width as u32,
                overlay_height as u32,
            ))
            .expect("Rendering target should draw");

        renderer.present();
    }

    fn render_tetrimino(&self, renderer: &mut WindowCanvas, tetrimino: &Tetrimino, x: i32, y: i32) {
        let color = Color::RGB(
            tetrimino.color_rgb.0,
            tetrimino.color_rgb.1,
            tetrimino.color_rgb.2,
        );
        renderer.set_draw_color(color);
        match tetrimino.shape {
            TetriminoShape::TwoByTwo(shape) => {
                for (row_index, row) in shape.iter().enumerate() {
                    for (column_index, column) in row.iter().enumerate() {
                        if *column == 1 {
                            let rect = sdl2::rect::Rect::new(
                                x + (CELL_SIZE * column_index as u32) as i32,
                                y + (CELL_SIZE * row_index as u32) as i32,
                                CELL_SIZE,
                                CELL_SIZE,
                            );
                            renderer.set_draw_color(color);
                            renderer
                                .fill_rect(rect)
                                .expect("Rendering target should draw");
                            renderer.set_draw_color(COLOR_FG_CELL);
                            renderer
                                .draw_rect(rect)
                                .expect("Rendering target should draw");
                        }
                    }
                }
            }
            TetriminoShape::ThreeByThree(shape) => {
                for (row_index, row) in shape.iter().enumerate() {
                    for (column_index, column) in row.iter().enumerate() {
                        if *column == 1 {
                            let rect = sdl2::rect::Rect::new(
                                x + (CELL_SIZE * column_index as u32) as i32,
                                y + (CELL_SIZE * row_index as u32) as i32,
                                CELL_SIZE,
                                CELL_SIZE,
                            );

                            renderer.set_draw_color(color);
                            renderer
                                .fill_rect(rect)
                                .expect("Rendering target should draw");
                            renderer.set_draw_color(COLOR_FG_CELL);
                            renderer
                                .draw_rect(rect)
                                .expect("Rendering target should draw");
                        }
                    }
                }
            }
            TetriminoShape::FourByFour(shape) => {
                for (row_index, row) in shape.iter().enumerate() {
                    for (column_index, column) in row.iter().enumerate() {
                        if *column == 1 {
                            let rect = sdl2::rect::Rect::new(
                                x + (CELL_SIZE * column_index as u32) as i32,
                                y + (CELL_SIZE * row_index as u32) as i32,
                                CELL_SIZE,
                                CELL_SIZE,
                            );

                            renderer.set_draw_color(color);
                            renderer
                                .fill_rect(rect)
                                .expect("Rendering target should draw");
                            renderer.set_draw_color(COLOR_FG_CELL);
                            renderer
                                .draw_rect(rect)
                                .expect("Rendering target should draw");
                        }
                    }
                }
            }
        }
    }
}
