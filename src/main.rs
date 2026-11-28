pub mod app;
pub mod board;
pub mod buffer;
pub mod chess;
pub mod piece;
pub mod stack;
pub mod ui;

use std::env;

use crate::chess::FromFenString;

fn main() -> anyhow::Result<()> {
        color_eyre::install().map_err(|err| anyhow::anyhow!(err))?;
        unsafe {
                env::set_var("RUST_BACKTRACE", "full");
                env::set_var("COLORBT_SHOW_HIDDEN", "1");
        };

        let game = chess::Chess::from_fen(chess::BOARD_INIT_FEN)?;

        let mut app = app::App {
                game: game.clone(),
                ui: ui::UserInterface {},
                exit: false,
        };
        ratatui::run(|terminal| app.run(terminal))?;

        dbg!(&game);
        println!(
                "Game:\n{}\nSide: {:?}\n Flags: {:?},{:?}",
                game, game.active, game.en_passant_flags, game.can_castle_flags
        );

        Ok(())
}
