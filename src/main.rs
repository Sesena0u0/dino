mod game;
mod dino;
mod obstacle;
mod graphics;

use game::Game;

fn main() -> std::io::Result<()> {
    print!("\x1B[2J\x1B[1;1H"); 
    
    let mut game = Game::new();
    game.run()?;
    
    Ok(())
}
