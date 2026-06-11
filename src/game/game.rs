use core::mem::size_of;

use crate::{
    ffi::libc::{free, malloc},
    game::snake::{
        board::{generate_food, get_cells, Board},
        cell::{get_cell_type, get_col, get_row, Cell, CellType},
        check_collision, get_head, move_snake, Snake,
    },
    println,
    structs::Vector2,
};

#[derive(Copy, Clone)]
pub struct Game {
    pub score: i32,
    pub snake: *mut Snake,
    pub board: *mut Board,
    pub direction: Direction,
    pub game_over: bool,
}

impl Game {
    pub unsafe fn new() -> *mut Self {
        let start_col = 800 / 20;
        let start_row = 600 / 20;

        let game_ptr = malloc(size_of::<Game>());
        let board_ptr = malloc(size_of::<Board>());
        let snake_ptr = malloc(size_of::<Snake>());

        *board_ptr = Board::new(start_row, start_col);
        let start_pos = Vector2::new(start_row / 2, start_col / 2);
        *snake_ptr = Snake::new(start_pos);

        generate_food(board_ptr, snake_ptr);

        *game_ptr = Self {
            score: 0,
            snake: snake_ptr,
            board: board_ptr,
            direction: Direction::None,
            game_over: false,
        };

        game_ptr
    }

    pub unsafe fn destroy(game: *mut Self) {
        if game.is_null() {
            return;
        }

        Snake::destroy((*game).snake);
        Board::destroy((*game).board);
        free(game)
    }
}

pub unsafe fn get_score(game: *mut Game) -> i32 {
    (*game).score
}

pub unsafe fn increment_score(game: *mut Game) {
    (*game).score += 1
}

pub unsafe fn get_snake(game: *mut Game) -> *mut Snake {
    (*game).snake
}

pub unsafe fn get_board(game: *mut Game) -> *mut Board {
    (*game).board
}

pub unsafe fn get_game_over(game: *mut Game) -> bool {
    (*game).game_over
}

pub unsafe fn set_game_over(game: *mut Game, bool: bool) {
    println!("score: %d", get_score(game));
    (*game).game_over = bool
}

pub unsafe fn get_direction(game: *mut Game) -> Direction {
    (*game).direction
}

pub unsafe fn set_direction(game: *mut Game, dir: Direction) {
    (*game).direction = dir
}

pub unsafe fn update(game: *mut Game) {
    if !get_game_over(game) {
        if get_direction(game) != Direction::None {
            let next_cell = get_next_cell(game, get_head(get_snake(game)));
            if check_collision(get_snake(game), next_cell) {
                set_direction(game, Direction::None);
                set_game_over(game, true);
            } else {
                let was_food = get_cell_type(next_cell) == CellType::Food;
                move_snake((*game).snake, (*game).board, next_cell, was_food);

                if was_food {
                    increment_score(game);
                    generate_food(get_board(game), get_snake(game));
                }
            }
        }
    }
}

pub unsafe fn get_next_cell(game: *mut Game, current_pos: *mut Cell) -> *mut Cell {
    let mut row = *get_row(current_pos);
    let mut col = *get_col(current_pos);
    let direction = get_direction(game);

    match direction {
        Direction::Right => col += 1,
        Direction::Left => col -= 1,
        Direction::Up => row -= 1,
        Direction::Down => row += 1,
        Direction::None => {}
    }

    if row < 0 {
        row = get_board(game).read().row_count - 1;
    } else if row >= get_board(game).read().row_count {
        row = 0;
    }

    if col < 0 {
        col = get_board(game).read().col_count - 1;
    } else if col >= get_board(game).read().col_count {
        col = 0;
    }

    let outer = get_cells((*game).board);
    let inner = (*outer).items.add(row as usize);
    let next = (*inner).items.add(col as usize);
    return next;
}

#[derive(Copy, Clone, PartialEq)]
pub enum Direction {
    None = 0,
    Right = 1,
    Left = -1,
    Up = 2,
    Down = -2,
}
