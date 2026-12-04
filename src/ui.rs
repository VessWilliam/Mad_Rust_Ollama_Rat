use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::{
    app::App,
    constant::{
        ART, BACK_GROUND_COLOUR, ITEM_COLOUR, MENU, SELECT_COLOUR, TEXT_DIM, TEXT_LIGHT,
        TITLE_COLOUR,
    },
};

pub fn draw_main(frame: &mut Frame, app: &App) {
    let inner = draw_border(frame);

    let [art, menu, output, footer] = Layout::vertical([
        Constraint::Length(ART.lines().count() as u16 + 1),
        Constraint::Length(MENU.len() as u16 + 1),
        Constraint::Min(0),
        Constraint::Length(2),
    ])
    .areas(inner);

    frame.render_widget(
        Paragraph::new(ART)
            .fg(TITLE_COLOUR)
            .centered()
            .alignment(Alignment::Center),
        art,
    );

    draw_menu(frame, app, menu);
    draw_output(frame, app, output);
    draw_footer(frame, footer)
}

fn draw_border(frame: &mut Frame<'_>) -> Rect {
    let outer = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().dark_gray())
        .style(Style::new().bg(BACK_GROUND_COLOUR))
        .title("⚫ Make Ollama Auto Complete ⚫".fg(TITLE_COLOUR).bold());

    let inner = outer.inner(frame.area()).inner(Margin::new(2, 1));
    frame.render_widget(outer, frame.area());
    inner
}

fn draw_menu(frame: &mut Frame, app: &App, menu: Rect) {
    let items: Vec<Line> = MENU
        .iter()
        .enumerate()
        .map(|(i, item)| {
            if i == app.selected {
                Line::from(format!("$> {item}"))
                    .white()
                    .bold()
                    .fg(SELECT_COLOUR)
            } else {
                Line::from(format!("  {item}")).fg(ITEM_COLOUR)
            }
        })
        .collect();

    frame.render_widget(Paragraph::new(items), menu);
}

fn draw_output(frame: &mut Frame, app: &App, output: Rect) {
    let lines: Vec<Line> = app
        .output
        .iter()
        .map(|l| Line::from(format!("  {l}")).dark_gray())
        .collect();

    frame.render_widget(Paragraph::new(lines), output);
}

fn draw_footer(frame: &mut Frame, footer: Rect) {
    let hint = Line::from(vec![
        "Up/Down".fg(TEXT_LIGHT).bold(),
        " move   ".fg(TEXT_DIM),
        "Enter".fg(TEXT_LIGHT).bold(),
        " run   ".fg(TEXT_DIM),
        "Q".fg(TEXT_LIGHT).bold(),
        " quit".fg(TEXT_DIM),
    ]);
    frame.render_widget(
        Paragraph::new(hint).block(
            Block::new()
                .borders(Borders::TOP)
                .border_style(Style::new().dark_gray()),
        ),
        footer,
    );
}
