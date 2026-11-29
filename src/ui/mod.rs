#![allow(unused)]

use ratatui::prelude::*;
use ratatui::symbols::border;
use ratatui::widgets::*;

use crate::app;
use crate::board;
use crate::chess;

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
          frame.render_widget(
               &BoardView { game: &app.game, cursor: &app.cursor, theme: &self.theme },
               frame.area(),
          );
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
          let title = Line::from(" 90 Elo Chess Engine ").bold();
          let block = Block::bordered().title(title.centered()).border_set(border::DOUBLE);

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

          Paragraph::new(text).centered().block(block).render(area, buf);
     }
}

pub struct CapturedView {}

impl Widget for CapturedView {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          todo!()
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
