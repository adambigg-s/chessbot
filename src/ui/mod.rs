use ratatui::prelude::*;
use ratatui::symbols::border;
use ratatui::widgets::*;

use crate::app;
use crate::chess;

#[derive(Debug)]
pub struct UserInterface {}

impl UserInterface {
        pub fn draw(&self, frame: &mut Frame, app: &app::App) {
                let board_view = BoardView { game: &app.game };
                frame.render_widget(board_view, frame.area());
        }
}

pub struct BoardView<'r> {
        game: &'r chess::Chess,
}

impl<'r> Widget for BoardView<'r> {
        fn render(self, area: Rect, buf: &mut Buffer)
        where
                Self: Sized,
        {
                let title = Line::from(" 90 Elo Chess Engine ").bold();
                let block = Block::bordered()
                        .title(title.centered())
                        .border_set(border::DOUBLE);

                let mut text = Text::default();
                for row in (0..self.game.board.rows()).rev() {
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
                                                if (row + col).is_multiple_of(2) {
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

                Paragraph::new(text)
                        .centered()
                        .block(block)
                        .render(area, buf);
        }
}
