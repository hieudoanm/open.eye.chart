use eye_core::{ChartKind, Direction, spaced_letters};
use rune::{Color, El, Family, TextStyle, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use crate::state::State;
use crate::theme;

fn heading(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).lh(size * 1.15)
}

fn optotype_font(size: f32) -> TextStyle {
    TextStyle::new(size, 430.0)
        .lh(size * 1.05)
        .family(Family::Named("Georgia, Times New Roman, serif"))
}

fn label(content: impl Into<String>, k: &Kit) -> El {
    text(content.into().to_uppercase())
        .font(k.ty.caption().tracking(0.8))
        .color(k.c.text_faint)
        .truncate()
}

fn optotype_color(revealed: bool, base: Color) -> Color {
    theme::with_alpha(base, if revealed { 1.0 } else { 0.12 })
}

fn metric(k: &Kit, title: &'static str, value: impl Into<String>) -> El {
    col()
        .items_center()
        .gap(2.0)
        .child(
            text(title.to_uppercase())
                .font(k.ty.caption())
                .color(k.c.text_faint),
        )
        .child(
            text(value.into())
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
}

fn logo(k: &Kit) -> El {
    col()
        .size(42.0, 42.0)
        .center()
        .fill(theme::accent())
        .radius(14.0)
        .child(
            text("E")
                .font(heading(24.0, 700.0))
                .color(Color::WHITE)
                .key("eye-chart-mark"),
        )
        .border(1.0, theme::with_alpha(k.c.text_base, 0.08))
}

fn header(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(logo(k))
        .child(
            col()
                .items_start()
                .gap(2.0)
                .child(
                    text("Open Eye Chart")
                        .font(heading(21.0, 650.0))
                        .color(k.c.text_base),
                )
                .child(
                    text("Visual-acuity screening — Snellen, LogMAR and Tumbling E")
                        .font(k.ty.caption())
                        .color(k.c.text_faint)
                        .truncate(),
                ),
        )
        .child(el().grow(1.0))
        .child(
            Button::new("New chart")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.regenerate())
                .build(k)
                .key("new-chart"),
        )
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k)
                .key("theme"),
        )
}

fn chart_button(kind: ChartKind, active: ChartKind, k: &Kit) -> El {
    Button::new(kind.short_title())
        .variant(if kind == active {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Outline
        })
        .control_size(ControlSize::Small)
        .on_press(move |s: &mut State| s.set_chart(kind))
        .build(k)
        .key(format!("chart-{}", kind.short_title()))
}

fn chart_switcher(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .children(
            ChartKind::ALL
                .iter()
                .map(|kind| chart_button(*kind, s.chart, k))
                .collect::<Vec<_>>(),
        )
        .child(
            text(s.chart.description())
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .truncate(),
        )
}

fn meta_separator(_k: &Kit) -> El {
    el().size(1.0, 28.0)
        .fill(theme::with_alpha(theme::accent(), 0.28))
        .key("meta-separator")
        .shrink()
}

fn chart_frame(children: Vec<El>, k: &Kit) -> El {
    col()
        .w_full()
        .grow(1.0)
        .flex_basis(0.0)
        .min_h(0.0)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(18.0)
        .clip_rounded(18.0)
        .padding(18.0)
        .children(children)
}

fn chart_title(kind: ChartKind, k: &Kit) -> El {
    row().w_full().justify_center().child(
        text(format!("{} Visual Acuity Chart", kind.short_title()).to_uppercase())
            .font(k.ty.caption().tracking(1.4))
            .color(theme::with_alpha(theme::accent(), 0.72)),
    )
}

fn divider(_k: &Kit) -> El {
    row()
        .w(220.0)
        .items_center()
        .gap(8.0)
        .child(
            el().grow(1.0)
                .h(1.0)
                .fill(theme::with_alpha(theme::accent(), 0.24)),
        )
        .child(el().size(5.0, 5.0).radius(999.0).fill(theme::accent()))
        .child(
            el().grow(1.0)
                .h(1.0)
                .fill(theme::with_alpha(theme::accent(), 0.24)),
        )
        .key("divider")
}

fn reveal_button(s: &State, k: &Kit) -> El {
    Button::new(if s.revealed {
        "Hide answer"
    } else {
        "Reveal answer"
    })
    .variant(ButtonVariant::Outline)
    .control_size(ControlSize::Small)
    .on_press(|s: &mut State| s.toggle_reveal())
    .build(k)
    .key("reveal")
}

