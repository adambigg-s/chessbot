#![allow(unused)]

use ratatui::prelude::*;
use ratatui::symbols::border;
use ratatui::widgets::*;

use crate::app;
use crate::board;
use crate::chess;
use crate::piece;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
     player_white: Color,
     player_black: Color,
     board_black: Color,
     board_white: Color,
     board_capture: Color,
     board_free: Color,
     cursor_move: Color,
     cursor_grab: Color,
}

impl Default for Theme {
     fn default() -> Self {
          Self {
               player_white: Color::Rgb(32, 32, 32),
               player_black: Color::Rgb(32, 32, 32),
               board_black: Color::Rgb(118, 150, 86),
               board_white: Color::Rgb(238, 238, 210),
               board_capture: Color::Rgb(128, 128, 128),
               board_free: Color::Rgb(128, 128, 128),
               cursor_move: Color::Rgb(111, 115, 210),
               cursor_grab: Color::Rgb(210, 115, 111),
          }
     }
}

#[derive(Debug)]
pub struct UserInterface {
     pub vsplit_board_main: u16,
     pub hsplit_board_main: u16,
     pub theme: Theme,
}

impl Default for UserInterface {
     fn default() -> Self {
          Self { vsplit_board_main: 70, hsplit_board_main: 70, theme: Default::default() }
     }
}

impl UserInterface {
     pub fn draw(&self, frame: &mut Frame, app: &app::App) {
          let title = Line::from(" 90 Elo Chess Bot ");
          let block = Block::new().title(title).borders(Borders::ALL).border_set(border::DOUBLE);
          block.render(frame.area(), frame.buffer_mut());

          let inner_area = frame.area().inner(Margin::new(1, 1));

          let [left, right] = Layout::horizontal([
               Constraint::Percentage(self.hsplit_board_main),
               Constraint::Percentage(100 - self.hsplit_board_main),
          ])
          .areas(inner_area);

          frame.render_widget(&BoardView { game: &app.game, cursor: &app.cursor, theme: &self.theme }, left);
          frame.render_widget(&CapturedView { captures: &app.game.captures }, right);
     }
}

pub struct BoardView<'r> {
     game: &'r chess::Chess,
     cursor: &'r app::Selection,
     theme: &'r Theme,
}

impl<'r> Widget for &BoardView<'r> {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          let mut text = Text::default();
          for row in 0..self.game.board.rows() {
               let mut line = Line::default();
               #[allow(clippy::needless_late_init)]
               for col in 0..self.game.board.cols() {
                    let fg;
                    let bg;
                    let chr;
                    if let Some(piece) = self.game.board.get(row, col) {
                         match piece.side {
                              crate::piece::Side::White => fg = self.theme.player_white,
                              crate::piece::Side::Black => fg = self.theme.player_black,
                              _ => unreachable!(),
                         }
                         chr = format!("{} ", piece);
                    } else {
                         fg = Color::Reset;
                         chr = "  ".to_string();
                    }

                    let curr_position = board::Position { row: row as isize, col: col as isize };
                    if (app::SelectionState::Active { holding: curr_position }) == self.cursor.state {
                         bg = self.theme.cursor_grab
                    } else if curr_position == self.cursor.position {
                         bg = self.theme.cursor_move;
                    } else if (row + col).is_multiple_of(2) {
                         bg = self.theme.board_black;
                    } else {
                         bg = self.theme.board_white;
                    }

                    let span = Span::from(chr).style(Style::default().fg(fg).bg(bg));

                    line.push_span(span);
               }

               text.push_line(line);
          }

          Paragraph::new(text).centered().render(area, buf);
     }
}

pub struct CapturedView<'r> {
     captures: &'r Vec<piece::Piece>,
}

impl<'r> CapturedView<'r> {
     fn sort_captures(&self) -> (Vec<piece::Piece>, Vec<piece::Piece>) {
          let (mut white, mut black) = (Vec::new(), Vec::new());
          self.captures
               .iter()
               .filter(|piece| piece.side == piece::Side::White)
               .for_each(|&piece| white.push(piece));
          self.captures
               .iter()
               .filter(|piece| piece.side == piece::Side::Black)
               .for_each(|&piece| black.push(piece));
          white.sort_unstable();
          black.sort_unstable();
          white.reverse();
          black.reverse();

          (white, black)
     }
}

impl<'r> Widget for &CapturedView<'r> {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          let mut title = Line::from("Captured Pieces").italic();
          let mut block = Block::new().title(title.left_aligned());

          let (white, black) = self.sort_captures();

          let mut text = Text::default();

          let mut line = Line::default();
          for cap in white {
               let chr = format!("{} ", cap);
               line.push_span(Span::from(chr));
          }
          text.push_line(line);

          let mut line = Line::default();
          for cap in black {
               let chr = format!("{} ", cap);
               line.push_span(Span::from(chr));
          }
          text.push_line(line);

          Paragraph::new(text).left_aligned().block(block).render(area, buf);
     }
}

pub struct HelpView {}

impl Widget for HelpView {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          todo!()
     }
}

pub struct HistoryView {}

impl Widget for HistoryView {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          todo!()
     }
}

pub struct OptionsView {}

impl Widget for OptionsView {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          todo!()
     }
}
