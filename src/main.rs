use raylib::prelude::*;
use rand::Rng;

const SCREEN_WIDTH: i32 = 720;
const SCREEN_HEIGHT: i32 = 600;
const TILE_WIDTH: i32 = 80;
const TILE_HEIGHT: i32 = 10;
const TILE_SPEED: i32 = 3;
const PLAYER_RADIUS: i32 = 15;
const PLAYER_SPEED: i32 = 5;
const MAX_LIFELINES: i32 = 5;
const GRAVITY: f32 = 0.5;
const SPAWN_INTERVAL: f32 = 0.5;


#[derive(Debug, Clone)]
struct Vec2 {
    x: f32,
    y: f32,
}

impl Vec2 {
    fn to_vector2(&self) -> Vector2 {
        Vector2::new(self.x, self.y)
    }
}
#[derive(Debug, Clone, Copy)]
struct Tile{
    x:i32,
    y:i32,
    width:i32,
    height:i32,
    color: raylib::prelude::Color,
    has_life_line:bool,
    has_bomb:bool
}

#[derive(Debug, Clone)]
struct Particle{
    position:Vec2,
    velocity:Vec2,
    alpha:f32,
    size:f32,
    color:raylib::prelude::Color
}
#[derive(Debug)]
struct Player {
    x: i32,
    y: i32,
    radius: i32,
    is_on_tile: bool,
    velocity_y: f32,
    current_tile: Option<usize>, 
}
#[derive(Debug, Clone, Copy)]
struct Trail {
    x: i32,
    y: i32,
    alpha: f32,
    color: Color,
}

#[derive(Debug, Clone, Copy)]
struct Bomb {
    x: i32,
    y: i32,
    radius: i32,
    color: Color,
    velocity_y: f32, 
}

fn predictable_random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed as f32 / u32::MAX as f32).fract()
}

fn random_color(seed: &mut u32) -> Color {
    let r = (predictable_random(seed) * 255.0) as u8;
    let g = (predictable_random(seed) * 255.0) as u8;
    let b = (predictable_random(seed) * 255.0) as u8;
    Color::new(r, g, b, 255)
}

fn gen_tile(seed: &mut u32, last_x: &mut f32, is_first_tile: bool) -> Tile {
    if is_first_tile {
        return Tile {
            x: SCREEN_WIDTH / 2 - TILE_WIDTH / 2,
            y: SCREEN_HEIGHT,
            width: TILE_WIDTH,
            height: TILE_HEIGHT,
            color: Color::BLUE,
            has_life_line: false,
            has_bomb: false,
        };
    }
    
    let offset_factor: f32 = (predictable_random(seed) * 2.0 - 1.0) * 200.0;
    let new_x: f32 = (*last_x + offset_factor).clamp(0.0, (SCREEN_WIDTH - TILE_WIDTH) as f32);
    *last_x = new_x;

    let mut rng = rand::thread_rng();
    let has_bomb: bool = rng.gen_range(0..5) == 0; 
    let has_life_line = rng.gen_range(0..10) == 0; 

    Tile {
        x: new_x as i32,
        y: SCREEN_HEIGHT, 
        width: TILE_WIDTH,
        height: TILE_HEIGHT,
        color: random_color(seed),
        has_life_line,
        has_bomb,
    }
}

fn check_collision_with_tile(player: &Player, tile: &Tile) -> bool {
    player.x + player.radius > tile.x
        && player.x - player.radius < tile.x + tile.width
        && player.y + player.radius > tile.y
        && player.y - player.radius < tile.y + tile.height
}

fn update_player_trail(player: &Player, trails: &mut Vec<Trail>) {
    let new_trail = Trail {
        x: player.x,
        y: player.y,
        alpha: 1.0,
        color: Color::GREEN,
    };
    trails.push(new_trail);
    
    for t in trails.iter_mut() {
        t.alpha -= 0.05;
    }
    
    trails.retain(|t| t.alpha > 0.0);
}

fn update_particles(delta_t: f32, particles: &mut Vec<Particle>) {
    for p in particles.iter_mut() {
        p.position.x += p.velocity.x * delta_t;
        p.position.y += p.velocity.y * delta_t;
        p.alpha -= delta_t * 0.5; 
        p.size -= delta_t * 2.0;   
    }
    
    particles.retain(|p| p.alpha > 0.0 && p.size > 0.0);
}

fn gen_explosion(pos: Vec2, count: i32, particles: &mut Vec<Particle>) {
    use std::f32::consts::PI;
    let mut rng = rand::thread_rng();

    for i in 0..count {
        let angle = rng.gen_range(0.0..360.0) * PI / 180.0;
        let speed = rng.gen_range(5.0..10.0);
        let velocity = Vec2 {
            x: angle.cos() * speed,
            y: angle.sin() * speed,
        };
        let p = Particle {
            position: pos.clone(),
            velocity,
            alpha: 1.0,
            size: 8.0 + rng.gen_range(0.0..4.0),
            color: if i % 2 == 0 { Color::RED } else { Color::YELLOW },
        };
        particles.push(p);
    }
}

