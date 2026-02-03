//day 1 challenge

use macroquad::prelude::*;
use macroquad::rand::gen_range;

// Game state enum
enum GameState {
    Playing,
    GameOver,

}

struct Player {
    x: f32,
    y: f32,
    size: f32,
    speed: f32,
}

struct Enemy {
    x: f32,
    y: f32,
    size: f32,
    speed: f32,
}

impl Enemy {
    fn new() -> Self {
        Self {
            x: gen_range(0.0, screen_width() - 30.0),
            y: -30.0,
            size: 30.0,
            speed: gen_range(100.0, 300.0),
        }
    }
}

fn detect_collision(px: f32, py: f32, psize: f32, ex: f32, ey: f32, esize: f32) -> bool {
    px < ex + esize && px + psize > ex && py < ey + esize && py + psize > ey
}

fn draw_text_centered(text: &str, y: f32, font_size: u16, color: Color) {
    let dims = measure_text(text, None, font_size, 1.0);
    let x = (screen_width() - dims.width) / 2.0;
    draw_text(text, x, y, font_size as f32, color);
}


#[macroquad::main("Dodge Game")]
async fn main() {
    let mut player = Player {
        x: 400.0,
        y: 300.0,
        size: 40.0,
        speed: 300.0,
    };
    let mut enemies: Vec<Enemy> = Vec::new();
    let mut spawn_timer = 0.0;
    let mut score: i32 = 0;
    let mut state = GameState::Playing;  // Track game state

'game_loop : loop {
        match state {
            GameState::Playing => {
                let dt = get_frame_time();

                // Player movement
                if (is_key_down(KeyCode::W) || is_key_down(KeyCode::Up)) && player.y > 0.0 {
                    player.y -= player.speed * dt;
                }
                if (is_key_down(KeyCode::A) || is_key_down(KeyCode::Left)) && player.x > 0.0 {
                    player.x -= player.speed * dt;
                }
                if (is_key_down(KeyCode::D) || is_key_down(KeyCode::Right)) && player.x < screen_width() - player.size {
                    player.x += player.speed * dt;
                }
                if (is_key_down(KeyCode::S) || is_key_down(KeyCode::Down)) && player.y < screen_height() - player.size {
                    player.y += player.speed * dt;
                }

                // Spawn enemies
                spawn_timer += dt;
                if spawn_timer > 0.8 {
                    enemies.push(Enemy::new());
                    spawn_timer = 0.0;
                }

                // Move enemies
                for enemy in &mut enemies {
                    enemy.y += enemy.speed * dt;
                }

                // Remove off-screen enemies and score
                let before = enemies.len();
                enemies.retain(|e| e.y < screen_height());
                score += (before - enemies.len()) as i32;

                // Check collisions
                for enemy in &enemies {
                    if detect_collision(player.x, player.y, player.size, enemy.x, enemy.y, enemy.size) {
                        state = GameState::GameOver;  // Switch state, don't break!
                    }
                }

                // Draw
                clear_background(Color::from_rgba(30, 30, 46, 255));
                draw_rectangle(player.x, player.y, player.size, player.size, YELLOW);
                for enemy in &enemies {
                    draw_rectangle(enemy.x, enemy.y, enemy.size, enemy.size, RED);
                }
                draw_text(&format!("Score: {}", score), 20.0, 30.0, 32.0, WHITE);
            }

           GameState::GameOver => {
    clear_background(Color::from_rgba(30, 30, 46, 255));

    draw_text_centered(
        "GAME OVER",
        screen_height() / 2.0 - 40.0,
        64,
        RED,
    );

    draw_text_centered(
        &format!("Score: {}", score),
        screen_height() / 2.0 + 10.0,
        32,
        WHITE,
    );

    draw_text_centered(
        "Press R to restart or press ESC to quit",
        screen_height() / 2.0 + 50.0,
        24,
        WHITE,
    );

    if is_key_pressed(KeyCode::R) {
        enemies.clear();
        player.x = 400.0;
        player.y = 300.0;
        score = 0;
        spawn_timer = 0.0;
        state = GameState::Playing;
    }

        if is_key_pressed(KeyCode::Escape) {
            break 'game_loop;
        }
    }

    }

        next_frame().await
    }
}