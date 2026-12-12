use std::fs;
use std::io;

use crate::chess::Chess;

/// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci(chess: &mut Chess) -> anyhow::Result<()> {
        loop {
                let line = io::stdin().lines().next().ok_or(anyhow::anyhow!("Malformed line"))??;
                let toks = line.split_whitespace().collect::<Vec<&str>>();
                let len = toks.len();

                if len == 0 {
                        continue;
                }

                let cmd = toks[0];

                match cmd {
                        "quit" | "exit" | "q" => {
                                break;
                        }
                        "position" => {
                                todo!()
                        }
                        "uci" => {
                                println!("uci")
                        }
                        "ucinewgame" => {
                                todo!()
                        }
                        "isready" => {
                                println!("ready");
                        }
                        "go" => {
                                println!("set go");
                        }
                        "d" | "display" => {
                                chess.print();
                        }
                        "echo" => {
                                println!("{:?}", &toks[0..len])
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
