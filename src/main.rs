use macroquad::prelude::*;

const SCREEN_W: f32 = 1280.0;
const SCREEN_H: f32 = 720.0;
const PLAYER_RADIUS: f32 = 18.0;
const PLAYER_SPEED: f32 = 260.0;
const DASH_SPEED: f32 = 620.0;
const DASH_TIME: f32 = 0.12;
const DASH_COOLDOWN: f32 = 0.9;
const BULLET_SPEED: f32 = 760.0;
const BULLET_RADIUS: f32 = 5.0;
const ENEMY_RADIUS: f32 = 16.0;
const COIN_RADIUS: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GameState {
    Title,
    Playing,
    Paused,
    GameOver,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PowerUpKind {
    Health,
    RapidFire,
    Shield,
}

struct Player {
    pos: Vec2,
    vel: Vec2,
    health: i32,
    score: i32,
    shoot_cooldown: f32,
    dash_timer: f32,
    dash_cooldown: f32,
    invincible_timer: f32,
    rapid_fire_timer: f32,
    shield_timer: f32,
}

struct Enemy {
    pos: Vec2,
    vel: Vec2,
    speed: f32,
    radius: f32,
}

struct Bullet {
    pos: Vec2,
    vel: Vec2,
    life: f32,
}

struct Coin {
    pos: Vec2,
    bob_phase: f32,
}

struct PowerUp {
    pos: Vec2,
    kind: PowerUpKind,
    pulse: f32,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    color: Color,
    life: f32,
    size: f32,
}

struct Game {
    state: GameState,
    player: Player,
    enemies: Vec<Enemy>,
    bullets: Vec<Bullet>,
    coins: Vec<Coin>,
    powerups: Vec<PowerUp>,
    particles: Vec<Particle>,
    spawn_timer: f32,
    coin_timer: f32,
    powerup_timer: f32,
    danger_level: f32,
    time_alive: f32,
    screen_shake: f32,
    wave: i32,
}

#[macroquad::main("Neon Drift")]
async fn main() {
    request_new_screen_size(SCREEN_W, SCREEN_H);
    next_frame().await;

    let mut game = Game::new();

    loop {
        clear_background(Color::from_rgba(12, 14, 24, 255));
        game.update(get_frame_time());
        game.draw();
        next_frame().await;
    }
}

impl Game {
    fn new() -> Self {
        Self {
            state: GameState::Title,
            player: Player {
                pos: vec2(SCREEN_W * 0.5, SCREEN_H * 0.5),
                vel: Vec2::ZERO,
                health: 5,
                score: 0,
                shoot_cooldown: 0.0,
                dash_timer: 0.0,
                dash_cooldown: 0.0,
                invincible_timer: 0.0,
                rapid_fire_timer: 0.0,
                shield_timer: 0.0,
            },
            enemies: Vec::new(),
            bullets: Vec::new(),
            coins: Vec::new(),
            powerups: Vec::new(),
            particles: Vec::new(),
            spawn_timer: 0.0,
            coin_timer: 0.0,
            powerup_timer: 7.0,
            danger_level: 1.0,
            time_alive: 0.0,
            screen_shake: 0.0,
            wave: 1,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
        self.state = GameState::Playing;
    }

    fn update(&mut self, dt: f32) {
        match self.state {
            GameState::Title => {
                if is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left) {
                    self.reset();
                }
            }
            GameState::Paused => {
                if is_key_pressed(KeyCode::P) {
                    self.state = GameState::Playing;
                }
            }
            GameState::GameOver => {
                if is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left) {
                    self.reset();
                }
            }
            GameState::Playing => {
                if is_key_pressed(KeyCode::P) {
                    self.state = GameState::Paused;
                    return;
                }

                self.time_alive += dt;
                self.danger_level = 1.0 + self.time_alive * 0.045;
                self.wave = 1 + (self.time_alive / 20.0) as i32;

                self.update_player(dt);
                self.update_bullets(dt);
                self.update_enemies(dt);
                self.update_coins(dt);
                self.update_powerups(dt);
                self.update_particles(dt);
                self.spawn_things(dt);

                if self.player.invincible_timer > 0.0 {
                    self.player.invincible_timer -= dt;
                }
                if self.player.rapid_fire_timer > 0.0 {
                    self.player.rapid_fire_timer -= dt;
                }
                if self.player.shield_timer > 0.0 {
                    self.player.shield_timer -= dt;
                }
                if self.player.dash_cooldown > 0.0 {
                    self.player.dash_cooldown -= dt;
                }
                if self.screen_shake > 0.0 {
                    self.screen_shake -= dt * 4.0;
                }

                if self.player.health <= 0 {
                    self.state = GameState::GameOver;
                }
            }
        }
    }

    fn update_player(&mut self, dt: f32) {
        let mut dir = vec2(0.0, 0.0);
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir.x += 1.0;
        }

        if dir.length_squared() > 0.0 {
            dir = dir.normalize();
        }

        let mut speed = PLAYER_SPEED;
        if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
            speed *= 1.3;
        }

        if is_key_pressed(KeyCode::Space) && self.player.dash_cooldown <= 0.0 {
            self.player.dash_timer = DASH_TIME;
            self.player.dash_cooldown = DASH_COOLDOWN;
            self.screen_shake = 0.25;
            self.spawn_burst(self.player.pos, YELLOW, 18);
        }

        let dash_multiplier = if self.player.dash_timer > 0.0 {
            self.player.dash_timer -= dt;
            DASH_SPEED / PLAYER_SPEED
        } else {
            1.0
        };

        self.player.vel = dir * speed * dash_multiplier;
        self.player.pos += self.player.vel * dt;
        self.player.pos.x = self
            .player
            .pos
            .x
            .clamp(PLAYER_RADIUS, SCREEN_W - PLAYER_RADIUS);
        self.player.pos.y = self
            .player
            .pos
            .y
            .clamp(PLAYER_RADIUS, SCREEN_H - PLAYER_RADIUS);

        let fire_rate = if self.player.rapid_fire_timer > 0.0 {
            0.09
        } else {
            0.18
        };
        self.player.shoot_cooldown -= dt;
        if is_mouse_button_down(MouseButton::Left) && self.player.shoot_cooldown <= 0.0 {
            let (mx, my) = mouse_position();
            let aim = vec2(mx, my) - self.player.pos;
            if aim.length_squared() > 0.1 {
                let bullet_dir = aim.normalize();
                self.bullets.push(Bullet {
                    pos: self.player.pos + bullet_dir * (PLAYER_RADIUS + 4.0),
                    vel: bullet_dir * BULLET_SPEED,
                    life: 1.6,
                });
                self.spawn_burst(self.player.pos + bullet_dir * 20.0, ORANGE, 6);
                self.player.shoot_cooldown = fire_rate;
            }
        }
    }

    fn update_bullets(&mut self, dt: f32) {
        let mut bursts: Vec<(Vec2, Color, usize)> = Vec::new();

        for bullet in &mut self.bullets {
            bullet.pos += bullet.vel * dt;
            bullet.life -= dt;
        }

        for bullet in &mut self.bullets {
            for enemy in &mut self.enemies {
                if bullet.life <= 0.0 {
                    continue;
                }
                if bullet.pos.distance(enemy.pos) < BULLET_RADIUS + enemy.radius {
                    bullet.life = 0.0;
                    enemy.radius = 0.0;
                    self.player.score += 10;
                    self.screen_shake = self.screen_shake.max(0.12);
                    bursts.push((enemy.pos, RED, 14));
                }
            }
        }

        for (pos, color, count) in bursts {
            self.spawn_burst(pos, color, count);
        }

        self.bullets.retain(|b| {
            b.life > 0.0
                && b.pos.x > -50.0
                && b.pos.x < SCREEN_W + 50.0
                && b.pos.y > -50.0
                && b.pos.y < SCREEN_H + 50.0
        });
    }

    fn update_enemies(&mut self, dt: f32) {
        let mut bursts: Vec<(Vec2, Color, usize)> = Vec::new();

        for enemy in &mut self.enemies {
            let to_player = self.player.pos - enemy.pos;
            if to_player.length_squared() > 0.0 {
                enemy.vel = to_player.normalize() * enemy.speed;
            }
            enemy.pos += enemy.vel * dt;
        }

        let mut hit_player = false;
        for enemy in &mut self.enemies {
            if enemy.radius <= 0.0 {
                continue;
            }
            if enemy.pos.distance(self.player.pos) < enemy.radius + PLAYER_RADIUS {
                if self.player.invincible_timer <= 0.0 {
                    hit_player = true;
                    enemy.radius = 0.0;
                    bursts.push((self.player.pos, PINK, 16));
                }
            }
        }

        for (pos, color, count) in bursts {
            self.spawn_burst(pos, color, count);
        }

        if hit_player {
            if self.player.shield_timer > 0.0 {
                self.player.shield_timer = 0.0;
            } else {
                self.player.health -= 1;
                self.player.invincible_timer = 1.0;
                self.screen_shake = 0.3;
            }
        }

        self.enemies
            .retain(|e| e.radius > 0.0 && !offscreen(e.pos, 80.0));
    }

    fn update_coins(&mut self, dt: f32) {
        let mut bursts: Vec<(Vec2, Color, usize)> = Vec::new();

        for coin in &mut self.coins {
            coin.bob_phase += dt * 5.0;
            if coin.pos.distance(self.player.pos) < COIN_RADIUS + PLAYER_RADIUS {
                self.player.score += 25;
                bursts.push((coin.pos, GOLD, 10));
                coin.pos = vec2(-1000.0, -1000.0);
            }
        }

        for (pos, color, count) in bursts {
            self.spawn_burst(pos, color, count);
        }

        self.coins.retain(|c| c.pos.x > -500.0);
    }

    fn update_powerups(&mut self, dt: f32) {
        let mut bursts: Vec<(Vec2, Color, usize)> = Vec::new();

        for powerup in &mut self.powerups {
            powerup.pulse += dt * 6.0;
            if powerup.pos.distance(self.player.pos) < 18.0 + PLAYER_RADIUS {
                match powerup.kind {
                    PowerUpKind::Health => {
                        self.player.health = (self.player.health + 1).min(7);
                    }
                    PowerUpKind::RapidFire => {
                        self.player.rapid_fire_timer = 7.0;
                    }
                    PowerUpKind::Shield => {
                        self.player.shield_timer = 6.0;
                    }
                }
                self.player.score += 50;
                bursts.push((powerup.pos, SKYBLUE, 20));
                powerup.pos = vec2(-1000.0, -1000.0);
            }
        }

        for (pos, color, count) in bursts {
            self.spawn_burst(pos, color, count);
        }

        self.powerups.retain(|p| p.pos.x > -500.0);
    }

    fn update_particles(&mut self, dt: f32) {
        for particle in &mut self.particles {
            particle.pos += particle.vel * dt;
            particle.vel *= 0.96;
            particle.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn spawn_things(&mut self, dt: f32) {
        self.spawn_timer -= dt;
        self.coin_timer -= dt;
        self.powerup_timer -= dt;

        if self.spawn_timer <= 0.0 {
            let edge = rand::gen_range(0, 4);
            let pos = match edge {
                0 => vec2(-20.0, rand::gen_range(0.0, SCREEN_H)),
                1 => vec2(SCREEN_W + 20.0, rand::gen_range(0.0, SCREEN_H)),
                2 => vec2(rand::gen_range(0.0, SCREEN_W), -20.0),
                _ => vec2(rand::gen_range(0.0, SCREEN_W), SCREEN_H + 20.0),
            };

            let speed = 75.0 + self.danger_level * 18.0 + rand::gen_range(-10.0, 20.0);
            self.enemies.push(Enemy {
                pos,
                vel: Vec2::ZERO,
                speed,
                radius: ENEMY_RADIUS + rand::gen_range(-2.0, 6.0),
            });
            self.spawn_timer = (1.0 / self.danger_level).clamp(0.18, 0.9);
        }

        if self.coin_timer <= 0.0 {
            self.coins.push(Coin {
                pos: vec2(
                    rand::gen_range(80.0, SCREEN_W - 80.0),
                    rand::gen_range(80.0, SCREEN_H - 80.0),
                ),
                bob_phase: rand::gen_range(0.0, std::f32::consts::TAU),
            });
            self.coin_timer = rand::gen_range(4.5, 7.0);
        }

        if self.powerup_timer <= 0.0 {
            let kind = match rand::gen_range(0, 3) {
                0 => PowerUpKind::Health,
                1 => PowerUpKind::RapidFire,
                _ => PowerUpKind::Shield,
            };
            self.powerups.push(PowerUp {
                pos: vec2(
                    rand::gen_range(100.0, SCREEN_W - 100.0),
                    rand::gen_range(100.0, SCREEN_H - 100.0),
                ),
                kind,
                pulse: 0.0,
            });
            self.powerup_timer = rand::gen_range(10.0, 16.0);
        }
    }

    fn spawn_burst(&mut self, pos: Vec2, color: Color, count: usize) {
        for _ in 0..count {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            let speed = rand::gen_range(40.0, 240.0);
            self.particles.push(Particle {
                pos,
                vel: vec2(angle.cos(), angle.sin()) * speed,
                color,
                life: rand::gen_range(0.25, 0.7),
                size: rand::gen_range(1.5, 4.5),
            });
        }
    }

    fn draw(&self) {
        let shake = if self.screen_shake > 0.0 {
            vec2(
                rand::gen_range(-self.screen_shake * 10.0, self.screen_shake * 10.0),
                rand::gen_range(-self.screen_shake * 10.0, self.screen_shake * 10.0),
            )
        } else {
            Vec2::ZERO
        };

        self.draw_background(shake);

        for coin in &self.coins {
            let y = coin.pos.y + coin.bob_phase.sin() * 4.0;
            draw_circle(coin.pos.x + shake.x, y + shake.y, COIN_RADIUS, GOLD);
            draw_circle_lines(
                coin.pos.x + shake.x,
                y + shake.y,
                COIN_RADIUS + 2.0,
                2.0,
                YELLOW,
            );
        }

        for powerup in &self.powerups {
            let pulse = 1.0 + powerup.pulse.sin() * 0.15;
            let color = match powerup.kind {
                PowerUpKind::Health => LIME,
                PowerUpKind::RapidFire => SKYBLUE,
                PowerUpKind::Shield => VIOLET,
            };
            draw_poly(
                powerup.pos.x + shake.x,
                powerup.pos.y + shake.y,
                5,
                16.0 * pulse,
                powerup.pulse * 45.0,
                color,
            );
            draw_poly_lines(
                powerup.pos.x + shake.x,
                powerup.pos.y + shake.y,
                5,
                17.5 * pulse,
                powerup.pulse * 45.0,
                2.0,
                WHITE,
            );
        }

        for bullet in &self.bullets {
            draw_circle(
                bullet.pos.x + shake.x,
                bullet.pos.y + shake.y,
                BULLET_RADIUS,
                ORANGE,
            );
        }

        for enemy in &self.enemies {
            if enemy.radius > 0.0 {
                draw_circle(
                    enemy.pos.x + shake.x,
                    enemy.pos.y + shake.y,
                    enemy.radius,
                    RED,
                );
                draw_circle_lines(
                    enemy.pos.x + shake.x,
                    enemy.pos.y + shake.y,
                    enemy.radius + 2.0,
                    2.0,
                    MAROON,
                );
            }
        }

        for particle in &self.particles {
            draw_circle(
                particle.pos.x + shake.x,
                particle.pos.y + shake.y,
                particle.size,
                Color::new(
                    particle.color.r,
                    particle.color.g,
                    particle.color.b,
                    particle.life.clamp(0.0, 1.0),
                ),
            );
        }

        self.draw_player(shake);
        self.draw_hud();
        self.draw_overlay_text();
    }

    fn draw_background(&self, shake: Vec2) {
        let grid_color = Color::new(0.12, 0.16, 0.24, 0.4);
        let step = 48.0;
        let offset_x = (self.time_alive * 20.0) % step;
        let offset_y = (self.time_alive * 14.0) % step;

        let mut x = -step + offset_x + shake.x;
        while x < SCREEN_W + step {
            draw_line(x, 0.0 + shake.y, x, SCREEN_H + shake.y, 1.0, grid_color);
            x += step;
        }

        let mut y = -step + offset_y + shake.y;
        while y < SCREEN_H + step {
            draw_line(0.0 + shake.x, y, SCREEN_W + shake.x, y, 1.0, grid_color);
            y += step;
        }

        draw_rectangle(
            0.0,
            0.0,
            SCREEN_W,
            SCREEN_H,
            Color::new(0.05, 0.06, 0.10, 0.18),
        );
    }

    fn draw_player(&self, shake: Vec2) {
        let blink = self.player.invincible_timer > 0.0 && (get_time() * 16.0).sin() > 0.0;
        if blink {
            return;
        }

        let pos = self.player.pos + shake;
        let direction = if self.player.vel.length_squared() > 0.1 {
            self.player.vel.normalize()
        } else {
            vec2(1.0, 0.0)
        };
        let nose = pos + direction * 22.0;
        let left = pos + vec2(-direction.y, direction.x) * 14.0 - direction * 10.0;
        let right = pos + vec2(direction.y, -direction.x) * 14.0 - direction * 10.0;

        draw_triangle(nose, left, right, WHITE);
        draw_triangle_lines(nose, left, right, 2.0, DARKGRAY);

        draw_circle_lines(pos.x, pos.y, PLAYER_RADIUS + 3.0, 2.5, SKYBLUE);
        if self.player.shield_timer > 0.0 {
            draw_circle_lines(
                pos.x,
                pos.y,
                PLAYER_RADIUS + 9.0 + self.player.shield_timer.sin() * 1.5,
                2.0,
                BLUE,
            );
        }
    }

    fn draw_hud(&self) {
        let top = 20.0;
        let mut hearts = String::new();
        for _ in 0..self.player.health.max(0) {
            hearts.push('♥');
            hearts.push(' ');
        }

        draw_text(&format!("Health: {}", hearts), 20.0, top + 24.0, 28.0, PINK);
        draw_text(
            &format!("Score: {}", self.player.score),
            20.0,
            top + 56.0,
            28.0,
            YELLOW,
        );
        draw_text(
            &format!("Time: {:02.0}s", self.time_alive),
            20.0,
            top + 88.0,
            28.0,
            WHITE,
        );
        draw_text(
            &format!("Wave: {}", self.wave),
            20.0,
            top + 120.0,
            28.0,
            ORANGE,
        );

        let mut status = String::from("Move: WASD  Aim/Shoot: Mouse  Dash: Space  Pause: P");
        if self.player.rapid_fire_timer > 0.0 {
            status.push_str("  | Rapid Fire");
        }
        if self.player.shield_timer > 0.0 {
            status.push_str("  | Shield");
        }
        draw_text(&status, 20.0, SCREEN_H - 24.0, 22.0, GRAY);
    }

    fn draw_overlay_text(&self) {
        match self.state {
            GameState::Title => {
                self.draw_center_panel(
                    "NEON DRIFT",
                    "Survive the neon arena, collect coins, grab power-ups,\nand blast enemies before they reach you.",
                    "Press Enter or Click to Start",
                    GOLD,
                );
            }
            GameState::Paused => {
                self.draw_center_panel(
                    "PAUSED",
                    "Take a breath and plan your next move.",
                    "Press P to Resume",
                    SKYBLUE,
                );
            }
            GameState::GameOver => {
                self.draw_center_panel(
                    "GAME OVER",
                    &format!(
                        "Final Score: {}   |   Survived: {:02.0}s",
                        self.player.score, self.time_alive
                    ),
                    "Press Enter or Click to Restart",
                    RED,
                );
            }
            GameState::Playing => {}
        }
    }

    fn draw_center_panel(&self, title: &str, body: &str, footer: &str, accent: Color) {
        let w = 720.0;
        let h = 240.0;
        let x = (SCREEN_W - w) * 0.5;
        let y = (SCREEN_H - h) * 0.5;

        draw_rectangle(x, y, w, h, Color::new(0.04, 0.05, 0.08, 0.86));
        draw_rectangle_lines(x, y, w, h, 3.0, accent);

        let title_dim = measure_text(title, None, 56, 1.0);
        draw_text(
            title,
            x + (w - title_dim.width) * 0.5,
            y + 70.0,
            56.0,
            accent,
        );

        let lines: Vec<&str> = body.split('\n').collect();
        for (i, line) in lines.iter().enumerate() {
            let dim = measure_text(line, None, 28, 1.0);
            draw_text(
                line,
                x + (w - dim.width) * 0.5,
                y + 120.0 + i as f32 * 34.0,
                28.0,
                WHITE,
            );
        }

        let footer_dim = measure_text(footer, None, 26, 1.0);
        draw_text(
            footer,
            x + (w - footer_dim.width) * 0.5,
            y + h - 30.0,
            26.0,
            GRAY,
        );
    }
}

fn offscreen(pos: Vec2, padding: f32) -> bool {
    pos.x < -padding || pos.x > SCREEN_W + padding || pos.y < -padding || pos.y > SCREEN_H + padding
}
