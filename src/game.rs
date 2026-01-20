use std::io::{stdout, Write};
use std::time::{Duration, Instant};
use crossterm::{
    cursor,
    event::{poll, read, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    style::{Color, Print, SetForegroundColor, ResetColor},
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType, size},
    ExecutableCommand, QueueableCommand,
};
use crate::dino::Dino;
use crate::obstacle::ObstacleManager;
use crate::graphics::DINO_HEIGHT;

enum GameState {
    Menu,
    Playing,
    GameOver,
}

pub struct Game {
    dino: Dino,
    obstacles: ObstacleManager,
    score: f32,
    high_score: f32,
    speed: f32,
    state: GameState,
    running: bool,
    width: u16,
    height: u16,
    ground_y: u16,
    is_ducking_pressed: bool,
}

impl Game {
    pub fn new() -> Self {
        let (w, h) = size().unwrap_or((80, 24));
        Self {
            dino: Dino::new(),
            obstacles: ObstacleManager::new(),
            score: 0.0,
            high_score: 0.0,
            speed: 1.0,
            state: GameState::Menu,
            running: true,
            width: w,
            height: h,
            ground_y: h - 5,
            is_ducking_pressed: false,
        }
    }

    fn reset(&mut self) {
        self.dino = Dino::new();
        self.obstacles = ObstacleManager::new();
        self.score = 0.0;
        self.speed = 1.0;
        self.state = GameState::Playing;
        self.is_ducking_pressed = false;
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        let mut stdout = stdout();
        enable_raw_mode()?;
        stdout.execute(cursor::Hide)?;

        let mut last_frame = Instant::now();
        let target_frame_time = Duration::from_millis(33);

        while self.running {
            let now = Instant::now();
            let delta = now.duration_since(last_frame);
            
            if delta >= target_frame_time {
                last_frame = now;
                
                self.handle_input()?;
                self.update();
                self.draw(&mut stdout)?;
            }
            
            if let Some(sleep_time) = target_frame_time.checked_sub(delta) {
                 std::thread::sleep(sleep_time);
            }
        }

        stdout.execute(cursor::Show)?;
        disable_raw_mode()?;
        println!("\nGood Bye! High Score: {:.0}", self.high_score);
        Ok(())
    }

