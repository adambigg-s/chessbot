use ratatui::prelude::*;
use ratatui::symbols::border;
use ratatui::widgets::*;

use crate::app;
use crate::chess;

#[derive(Debug, Default)]
pub struct UserInterface {
     pub vsplit_main: f32,
     pub hsplit_main: f32,
}

impl UserInterface {
     pub fn draw(&self, frame: &mut Frame, app: &app::App) {
          let board_view = BoardView { game: &app.game, cursor: &app.cursor };
          frame.render_widget(&board_view, frame.area());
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

pub struct CapturedView<'r> {
     game: &'r chess::Chess,
}

pub struct HelpView {}

pub struct HistoryView {}

pub struct OptionsView {}
