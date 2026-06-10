use core::ptr::read;

use crate::{
    ffi::libc::free_mut,
    game::snake::{
        board::{Board, get_cells},
        cell::{Cell, CellType, get_col, get_row, set_cell_type},
    },
    structs::{Array, Vector2, pop, push},
};

pub struct Snake {
    pub head: usize,
    pub cells: Array<Cell>,
}

impl Snake {
    pub unsafe fn new(vec: Vector2) -> Self {
        unsafe {
            let mut cells: Array<Cell> = Array::new();
            let head = Cell::new(vec, CellType::Snake);
            push(&mut cells, head);
            Self { head: 0, cells }
        }
    }

    pub unsafe fn destroy(snake: *mut Self) {
        unsafe {
            if snake.is_null() {
                return;
            }

            Array::destroy(&mut (*snake).cells);
            free_mut(snake);
        }
    }
}

pub unsafe fn move_snake(snk: *mut Snake, brd: *mut Board, next: *mut Cell, grow: bool) {
    unsafe {
        if !grow {
            let tail = pop(&mut (*snk).cells);
            let tail_row = tail.vec.x as usize;
            let tail_col = tail.vec.y as usize;
            let board_tail = (*(*get_cells(brd)).items.add(tail_row)).items.add(tail_col);

            set_cell_type(board_tail, CellType::Empty);
        }

        set_cell_type(next, CellType::Snake);
        push(&mut (*snk).cells, read(next))
    }
}

pub unsafe fn check_collision(snk: *mut Snake, next: *mut Cell) -> bool {
    unsafe {
        let snake_parts = get_snake_cells(&mut (*snk));
        if snake_parts.is_null() || (*snake_parts).items.is_null() {
            return false;
        }

        for i in 0..(*snake_parts).count {
            let cell = (*snake_parts).items.add(i);
            if *get_row(cell) == *get_row(next) && *get_col(cell) == *get_col(next) {
                return true;
            }
        }

        return false;
    }
}

pub unsafe fn get_head(snk: *const Snake) -> *mut Cell {
    unsafe { (*snk).cells.items.add((*snk).head) }
}

pub unsafe fn get_snake_cells(snk: *const Snake) -> *const Array<Cell> {
    unsafe { &(*snk).cells }
}
