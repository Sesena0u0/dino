use crate::graphics::{DINO_HEIGHT, DINO_RUN_1, DINO_RUN_2, DINO_DUCK_1, DINO_DUCK_2};

const GRAVITY: f32 = 0.25;
const JUMP_FORCE: f32 = -2.8;
const GROUND_Y: f32 = 10.0;

pub struct Dino {
    pub y: f32,
    pub velocity: f32,
    pub is_jumping: bool,
    pub is_ducking: bool,
    frame_timer: usize,
}

impl Dino {
    pub fn new() -> Self {
        Self {
            y: 0.0,
            velocity: 0.0,
            is_jumping: false,
            is_ducking: false,
            frame_timer: 0,
        }
    }

    pub fn update(&mut self) {
        if self.is_jumping {
            self.y += self.velocity;
            self.velocity += GRAVITY;

            if self.y >= 0.0 {
                self.y = 0.0;
                self.velocity = 0.0;
                self.is_jumping = false;
            }
        }
        
        self.frame_timer += 1;
    }

    pub fn jump(&mut self) {
        if !self.is_jumping {
            self.is_jumping = true;
            self.velocity = JUMP_FORCE;
            self.is_ducking = false;
        }
    }

    pub fn duck(&mut self, state: bool) {
        if !self.is_jumping {
            self.is_ducking = state;
        }
    }

    pub fn get_sprite(&self) -> &str {
        if self.is_jumping {
            return DINO_RUN_1;
        }
        if self.is_ducking {
            if (self.frame_timer / 5) % 2 == 0 {
                return DINO_DUCK_1;
            } else {
                return DINO_DUCK_2;
            }
        }
        if (self.frame_timer / 5) % 2 == 0 {
            return DINO_RUN_1;
        } else {
            return DINO_RUN_2;
        }
    }
}
