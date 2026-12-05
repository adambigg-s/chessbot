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
pub mod search;
pub mod stack;
pub mod ui;

use std::env;
use std::fs;
use std::time;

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

     let mut game = match args.get(1) {
          Some(fen_string) => chess::Chess::from_fen(fen_string)?,
          None => chess::Chess::from_fen(fen::BOARD_INIT_FEN)?,
     };
     game.player_side = piece::Side::White;

     let mut app = app::App::from_game(game);
     ratatui::run(|terminal| app.run(terminal))?;

     dbg!(&app.game);
     fs::write("./saves/game.fen", app.game.to_fen()?)?;

     let starting = time::Instant::now();
     println!("Perftscore1: {}", perft::perft(&mut app.game, 1));
     println!("elapsed: {}", starting.elapsed().as_secs_f64());

     let starting = time::Instant::now();
     println!("Perftscore2: {}", perft::perft(&mut app.game, 2));
     println!("elapsed: {}", starting.elapsed().as_secs_f64());

     // let starting = time::Instant::now();
     // println!("Perftscore3: {}", perft::perft(&mut app.game, 3));
     // println!("elapsed: {}", starting.elapsed().as_secs_f64());

     // let starting = time::Instant::now();
     // println!("Perftscore4: {}", perft::perft(&mut app.game, 4));
     // println!("elapsed: {}", starting.elapsed().as_secs_f64());

     // let starting = time::Instant::now();
     // println!("Perftscore5: {}", perft::perft(&mut app.game, 5));
     // println!("elapsed: {}", starting.elapsed().as_secs_f64());

     // let starting = time::Instant::now();
     // println!("Perftscore6: {}", perft::perft(&mut app.game, 6));
     // println!("elapsed: {}", starting.elapsed().as_secs_f64());

     for row in 0..app.game.board.rows() {
          for col in 0..app.game.board.cols() {
               print!(
                    "{}, ",
                    app.game.legal_moves_at(board::Position { row: row as isize, col: col as isize }).len()
               )
          }
          println!();
     }
     println!("{}", app.game);

     Ok(())
}
