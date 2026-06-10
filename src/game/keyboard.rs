use crate::{
    ffi::raylib::{IsKeyPressed, Keyboard},
    game::game::{Direction, Game},
};

pub unsafe fn keyboard_listener(game: *mut *mut Game) -> bool {
    unsafe {
        if !(*(*game)).game_over {
            if IsKeyPressed(Keyboard::KeyW) && (*(*game)).direction != Direction::Down {
                (*(*game)).direction = Direction::Up;
            } else if IsKeyPressed(Keyboard::KeyA) && (*(*game)).direction != Direction::Right {
                (*(*game)).direction = Direction::Left;
            } else if IsKeyPressed(Keyboard::KeyS) && (*(*game)).direction != Direction::Up {
                (*(*game)).direction = Direction::Down;
            } else if IsKeyPressed(Keyboard::KeyD) && (*(*game)).direction != Direction::Left {
                (*(*game)).direction = Direction::Right;
            }
        }

        if IsKeyPressed(Keyboard::KeyEnter) {
            Game::destroy(*game);
            *game = Game::new()
        }

        if IsKeyPressed(Keyboard::KeyEscape) {
            return true;
        }
        false
    }
}
