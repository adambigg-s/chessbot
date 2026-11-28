use std::env;

use crate::chess::FromFenString;

pub mod board;
pub mod buffer;
pub mod chess;
pub mod piece;
pub mod stack;

fn main() -> anyhow::Result<()> {
        color_eyre::install().map_err(|err| anyhow::anyhow!(err))?;
        unsafe {
                env::set_var("RUST_BACKTRACE", "full");
                env::set_var("COLORBT_SHOW_HIDDEN", "1");
        };

        println!("Hello, world!");

        let game = chess::Chess::from_fen(chess::BOARD_INIT_FEN)?;

        dbg!(&game);
        println!("Game:\n{}", game);

        Ok(())
}
