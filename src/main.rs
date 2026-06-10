#![no_std]
#![no_main]

mod ffi;
mod game;
mod structs;
use crate::{
    ffi::{
        libc::printf,
        raylib::{
            BeginDrawing, ClearBackground, CloseWindow, Color, EndDrawing, InitWindow,
            SetConfigFlags, SetTargetFPS, WindowShouldClose,
        },
    },
    game::{
        game::{Game, update},
        graphics::{Graphics, draw_game_elements},
        keyboard::keyboard_listener,
    },
};

#[unsafe(no_mangle)]
unsafe extern "C" fn main() -> i32 {
    unsafe {
        printf(c"starting program...\n".as_ptr());

        SetConfigFlags(0x00000008);
        InitWindow(800, 600, c"Crusty Snake".as_ptr());
        SetTargetFPS(10);
        let mut game = Game::new();
        let mut gfx = Graphics::new();
        while !WindowShouldClose() {
            if keyboard_listener(&mut game) == true {
                break;
            }

            if !(*game).game_over {
                update(game);
            }

            BeginDrawing();
            ClearBackground(Color::new(30, 30, 30, 255));
            draw_game_elements(game, &mut gfx);
            EndDrawing();
        }
        printf(c"closing program...\n".as_ptr());
        Game::destroy(game);
        CloseWindow();
        return 0;
    }
}

use core::panic::PanicInfo;
#[panic_handler]
unsafe fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_eh_personality() {}
