pub mod app;
pub mod bitboard;
pub mod evaluation;
pub mod board;
pub mod buffer;
pub mod chess;
pub mod fen;
pub mod perft;
pub mod piece;
pub mod interface;
pub mod stack;
pub mod ui;

use std::env;
use std::fs;

use crate::fen::FenSerializable;

fn main() -> anyhow::Result<()> {
     color_eyre::install().map_err(|err| anyhow::anyhow!(err))?;
     unsafe {
          env::set_var("RUST_BACKTRACE", "full");
          env::set_var("COLORBT_SHOW_HIDDEN", "1");
     };
     let args = env::args().collect::<Vec<String>>();

     let game = match args.get(1) {
          Some(fen_string) => chess::Chess::from_fen(fen_string)?,
          None => chess::Chess::from_fen(fen::BOARD_INIT_FEN)?,
     };

     let mut app = app::App::from_game(game);
     ratatui::run(|terminal| app.run(terminal))?;

     dbg!(&app.game);
     fs::write("./saves/game.fen", app.game.to_fen()?)?;

     println!("Perft score1: {}", perft::perft(&mut app.game, 1));
     println!("Perft score2: {}", perft::perft(&mut app.game, 2));
     println!("Perft score3: {}", perft::perft(&mut app.game, 3));

     Ok(())
}
