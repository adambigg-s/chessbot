use ratatui::prelude::*;
use ratatui::symbols::border;
use ratatui::widgets::*;

use crate::app;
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
               player_white: Default::default(),
               player_black: Default::default(),
               board_black: Default::default(),
               board_white: Default::default(),
               board_capture: Default::default(),
               board_free: Default::default(),
               cursor_move: Default::default(),
               cursor_grab: Default::default(),
          }
     }
}

#[derive(Debug, Default)]
pub struct UserInterface {
     pub vsplit_board_main: u16,
     pub hsplit_board_main: u16,
     pub theme: Theme,
}

impl UserInterface {
     pub fn draw(&self, frame: &mut Frame, app: &app::App) {
          frame.render_widget(&BoardView { game: &app.game, cursor: &app.cursor }, frame.area());
     }
}

pub struct BoardView<'r> {
     game: &'r chess::Chess,
     cursor: &'r app::Selection,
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
               for col in 0..self.game.board.cols() {
                    let span = Span::from({
                         match self.game.board.get(row, col) {
                              Some(piece) => format!("{} ", piece),
                              None => "  ".to_string(),
                         }
                    })
                    .style({
                         Style::new().fg(Color::Reset).bg(
                              if row == self.cursor.position.row as usize
                                   && col == self.cursor.position.col as usize
                              {
                                   Color::Rgb(64, 64, 128)
                              } else if (row + col).is_multiple_of(2) {
                                   Color::Rgb(32, 32, 32)
                              } else {
                                   Color::Rgb(128, 128, 128)
                              },
                         )
                    });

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
