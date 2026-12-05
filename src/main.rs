pub mod app;
pub mod bitboard;
pub mod board;
pub mod buffer;
pub mod chess;
pub mod evaluation;
pub mod fen;
pub mod interface;
pub mod perft;
pub mod piece;
pub mod stack;
pub mod ui;

use std::env;
use std::fs;

use log4rs::append::file;
use log4rs::config;
use log4rs::encode::pattern;

use crate::fen::FenSerializable;

fn main() -> anyhow::Result<()> {
     let args = env::args().collect::<Vec<String>>();
     color_eyre::install().map_err(|err| anyhow::anyhow!(err))?;
     unsafe {
          env::set_var("RUST_BACKTRACE", "full");
          env::set_var("COLORBT_SHOW_HIDDEN", "1");
     };
     let logfile = file::FileAppender::builder()
          .encoder(Box::new(pattern::PatternEncoder::default()))
          .append(false)
          .build("log/output.log")?;
     let config = log4rs::Config::builder()
          .appender(config::Appender::builder().build("logfile", Box::new(logfile)))
          .build(config::Root::builder().appender("logfile").build(log::LevelFilter::Debug))?;
     log4rs::init_config(config)?;

     log::info!("Args: {:?}", &args[1..]);

     let game = match args.get(1) {
          Some(fen_string) => chess::Chess::from_fen(fen_string)?,
          None => chess::Chess::from_fen(fen::BOARD_INIT_FEN)?,
     };

     let mut app = app::App::from_game(game);
     ratatui::run(|terminal| app.run(terminal))?;

     dbg!(&app.game);
     fs::write("./saves/game.fen", app.game.to_fen()?)?;

     println!("Perftscore1: {}", perft::perft(&mut app.game, 1));
     println!("Perftscore2: {}", perft::perft(&mut app.game, 2));
     println!("Perftscore3: {}", perft::perft(&mut app.game, 3));
     println!("Perftscore4: {}", perft::perft(&mut app.game, 4));
     for row in 0..app.game.board.rows() {
          for col in 0..app.game.board.cols() {
               print!(
                    "{}, ",
                    app.game.get_legal_moves(board::Position { row: row as isize, col: col as isize }).len()
               )
          }
          println!();
     }
     println!("{}", app.game);

     Ok(())
}
