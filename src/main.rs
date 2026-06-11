#![no_std]
#![no_main]

mod ffi;
mod game;
mod structs;
use crate::{
    ffi::{
        libc::exit,
        raylib::{
            BeginDrawing, ClearBackground, CloseWindow, Color, EndDrawing, InitWindow,
            SetTargetFPS, WindowShouldClose,
        },
    },
    game::{
        game::{update, Game},
        graphics::{draw_game_elements, Graphics},
        keyboard::keyboard_listener,
    },
};

#[no_mangle]
unsafe extern "C" fn main() {
    println!("starting program...");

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
        ClearBackground(Color::new(0x18, 0x18, 0x18, 255));
        draw_game_elements(game, &mut gfx);
        EndDrawing();
    }
    println!("shutting down...");
    Game::destroy(game);
    CloseWindow();
    exit(0)
}

use core::panic::PanicInfo;
#[panic_handler]
unsafe fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_eh_personality() {}
