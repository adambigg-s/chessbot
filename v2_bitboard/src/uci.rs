use std::fs;
use std::io;

use crate::chess::Chess;

/// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci(chess: &mut Chess) -> anyhow::Result<()> {
      let mut line;
      loop {
            line = io::stdin().lines().next().unwrap().unwrap();

            match line.as_str() {
                  "d" | "display" => {
                        chess.print();
                  }
                  "echo" => {
                        println!("{}", line);
                  }
                  "quit" => {
                        break;
                  }
                  "license" => {
                        println!("{}", fs::read_to_string("./../LICENSE")?)
                  }
                  _ => {
                        eprintln!("Command not recognzied");
                  }
            }
      }

      Ok(())
}
