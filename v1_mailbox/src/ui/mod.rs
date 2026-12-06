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
               player_white: Color::Rgb(16, 16, 16),
               player_black: Color::Rgb(16, 16, 16),
               board_black: Color::Rgb(149, 83, 59),
               board_white: Color::Rgb(251, 194, 115),
               board_capture: Color::Rgb(255, 23, 23),
               board_free: Color::Rgb(111, 210, 115),
               cursor_move: Color::Rgb(86, 119, 173),
               cursor_grab: Color::Rgb(207, 118, 51),
          }
     }
}

#[derive(Debug)]
pub struct UserInterface {
     pub vsplit_board_main: u16,
     pub hsplit_board_main: u16,
     pub hint_text: String,
     pub theme: Theme,
     pub rev: bool,
}

impl Default for UserInterface {
     fn default() -> Self {
          Self {
               vsplit_board_main: 70,
               hsplit_board_main: 70,
               hint_text: Default::default(),
               theme: Default::default(),
               rev: false,
          }
     }
}

impl UserInterface {
     pub fn draw(&self, frame: &mut Frame, app: &app::App) {
          let title = Line::from(" 90 Elo Chess Bot ").centered();
          let block = Block::new().title(title).borders(Borders::ALL).border_set(border::DOUBLE);
          block.render(frame.area(), frame.buffer_mut());

          let inner_area = frame.area().inner(Margin::new(1, 1));

          let [q00, q11] = Layout::horizontal([
               Constraint::Percentage(self.hsplit_board_main),
               Constraint::Percentage(100 - self.hsplit_board_main),
          ])
          .areas(inner_area);
          let [q11, q12] = Layout::vertical([
               Constraint::Percentage(self.vsplit_board_main),
               Constraint::Percentage(100 - self.vsplit_board_main),
          ])
          .areas(q11);
          let [q11, qhist] = Layout::vertical([Constraint::Ratio(1, 2); 2]).areas(q11);

          frame.render_widget(
               &BoardView { game: &app.game, cursor: &app.cursor, theme: &self.theme, rev: self.rev },
               q00,
          );
          frame.render_widget(&CapturedView { captures: &app.game.captures, theme: &self.theme }, q11);
          frame.render_widget(&HelpView { hint_text: &self.hint_text }, q12);
          frame.render_widget(&HistoryView { history: &app.game.history, len: app.game.history_ptr }, qhist);
     }
}

pub struct BoardView<'r> {
     game: &'r chess::Chess,
     cursor: &'r app::Selection,
     theme: &'r Theme,
     rev: bool,
}

impl<'r> Widget for &BoardView<'r> {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          let mut game_clone = self.game.clone();
          let legal_moves = match self.cursor.state {
               app::SelectionState::Free => Vec::new(),
               app::SelectionState::Active { holding } => game_clone.legal_moves_at(holding),
          };

          let mut text = Text::default();
          if !self.rev {
               for row in 0..self.game.board.rows() {
                    let mut line = Line::default();
                    #[allow(clippy::needless_late_init)]
                    for col in 0..self.game.board.cols() {
                         let mut fg;
                         let mut bg;
                         let mut chr;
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
                         if (row + col + 1).is_multiple_of(2) {
                              bg = self.theme.board_black;
                         } else {
                              bg = self.theme.board_white;
                         }

                         if legal_moves.contains(&curr_position) {
                              fg = self.theme.board_free;
                              if let Some(piece) = self.game.board.get(row, col) {
                                   if piece.side != self.game.active {
                                        fg = self.theme.board_capture;
                                   }
                              } else {
                                   chr = " *".to_string();
                              }
                         }
                         if curr_position == self.cursor.position {
                              bg = self.theme.cursor_move;
                         }
                         if (app::SelectionState::Active { holding: curr_position }) == self.cursor.state {
                              bg = self.theme.cursor_grab
                         }

                         let span = Span::from(chr).style(Style::default().fg(fg).bg(bg));

                         line.push_span(span);
                    }

                    text.push_line(line);
               }
          } else {
               for row in (0..self.game.board.rows()).rev() {
                    let mut line = Line::default();
                    #[allow(clippy::needless_late_init)]
                    for col in (0..self.game.board.cols()).rev() {
                         let mut fg;
                         let mut bg;
                         let mut chr;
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
                         if (row + col + 1).is_multiple_of(2) {
                              bg = self.theme.board_black;
                         } else {
                              bg = self.theme.board_white;
                         }

                         if legal_moves.contains(&curr_position) {
                              fg = self.theme.board_free;
                              if let Some(piece) = self.game.board.get(row, col) {
                                   if piece.side != self.game.active {
                                        fg = self.theme.board_capture;
                                   }
                              } else {
                                   chr = " *".to_string();
                              }
                         }
                         if curr_position == self.cursor.position {
                              bg = self.theme.cursor_move;
                         }
                         if (app::SelectionState::Active { holding: curr_position }) == self.cursor.state {
                              bg = self.theme.cursor_grab
                         }

                         let span = Span::from(chr).style(Style::default().fg(fg).bg(bg));

                         line.push_span(span);
                    }

                    text.push_line(line);
               }
          }

          Paragraph::new(text).centered().render(area, buf);
     }
}

pub struct CapturedView<'r> {
     captures: &'r Vec<piece::Piece>,
     theme: &'r Theme,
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
          let mut title = Line::from("Captured Pieces").italic().left_aligned();
          let mut block = Block::new().title(title).borders(Borders::ALL).border_set(border::PLAIN);

          let (white, black) = self.sort_captures();

          let mut text = Text::default().left_aligned();

          if !white.is_empty() {
               let mut line = Line::from("White: ").fg(self.theme.board_white);
               for cap in white {
                    let chr = format!("{} ", cap);
                    line.push_span(Span::from(chr));
               }
               text.push_line(line);
          }

          if !black.is_empty() {
               let mut line = Line::from("Black: ").fg(self.theme.board_black);
               for cap in black {
                    let chr = format!("{} ", cap);
                    line.push_span(Span::from(chr));
               }
               text.push_line(line);
          }

          Paragraph::new(text).block(block).render(area, buf);
     }
}

pub struct HelpView<'r> {
     hint_text: &'r str,
}
impl<'r> Widget for &HelpView<'r> {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          let block = Block::new().borders(Borders::ALL).border_set(border::PLAIN);
          let text = Text::from(self.hint_text);
          Paragraph::new(text).left_aligned().block(block).render(area, buf);
     }
}

pub struct HistoryView<'r> {
     history: &'r Vec<chess::BoardAction>,
     len: usize,
}

impl<'r> Widget for &HistoryView<'r> {
     fn render(self, area: Rect, buf: &mut Buffer)
     where
          Self: Sized,
     {
          let max_rows = area.height as usize - 3;
          let text: Text = self.history[(self.len.saturating_sub(max_rows))..self.len]
               .iter()
               .map(|hist| Line::from(format!("{}", hist)))
               .collect();
          let block = Block::new().borders(Borders::ALL).border_set(border::PLAIN);
          Paragraph::new(text).left_aligned().block(block).render(area, buf);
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