fn draw_particles(d: &mut RaylibDrawHandle, particles: &Vec<Particle>) {
    for p in particles.iter() {
        let pos = p.position.to_vector2();
        let faded = Color::fade(&p.color, p.alpha);
        d.draw_circle_v(pos, p.size, faded);
    }
}

fn draw_player_trail(d: &mut RaylibDrawHandle, trails: &Vec<Trail>) {
    for t in trails.iter() {
        let faded = Color::fade(&t.color, t.alpha);
        d.draw_circle(t.x, t.y, (PLAYER_RADIUS as f32 * t.alpha), faded);
    }
}

fn update_player_movement(player: &mut Player, rl: &RaylibHandle) {
    if rl.is_key_down(KeyboardKey::KEY_RIGHT) {
        player.x = (player.x + PLAYER_SPEED).min(SCREEN_WIDTH - player.radius);
    }
    if rl.is_key_down(KeyboardKey::KEY_LEFT) {
        player.x = (player.x - PLAYER_SPEED).max(player.radius);
    }
}

fn check_bomb_collision(
    player: &mut Player,
    bombs: &Vec<Bomb>,
    game_over: &mut bool,
    lifelines: &mut i32,
    particles: &mut Vec<Particle>,
) {
    for b in bombs.iter() {
        let player_pos = Vector2::new(player.x as f32, player.y as f32);
        let bomb_pos = Vector2::new(b.x as f32, b.y as f32);
        
        if player_pos.distance_to(bomb_pos) < (player.radius + b.radius) as f32 {
            gen_explosion(Vec2 { x: b.x as f32, y: b.y as f32 }, 20, particles);
            
            if *lifelines > 0 {
                *lifelines -= 1;
                player.y = SCREEN_HEIGHT / 2;
                player.velocity_y = 0.0;
                player.is_on_tile = false;
                player.current_tile = None;
            } else {
                *game_over = true;
            }
        }
    }
}

fn apply_gravity(
    player: &mut Player,
    tiles: &mut Vec<Tile>,
    game_over: &mut bool,
    lifelines: &mut i32,
) {
    if tiles.len() < 4 {
        return;
    }

    player.velocity_y += GRAVITY;
    player.y += player.velocity_y as i32;

    let mut landed = false;

    for (idx, tile) in tiles.iter_mut().enumerate() {
        if check_collision_with_tile(player, tile) && player.velocity_y > 0.0 {
            player.y = tile.y - player.radius;
            player.velocity_y = 0.0;
            player.is_on_tile = true;
            player.current_tile = Some(idx);

            if tile.has_life_line {
                *lifelines = (*lifelines + 1).min(MAX_LIFELINES);
                tile.has_life_line = false;
            }
            
            landed = true;
            break;
        }
    }

    if !landed {
        player.is_on_tile = false;
    }

    if player.y - player.radius < 0 || player.y - player.radius > SCREEN_HEIGHT {
        if *lifelines > 0 {
            *lifelines -= 1;
            player.y = SCREEN_HEIGHT / 2;
            player.velocity_y = 0.0;
            player.is_on_tile = false;
            player.current_tile = None;
        } else {
            *game_over = true;
        }
    }
}

fn update_tiles(tiles: &mut Vec<Tile>, player: &mut Player) {
    for (idx, tile) in tiles.iter_mut().enumerate() {
        tile.y -= TILE_SPEED;
        
        if player.is_on_tile && player.current_tile == Some(idx) {
            player.y -= TILE_SPEED;
        }
    }

    tiles.retain(|tile| tile.y + tile.height > 0);
}

fn update_bombs(bombs: &mut Vec<Bomb>, delta_time: f32) {
    for b in bombs.iter_mut() {
        b.y += (b.velocity_y * delta_time) as i32;
    }
    
    bombs.retain(|b| b.y < SCREEN_HEIGHT + 50);
}

fn spawn_bomb(bombs: &mut Vec<Bomb>, seed: &mut u32) {
    let mut rng = rand::thread_rng();
    let new_bomb = Bomb {
        x: rng.gen_range(0..SCREEN_WIDTH),
        y: 0,
        radius: 10,
        color: Color::RED,
        velocity_y: 100.0 + predictable_random(seed) * 200.0,
    };
    bombs.push(new_bomb);
}

