#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eye_core::{ChartKind, Direction};
use open_eye_chart::state::State;
use open_eye_chart::{theme, view};
use rune::{App, AppSpec, Cx, El, Key, KeyEvent};

fn direction_key(key: &Key) -> Option<Direction> {
    match key {
        Key::Right => Some(Direction::Right),
        Key::Down => Some(Direction::Down),
        Key::Left => Some(Direction::Left),
        Key::Up => Some(Direction::Up),
        _ => None,
    }
}

fn on_key(s: &mut State, event: &KeyEvent, _: &mut rune::Tx) -> bool {
    if s.chart == ChartKind::TumblingE
        && s.tumbling_line().count == 1
        && let Some(direction) = direction_key(&event.key)
    {
        s.answer_tumbling(direction);
        return true;
    }

    match &event.key {
        Key::Text(text) if text == "1" => s.set_chart(ChartKind::Snellen),
        Key::Text(text) if text == "2" => s.set_chart(ChartKind::LogMAR),
        Key::Text(text) if text == "3" => s.set_chart(ChartKind::TumblingE),
        Key::Text(text) if text == "r" => s.toggle_reveal(),
        Key::Text(text) if text == "g" => s.regenerate(),
        Key::Text(text) if text == "0" => s.reset_scores(),
        Key::Text(text) if text == "n" || text == "j" => s.next_line(),
        Key::Text(text) if text == "p" || text == "k" => s.previous_line(),
        Key::Enter => s.toggle_reveal(),
        Key::Text(text) if text == " " => s.toggle_reveal(),
        Key::Right | Key::Down => s.next_line(),
        Key::Left | Key::Up => s.previous_line(),
        _ => return false,
    }
    true
}

fn view_fn(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::eye_kit(s.theme.effective(cx.system_dark()));
    view::view(s, &kit)
}

fn main() {
    let spec = AppSpec {
        min_size: Some((760.0, 560.0)),
        on_key: Some(on_key),
        ..AppSpec::new("Open Eye Chart", (1000.0, 700.0), State::new, view_fn)
    };
    App::new(spec).run();
}
