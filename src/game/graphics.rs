use crate::{
    ffi::raylib::{Color, DrawRectangle, DrawText, TextFormat},
    game::{
        game::{Game, get_board, get_score, get_snake},
        snake::{
            board::get_cells,
            cell::{CellType, get_cell_type, get_col, get_row},
            get_snake_cells,
        },
    },
};

pub struct Graphics {
    pub colors: ColorSet,
}

impl Graphics {
    pub unsafe fn new() -> Self {
        unsafe {
            Self {
                colors: ColorSet::new(),
            }
        }
    }
}

pub unsafe fn draw_game_elements(game: *mut Game, gfx: *const Graphics) {
    unsafe {
        // Draw snake
        let snake_parts = get_snake_cells(get_snake(game)).read();
        for i in 0..snake_parts.count {
            let (row, col) = (
                get_row(snake_parts.items.add(i)),
                get_col(snake_parts.items.add(i)),
            );
            DrawRectangle(*col * 20, *row * 20, 19, 19, gfx.read().colors.snake);
        }

        // Draw food
        let cells = get_cells(get_board(game)).read();
        for i in 0..cells.count {
            let inner_array = &cells.items.add(i).read();
            for j in 0..inner_array.count {
                let cell = inner_array.items.add(j);
                if get_cell_type(cell) == CellType::Food {
                    DrawRectangle(
                        (j * 20) as i32,
                        (i * 20) as i32,
                        19,
                        19,
                        gfx.read().colors.food,
                    );
                }
            }
        }

        // Draw score
        let score = get_score(game);
        let color = Color {
            r: 255,
            g: 255,
            b: 255,
            a: 255,
        };
        DrawText(TextFormat(c"Score: %i".as_ptr(), score), 0, 0, 32, color);
    }
}

pub struct ColorSet {
    snake: Color,
    food: Color,
}

impl ColorSet {
    pub unsafe fn new() -> Self {
        unsafe {
            Self {
                snake: Color::new(0, 255, 0, 255),
                food: Color::new(255, 0, 0, 255),
            }
        }
    }
}
