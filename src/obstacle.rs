use crate::graphics::{CACTUS_SMALL, CACTUS_LARGE, BIRD_1, BIRD_2, CACTUS_SMALL_WIDTH, CACTUS_LARGE_WIDTH, BIRD_WIDTH};
use rand::Rng;

#[derive(Clone, Copy)]
pub enum ObstacleType {
    CactusSmall,
    CactusLarge,
    Bird,
}

pub struct Obstacle {
    pub x: f32,
    pub y: f32,
    pub obstacle_type: ObstacleType,
    frame_timer: usize,
}

impl Obstacle {
    pub fn new(x: f32, obstacle_type: ObstacleType) -> Self {
        let y = match obstacle_type {
            ObstacleType::CactusSmall => 0.0,
            ObstacleType::CactusLarge => 0.0,
            ObstacleType::Bird => -2.0 - rand::thread_rng().gen_range(0.0..3.0),
        };

        Self {
            x,
            y,
            obstacle_type,
            frame_timer: 0,
        }
    }

    pub fn update(&mut self, speed: f32) {
        self.x -= speed;
        self.frame_timer += 1;
    }

    pub fn get_sprite(&self) -> &str {
        match self.obstacle_type {
            ObstacleType::CactusSmall => CACTUS_SMALL,
            ObstacleType::CactusLarge => CACTUS_LARGE,
            ObstacleType::Bird => {
                if (self.frame_timer / 10) % 2 == 0 {
                    BIRD_1
                } else {
                    BIRD_2
                }
            }
        }
    }

    pub fn width(&self) -> u16 {
        match self.obstacle_type {
            ObstacleType::CactusSmall => CACTUS_SMALL_WIDTH,
            ObstacleType::CactusLarge => CACTUS_LARGE_WIDTH,
            ObstacleType::Bird => BIRD_WIDTH,
        }
    }
}

pub struct ObstacleManager {
    pub obstacles: Vec<Obstacle>,
    spawn_timer: f32,
}

impl ObstacleManager {
    pub fn new() -> Self {
        Self {
            obstacles: Vec::new(),
            spawn_timer: 0.0,
        }
    }

    pub fn update(&mut self, speed: f32, width: u16) {
        for obs in &mut self.obstacles {
            obs.update(speed);
        }

        self.obstacles.retain(|o| o.x > -10.0);

        self.spawn_timer += speed;
        if self.spawn_timer > 60.0 + rand::thread_rng().gen_range(0.0..40.0) {
            self.spawn_timer = 0.0;
            let type_roll = rand::thread_rng().gen_range(0..10);
            let obs_type = if type_roll < 5 {
                ObstacleType::CactusSmall
            } else if type_roll < 8 {
                ObstacleType::CactusLarge
            } else {
                ObstacleType::Bird
            };
            
            self.obstacles.push(Obstacle::new(width as f32, obs_type));
        }
    }
}
