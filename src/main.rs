pub mod app;
pub mod board;
pub mod buffer;
pub mod chess;
pub mod piece;
pub mod stack;
pub mod ui;

use std::env;
use std::fs;

use crate::chess::FenSerializable;

fn main() -> anyhow::Result<()> {
     color_eyre::install().map_err(|err| anyhow::anyhow!(err))?;
     unsafe {
          env::set_var("RUST_BACKTRACE", "full");
          env::set_var("COLORBT_SHOW_HIDDEN", "1");
     };
     let args = env::args().collect::<Vec<String>>();

     let game = match args.get(1) {
          Some(fen_string) => chess::Chess::from_fen(fen_string)?,
          None => chess::Chess::from_fen(chess::BOARD_INIT_FEN)?,
     };

     let mut app = app::App::from_game(game);
     ratatui::run(|terminal| app.run(terminal))?;

     dbg!(&app.game);
     fs::write("./saves/game.fen", app.game.to_fen()?)?;

     Ok(())
}
