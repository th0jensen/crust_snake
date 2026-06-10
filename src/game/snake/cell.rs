use crate::structs::Vector2;

pub struct Cell {
    pub vec: Vector2,
    pub cell_type: CellType,
}

impl Cell {
    pub unsafe fn new(vec: Vector2, cell_type: CellType) -> Self {
        Self { vec, cell_type }
    }
}

pub unsafe fn get_row(cell: *mut Cell) -> *mut i32 {
    unsafe { &mut (*cell).vec.x }
}

pub unsafe fn get_col(cell: *mut Cell) -> *mut i32 {
    unsafe { &mut (*cell).vec.y }
}

pub unsafe fn get_cell_type(cell: *const Cell) -> CellType {
    unsafe { (*cell).cell_type }
}

pub unsafe fn set_cell_type(cell: *mut Cell, new: CellType) {
    unsafe { (*cell).cell_type = new }
}

#[derive(Clone, Copy, PartialEq)]
pub enum CellType {
    Empty,
    Food,
    Snake,
}