fn snellen_body(s: &State, k: &Kit) -> El {
    let line = s.snellen_line();
    let letters = spaced_letters(&line.letters);
    let optotype = text(letters)
        .font(optotype_font(line.size))
        .color(optotype_color(s.revealed, k.c.text_base))
        .key("snellen-optotype");

    chart_frame(
        vec![
            chart_title(ChartKind::Snellen, k),
            el().grow(1.0),
            row()
                .w_full()
                .justify_center()
                .items_center()
                .gap(14.0)
                .child(metric(k, "Snellen", line.label))
                .child(meta_separator(k))
                .child(metric(
                    k,
                    "Line",
                    format!("{} / {}", s.current_snellen + 1, s.snellen.len()),
                )),
            divider(k),
            col()
                .w_full()
                .center()
                .child(optotype)
                .grow(1.0)
                .flex_basis(0.0),
            col().w_full().center().gap(10.0).child(reveal_button(s, k)),
            el().grow(1.0),
        ],
        k,
    )
}

fn score_buttons(s: &State, k: &Kit) -> El {
    let mut buttons = row().items_center().gap(6.0);
    for correct in 0_u8..=5 {
        let selected = s.logmar_scores.get(&s.current_logmar) == Some(&correct);
        buttons = buttons.child(
            Button::new(correct.to_string())
                .variant(if selected {
                    ButtonVariant::Contrast
                } else {
                    ButtonVariant::Outline
                })
                .control_size(ControlSize::Small)
                .on_press(move |s: &mut State| s.score_logmar(correct))
                .build(k)
                .key(format!("score-{correct}")),
        );
    }
    buttons
}

fn logmar_body(s: &State, k: &Kit) -> El {
    let line = s.logmar_line();
    let letters = spaced_letters(&line.letters);
    let optotype = text(letters)
        .font(optotype_font(line.size))
        .color(optotype_color(s.revealed, k.c.text_base))
        .key("logmar-optotype");

    chart_frame(
        vec![
            chart_title(ChartKind::LogMAR, k),
            el().grow(1.0),
            row()
                .w_full()
                .justify_center()
                .items_center()
                .gap(14.0)
                .child(metric(k, "LogMAR", line.logmar))
                .child(meta_separator(k))
                .child(metric(k, "Snellen", line.snellen))
                .child(meta_separator(k))
                .child(metric(
                    k,
                    "Line",
                    format!("{} / {}", s.current_logmar + 1, s.logmar.len()),
                )),
            divider(k),
            col()
                .w_full()
                .center()
                .child(optotype)
                .grow(1.0)
                .flex_basis(0.0),
            col()
                .w_full()
                .center()
                .gap(10.0)
                .child(label("Letters read correctly", k))
                .child(score_buttons(s, k))
                .child(reveal_button(s, k)),
            el().grow(1.0),
        ],
        k,
    )
}

fn answer_button(direction: Direction, selected: Option<Direction>, k: &Kit) -> El {
    Button::new(direction.label())
        .variant(if selected == Some(direction) {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Outline
        })
        .control_size(ControlSize::Small)
        .on_press(move |s: &mut State| s.answer_tumbling(direction))
        .build(k)
        .key(format!("answer-{}", direction.label()))
}

fn direction_pad(s: &State, k: &Kit) -> El {
    let selected = s.tumbling_answers.get(&s.current_tumbling).copied();
    let correct = selected == s.tumbling_line().directions.first().copied();
    let feedback = if let Some(direction) = selected {
        if correct {
            text("✓ correct").font(k.ty.small).color(theme::success())
        } else {
            text(format!("✗ answered {}", direction.label()))
                .font(k.ty.small)
                .color(theme::danger())
        }
    } else {
        text(" ").font(k.ty.small).color(k.c.text_faint)
    };

    col()
        .items_center()
        .gap(7.0)
        .child(label("Which way does the E point?", k))
        .child(answer_button(Direction::Up, selected, k))
        .child(
            row()
                .items_center()
                .gap(34.0)
                .child(answer_button(Direction::Left, selected, k))
                .child(el().w(34.0).center().child(feedback))
                .child(answer_button(Direction::Right, selected, k)),
        )
        .child(answer_button(Direction::Down, selected, k))
}