fn draw_game(
    d: &mut RaylibDrawHandle,
    player: &Player,
    tiles: &Vec<Tile>,
    score: i32,
    lifelines: i32,
    trails: &Vec<Trail>,
    particles: &Vec<Particle>,
    bombs: &Vec<Bomb>,
    lifeline_texture: Option<&Texture2D>,
    bomb_texture: Option<&Texture2D>,
) {
    draw_player_trail(d, trails);
    draw_particles(d, particles);

    for b in bombs.iter() {
        if let Some(tex) = bomb_texture {
            d.draw_texture(tex, b.x - tex.width / 2, b.y - tex.height / 2, b.color);
        } else {
            d.draw_circle(b.x, b.y, b.radius as f32, b.color);
        }
    }

    d.draw_circle(player.x, player.y, player.radius as f32, Color::GREEN);

    for tile in tiles.iter() {
        d.draw_rectangle(tile.x, tile.y, tile.width, tile.height, tile.color);
        
        if tile.has_life_line {
            if let Some(tex) = lifeline_texture {
                d.draw_texture(tex, tile.x + 25, tile.y - 12, Color::WHITE);
            } else {
                d.draw_circle(tile.x + TILE_WIDTH / 2, tile.y - 10, 8.0, Color::RED);
            }
        }
    }

    d.draw_text(&format!("Score: {}", score), 10, 40, 20, Color::GREEN);
    d.draw_text(&format!("Lifelines: {}", lifelines), 10, 70, 20, Color::GREEN);
}

fn restart_game(
    player: &mut Player,
    tiles: &mut Vec<Tile>,
    seed: &mut u32,
    last_tile_x: &mut f32,
    score: &mut i32,
    game_over: &mut bool,
    lifelines: &mut i32,
    bombs: &mut Vec<Bomb>,
    trails: &mut Vec<Trail>,
    particles: &mut Vec<Particle>,
) {
    player.x = SCREEN_WIDTH / 2;
    player.y = SCREEN_HEIGHT / 2;
    player.velocity_y = 0.0;
    player.is_on_tile = false;
    player.current_tile = None;

    tiles.clear();
    tiles.push(gen_tile(seed, last_tile_x, true));
    
    *score = 0;
    *game_over = false;
    *lifelines = MAX_LIFELINES;
    
    bombs.clear();
    trails.clear();
    particles.clear();
}
fn main() {
    let (mut rl, thread) = raylib::init()
        .size(SCREEN_WIDTH, SCREEN_HEIGHT)
        .title("Rapid Roll Game")
        .build();

    rl.set_target_fps(60);

    let background = rl.load_texture(&thread, "lol.jpg").ok();
    let lifeline_texture = rl.load_texture(&thread, "newgojo.jpg").ok();
    let bomb_texture = rl.load_texture(&thread, "bomb2.png").ok();

    let mut random_seed: u32 = 12345;
    let mut last_tile_x: f32 = SCREEN_WIDTH as f32 / 2.0;
    let mut tiles: Vec<Tile> = Vec::new();
    let mut spawn_timer: f32 = 0.0;
    let mut lifelines = MAX_LIFELINES;
    let mut player = Player {
        x: SCREEN_WIDTH / 2,
        y: SCREEN_HEIGHT / 2,
        radius: PLAYER_RADIUS,
        is_on_tile: false,
        velocity_y: 0.0,
        current_tile: None,
    };
    
    tiles.push(gen_tile(&mut random_seed, &mut last_tile_x, true));
    
    let mut score: i32 = 0;
    let mut game_over = false;
    let mut bombs: Vec<Bomb> = Vec::new();
    let mut trails: Vec<Trail> = Vec::new();
    let mut particles: Vec<Particle> = Vec::new();

    while !rl.window_should_close() {
        let delta_time = rl.get_frame_time();
        spawn_timer += delta_time;

        if spawn_timer >= SPAWN_INTERVAL {
            spawn_timer = 0.0;
            tiles.push(gen_tile(&mut random_seed, &mut last_tile_x, false));
            
            let mut rng = rand::thread_rng();
            if rng.gen_range(0..5) == 0 {
                spawn_bomb(&mut bombs, &mut random_seed);
            }
        }

        if !game_over {
            update_player_movement(&mut player, &rl);
            apply_gravity(&mut player, &mut tiles, &mut game_over, &mut lifelines);
            update_tiles(&mut tiles, &mut player);
            update_player_trail(&player, &mut trails);
            update_bombs(&mut bombs, delta_time);
            check_bomb_collision(&mut player, &bombs, &mut game_over, &mut lifelines, &mut particles);
            update_particles(delta_time, &mut particles);
            
            score += (delta_time * 100.0) as i32;
        }

        let mut d = rl.begin_drawing(&thread);

        if let Some(ref bg) = background {
            d.draw_texture(bg, 0, 0, Color::WHITE);
        } else {
            d.clear_background(Color::ORANGE);
        }

        draw_game(
            &mut d,
            &player,
            &tiles,
            score,
            lifelines,
            &trails,
            &particles,
            &bombs,
            lifeline_texture.as_ref(),
            bomb_texture.as_ref(),
        );

        if game_over {
            d.draw_text(
                "GAME OVER! Press 'R' to Restart",
                SCREEN_WIDTH / 4,
                SCREEN_HEIGHT / 2,
                30,
                Color::RED,
            );

            if d.is_key_pressed(KeyboardKey::KEY_R) {
                restart_game(
                    &mut player,
                    &mut tiles,
                    &mut random_seed,
                    &mut last_tile_x,
                    &mut score,
                    &mut game_over,
                    &mut lifelines,
                    &mut bombs,
                    &mut trails,
                    &mut particles,
                );
            }
        }
    }
}
