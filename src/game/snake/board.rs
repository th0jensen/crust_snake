use crate::{
    ffi::libc::{free, rand},
    game::snake::{
        cell::{set_cell_type, Cell, CellType},
        check_collision, Snake,
    },
    structs::{append, Array, Vector2},
};

#[derive(Copy, Clone)]
pub struct Board {
    pub row_count: i32,
    pub col_count: i32,
    pub cells: Array<Array<Cell>>,
}

impl Board {
    pub unsafe fn new(rows: i32, cols: i32) -> Self {
        let mut outer: Array<Array<Cell>> = Array::new();

        for r in 0..rows {
            let mut inner: Array<Cell> = Array::new();
            for c in 0..cols {
                let cell = Cell::new(Vector2::new(r, c), CellType::Empty);
                append(&mut inner, cell);
            }
            append(&mut outer, inner);
        }

        Self {
            row_count: rows,
            col_count: cols,
            cells: outer,
        }
    }

    pub unsafe fn destroy(board: *mut Self) {
        if board.is_null() {
            return;
        }

        for row in 0..(*board).cells.count {
            let inner = (*board).cells.items.add(row);
            Array::destroy(inner);
        }

        Array::destroy(&mut (*board).cells);
        free(board);
    }
}

pub unsafe fn get_cells(brd: *mut Board) -> *const Array<Array<Cell>> {
    &((*brd).cells)
}

pub unsafe fn generate_food(brd: *mut Board, snk: *mut Snake) {
    let mut row = 0;
    let mut col = 0;
    let mut is_occupied = true;

    while is_occupied {
        row = ((rand() as i32).abs() % (*brd).row_count) as usize;
        col = ((rand() as i32).abs() % (*brd).col_count) as usize;

        is_occupied = check_collision(snk, (*(*brd).cells.items.add(row)).items.add(col));
    }

    set_cell_type(
        (*(*brd).cells.items.add(row)).items.add(col),
        CellType::Food,
    );
}
