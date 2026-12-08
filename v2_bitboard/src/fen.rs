use crate::chess::Chess;

pub trait FenSerializable
where
     Self: Sized,
{
     fn from_fen(fen: &str) -> anyhow::Result<Self>;

     fn to_fen(&self) -> anyhow::Result<String>;
}

impl FenSerializable for Chess {
     fn from_fen(fen: &str) -> anyhow::Result<Self> {
          let out = Self::new();

          Ok(out)
     }

     fn to_fen(&self) -> anyhow::Result<String> {
          todo!()
     }
}

#[cfg(test)]
mod tests {
     use super::*;

     const FEN_TEST_1: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
     const FEN_TEST_2: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
     const FEN_TEST_3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
     const FEN_TEST_4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
     const FEN_TEST_5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";

     #[test]
     fn fen_parse_1() -> anyhow::Result<()> {
          assert2::assert!(Chess::from_fen(FEN_TEST_1)?.to_fen()? == FEN_TEST_1);
          Ok(())
     }

     #[test]
     fn fen_parse_2() -> anyhow::Result<()> {
          assert2::assert!(Chess::from_fen(FEN_TEST_2)?.to_fen()? == FEN_TEST_2);
          Ok(())
     }

     #[test]
     fn fen_parse_3() -> anyhow::Result<()> {
          assert2::assert!(Chess::from_fen(FEN_TEST_3)?.to_fen()? == FEN_TEST_3);
          Ok(())
     }

     #[test]
     fn fen_parse_4() -> anyhow::Result<()> {
          assert2::assert!(Chess::from_fen(FEN_TEST_4)?.to_fen()? == FEN_TEST_4);
          Ok(())
     }

     #[test]
     fn fen_parse_5() -> anyhow::Result<()> {
          assert2::assert!(Chess::from_fen(FEN_TEST_5)?.to_fen()? == FEN_TEST_5);
          Ok(())
     }
}
