pub mod app;
pub mod board;
pub mod buffer;
pub mod chess;
pub mod piece;
pub mod stack;
pub mod ui;

use std::env;

use crate::chess::FenSerializable;

fn main() -> anyhow::Result<()> {
     let args = env::args().collect::<Vec<String>>();
     color_eyre::install().map_err(|err| anyhow::anyhow!(err))?;
     unsafe {
          env::set_var("RUST_BACKTRACE", "full");
          env::set_var("COLORBT_SHOW_HIDDEN", "1");
     };

     let game = match args.get(1) {
          Some(fen_string) => chess::Chess::from_fen(fen_string)?,
          None => chess::Chess::from_fen(chess::BOARD_INIT_FEN)?,
     };

     let mut app = app::App::from_game(game);
     app.ui.vsplit_board_main = 70;
     app.ui.vsplit_board_main = 70;
     ratatui::run(|terminal| app.run(terminal))?;

     dbg!(&app.game);
     dbg!(&app.input);
     println!(
          "Game:\n{}\nSide: {:?}\n Flags: {:?},{:?}",
          app.game, app.game.active, app.game.en_passant_flags, app.game.can_castle_flags
     );

     println!("Fen of game: {}", app.game.to_fen()?);

     Ok(())
}