fn tumbling_body(s: &State, k: &Kit) -> El {
    let line = s.tumbling_line();
    let mut optotypes = row()
        .items_center()
        .justify_center()
        .gap((line.size * 0.32).max(6.0));
    for direction in &line.directions {
        optotypes = optotypes.child(
            text("E")
                .font(optotype_font(line.size))
                .color(optotype_color(s.revealed, k.c.text_base))
                .rotate(direction.radians()),
        );
    }

    let mut controls = col().w_full().center().gap(10.0);
    if line.count == 1 && !s.revealed {
        controls = controls.child(direction_pad(s, k));
    }
    if s.revealed {
        controls = controls.child(
            row().items_center().gap(10.0).children(
                line.directions
                    .iter()
                    .map(|direction| {
                        text(direction.label())
                            .font(k.ty.body_medium)
                            .color(theme::accent_hot())
                    })
                    .collect::<Vec<El>>(),
            ),
        );
    }
    controls = controls.child(reveal_button(s, k));

    chart_frame(
        vec![
            chart_title(ChartKind::TumblingE, k),
            el().grow(1.0),
            row()
                .w_full()
                .justify_center()
                .items_center()
                .gap(14.0)
                .child(metric(k, "Snellen", line.label))
                .child(meta_separator(k))
                .child(metric(
                    k,
                    "Line",
                    format!("{} / {}", s.current_tumbling + 1, s.tumbling.len()),
                )),
            divider(k),
            col()
                .w_full()
                .center()
                .child(optotypes)
                .grow(1.0)
                .flex_basis(0.0),
            controls,
            el().grow(1.0),
        ],
        k,
    )
}

fn chart_body(s: &State, k: &Kit) -> El {
    match s.chart {
        ChartKind::Snellen => snellen_body(s, k),
        ChartKind::LogMAR => logmar_body(s, k),
        ChartKind::TumblingE => tumbling_body(s, k),
    }
}

fn dots(s: &State, k: &Kit) -> El {
    let mut dots = row().items_center().gap(7.0);
    let current = s.current_index();
    for index in 0..s.line_count() {
        let answered = match s.chart {
            ChartKind::Snellen => false,
            ChartKind::LogMAR => s.logmar_scores.contains_key(&index),
            ChartKind::TumblingE => s.tumbling_answers.contains_key(&index),
        };
        let color = if index == current {
            theme::accent()
        } else if answered {
            theme::with_alpha(theme::accent(), 0.54)
        } else {
            theme::with_alpha(k.c.text_base, 0.18)
        };
        let size = if index == current { 8.0 } else { 6.0 };
        dots = dots.child(
            el().size(size, size)
                .radius(999.0)
                .fill(color)
                .on_press(move |s: &mut State| s.go_to(index))
                .key(format!("dot-{index}")),
        );
    }
    dots
}

fn score_summary(s: &State, k: &Kit) -> El {
    let content = match s.chart {
        ChartKind::Snellen => "unscored screening".to_owned(),
        ChartKind::LogMAR => format!(
            "score {:.2} · {} lines",
            s.logmar_score(),
            s.logmar_scores.len()
        ),
        ChartKind::TumblingE => format!(
            "{} / {} correct",
            s.tumbling_correct(),
            s.tumbling_answers.len()
        ),
    };
    col()
        .items_start()
        .gap(1.0)
        .child(label("Score", k))
        .child(text(content).font(k.ty.small).color(theme::accent_hot()))
}

fn footer(s: &State, k: &Kit) -> El {
    let current = s.current_index();
    let count = s.line_count();
    col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(score_summary(s, k))
                .child(el().grow(1.0))
                .child(dots(s, k))
                .child(el().grow(1.0))
                .child(
                    Button::new("Reset")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut State| s.reset_scores())
                        .build(k)
                        .key("reset"),
                ),
        )
        .child(
            row()
                .w_full()
                .items_center()
                .justify_center()
                .gap(18.0)
                .child(
                    Button::new("← Prev")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut State| s.previous_line())
                        .build(k)
                        .key("previous"),
                )
                .child(
                    text(format!("{} / {}", current + 1, count))
                        .font(k.ty.small)
                        .color(k.c.text_faint),
                )
                .child(
                    Button::new("Next →")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut State| s.next_line())
                        .build(k)
                        .key("next"),
                ),
        )
        .child(
            row().w_full().justify_center().child(
                text("1/2/3 charts · n/p or arrows navigate · r reveal · g regenerate · 0 reset")
                    .font(k.ty.caption())
                    .color(theme::with_alpha(k.c.text_base, 0.28)),
            ),
        )
}

pub fn view(s: &State, k: &Kit) -> El {
    col()
        .w_full()
        .h_full()
        .fill(k.c.page)
        .padding(18.0)
        .gap(14.0)
        .child(header(s, k))
        .child(chart_switcher(s, k))
        .child(chart_body(s, k))
        .child(footer(s, k))
}