    fn handle_input(&mut self) -> std::io::Result<()> {
        while poll(Duration::from_millis(0))? {
            if let Event::Key(KeyEvent { code, kind, .. }) = read()? {
                match self.state {
                    GameState::Menu => {
                        if kind == KeyEventKind::Press {
                            match code {
                                KeyCode::Char(' ') | KeyCode::Enter => self.reset(),
                                KeyCode::Esc | KeyCode::Char('q') => self.running = false,
                                _ => {}
                            }
                        }
                    }
                    GameState::Playing => {
                        match kind {
                            KeyEventKind::Press => {
                                match code {
                                    KeyCode::Esc | KeyCode::Char('q') => self.running = false,
                                    KeyCode::Up | KeyCode::Char(' ') => self.dino.jump(),
                                    KeyCode::Down => self.is_ducking_pressed = true,
                                    _ => {}
                                }
                            }
                            KeyEventKind::Release => {
                                if code == KeyCode::Down {
                                    self.is_ducking_pressed = false;
                                }
                            }
                            _ => {}
                        }
                    }
                    GameState::GameOver => {
                        if kind == KeyEventKind::Press {
                            match code {
                                KeyCode::Char(' ') | KeyCode::Enter | KeyCode::Char('r') => self.reset(),
                                KeyCode::Esc | KeyCode::Char('q') => self.running = false,
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn update(&mut self) {
        if let GameState::Playing = self.state {
            self.dino.duck(self.is_ducking_pressed);

            self.score += self.speed * 0.1;
            self.speed = 1.0 + (self.score / 500.0);

            self.dino.update();
            self.obstacles.update(self.speed, self.width);

            let dino_x = 5.0;
            let dino_height = if self.dino.is_ducking { 2.0 } else { DINO_HEIGHT as f32 };
            let dino_rect = (
                dino_x, 
                self.ground_y as f32 + self.dino.y - dino_height + 1.0, 
                8.0, 
                dino_height
            ); 
            
            for obs in &self.obstacles.obstacles {
                let obs_rect = (
                    obs.x,
                    self.ground_y as f32 + obs.y - 2.0, 
                    obs.width() as f32,
                    3.0 
                );
                
                if self.check_collision(dino_rect, obs_rect) {
                    self.state = GameState::GameOver;
                    if self.score > self.high_score {
                        self.high_score = self.score;
                    }
                }
            }
        }
    }

    fn check_collision(&self, r1: (f32, f32, f32, f32), r2: (f32, f32, f32, f32)) -> bool {
        let (x1, y1, w1, h1) = r1;
        let (x2, y2, w2, h2) = r2;
        
        x1 < x2 + w2 &&
        x1 + w1 > x2 &&
        y1 < y2 + h2 &&
        y1 + h1 > y2
    }

    fn draw(&mut self, stdout: &mut std::io::Stdout) -> std::io::Result<()> {
        stdout.queue(Clear(ClearType::All))?;

        match self.state {
            GameState::Menu => {
                let title = "RUSTY DINO CLI";
                let start_msg = "Press SPACE to Play";
                let quit_msg = "Press Q to Quit";
                
                let center_x = self.width / 2;
                let center_y = self.height / 2;

                stdout.queue(cursor::MoveTo(center_x - (title.len() as u16 / 2), center_y - 2))?;
                stdout.queue(Print(title))?;
                stdout.queue(cursor::MoveTo(center_x - (start_msg.len() as u16 / 2), center_y))?;
                stdout.queue(Print(start_msg))?;
                stdout.queue(cursor::MoveTo(center_x - (quit_msg.len() as u16 / 2), center_y + 2))?;
                stdout.queue(Print(quit_msg))?;
            }
            GameState::Playing => {
                stdout.queue(cursor::MoveTo(0, self.ground_y))?;
                for _ in 0..self.width {
                    stdout.queue(Print("_"))?;
                }

                let dino_screen_y = (self.ground_y as f32 + self.dino.y) as u16; 
                let dino_sprite = self.dino.get_sprite();
                self.draw_sprite(stdout, 5, dino_screen_y, dino_sprite)?;

                for obs in &self.obstacles.obstacles {
                    if obs.x > 0.0 && obs.x < self.width as f32 {
                        let obs_screen_y = (self.ground_y as f32 + obs.y) as u16;
                        self.draw_sprite(stdout, obs.x as u16, obs_screen_y, obs.get_sprite())?;
                    }
                }

                let score_text = format!("HI: {:.0}  Score: {:.0}", self.high_score, self.score);
                stdout.queue(cursor::MoveTo(self.width - score_text.len() as u16 - 2, 1))?;
                stdout.queue(Print(score_text))?;
            }
            GameState::GameOver => {
                 
                 let go_msg = "GAME OVER";
                 let score_msg = format!("Score: {:.0}", self.score);
                 let restart_msg = "Press SPACE/R to Restart";
                 let quit_msg = "Press Q to Quit";

                 let center_x = self.width / 2;
                 let center_y = self.height / 2;

                 stdout.queue(cursor::MoveTo(center_x - (go_msg.len() as u16 / 2), center_y - 3))?;
                 stdout.queue(SetForegroundColor(Color::Red))?;
                 stdout.queue(Print(go_msg))?;
                 stdout.queue(ResetColor)?;

                 stdout.queue(cursor::MoveTo(center_x - (score_msg.len() as u16 / 2), center_y - 1))?;
                 stdout.queue(Print(score_msg))?;

                 stdout.queue(cursor::MoveTo(center_x - (restart_msg.len() as u16 / 2), center_y + 1))?;
                 stdout.queue(Print(restart_msg))?;

                 stdout.queue(cursor::MoveTo(center_x - (quit_msg.len() as u16 / 2), center_y + 3))?;
                 stdout.queue(Print(quit_msg))?;
            }
        }

        stdout.flush()?;
        Ok(())
    }

    fn draw_sprite(&self, stdout: &mut std::io::Stdout, x: u16, bottom_y: u16, sprite: &str) -> std::io::Result<()> {
        let lines: Vec<&str> = sprite.lines().filter(|l| !l.is_empty()).collect();
        let height = lines.len() as u16;
        let start_y = if bottom_y >= height { bottom_y - height + 1 } else { 0 };

        for (i, line) in lines.iter().enumerate() {
            let y = start_y + i as u16;
            if y < self.height {
                stdout.queue(cursor::MoveTo(x, y))?;
                stdout.queue(Print(line))?;
            }
        }
        Ok(())
    }
}
