use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use eye_core::{
    ChartKind, Direction, LogMARLine, SnellenLine, TumblingELine, XorShift, generate_logmar,
    generate_snellen, generate_tumbling_e, logmar_total, tumbling_correct_count,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

pub struct State {
    pub chart: ChartKind,
    pub snellen: Vec<SnellenLine>,
    pub logmar: Vec<LogMARLine>,
    pub tumbling: Vec<TumblingELine>,
    pub current_snellen: usize,
    pub current_logmar: usize,
    pub current_tumbling: usize,
    pub revealed: bool,
    pub logmar_scores: HashMap<usize, u8>,
    pub tumbling_answers: HashMap<usize, Direction>,
    pub theme: ThemeMode,
    rng: XorShift,
}

impl State {
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos() as u64);
        Self::with_seed(nanos ^ u64::from(std::process::id()).rotate_left(32))
    }

    pub fn with_seed(seed: u64) -> Self {
        let mut rng = XorShift::new(seed);
        let snellen = generate_snellen(&mut rng);
        let logmar = generate_logmar(&mut rng);
        let tumbling = generate_tumbling_e(&mut rng);
        Self {
            chart: ChartKind::Snellen,
            snellen,
            logmar,
            tumbling,
            current_snellen: 0,
            current_logmar: 0,
            current_tumbling: 0,
            revealed: false,
            logmar_scores: HashMap::new(),
            tumbling_answers: HashMap::new(),
            theme: ThemeMode::from_env(),
            rng,
        }
    }

    pub fn regenerate(&mut self) {
        self.snellen = generate_snellen(&mut self.rng);
        self.logmar = generate_logmar(&mut self.rng);
        self.tumbling = generate_tumbling_e(&mut self.rng);
        self.current_snellen = 0;
        self.current_logmar = 0;
        self.current_tumbling = 0;
        self.revealed = false;
        self.logmar_scores.clear();
        self.tumbling_answers.clear();
    }

    pub fn set_chart(&mut self, chart: ChartKind) {
        self.chart = chart;
        self.revealed = false;
    }

    pub fn current_index(&self) -> usize {
        match self.chart {
            ChartKind::Snellen => self.current_snellen,
            ChartKind::LogMAR => self.current_logmar,
            ChartKind::TumblingE => self.current_tumbling,
        }
    }

    pub fn line_count(&self) -> usize {
        match self.chart {
            ChartKind::Snellen => self.snellen.len(),
            ChartKind::LogMAR => self.logmar.len(),
            ChartKind::TumblingE => self.tumbling.len(),
        }
    }

    pub fn go_to(&mut self, index: usize) {
        let last = self.line_count().saturating_sub(1);
        let index = index.min(last);
        match self.chart {
            ChartKind::Snellen => self.current_snellen = index,
            ChartKind::LogMAR => self.current_logmar = index,
            ChartKind::TumblingE => self.current_tumbling = index,
        }
        self.revealed = false;
    }

    pub fn next_line(&mut self) {
        self.go_to(self.current_index().saturating_add(1));
    }

    pub fn previous_line(&mut self) {
        self.go_to(self.current_index().saturating_sub(1));
    }

    pub fn toggle_reveal(&mut self) {
        self.revealed = !self.revealed;
    }

    pub fn reset_scores(&mut self) {
        self.logmar_scores.clear();
        self.tumbling_answers.clear();
    }

    pub fn score_logmar(&mut self, correct: u8) {
        self.logmar_scores
            .insert(self.current_logmar, correct.min(5));
    }

    pub fn answer_tumbling(&mut self, direction: Direction) {
        self.tumbling_answers
            .insert(self.current_tumbling, direction);
    }

    pub fn snellen_line(&self) -> &SnellenLine {
        &self.snellen[self.current_snellen]
    }

    pub fn logmar_line(&self) -> &LogMARLine {
        &self.logmar[self.current_logmar]
    }

    pub fn tumbling_line(&self) -> &TumblingELine {
        &self.tumbling[self.current_tumbling]
    }

    pub fn logmar_score(&self) -> f32 {
        logmar_total(&self.logmar, &self.logmar_scores)
    }

    pub fn tumbling_correct(&self) -> usize {
        tumbling_correct_count(&self.tumbling, &self.tumbling_answers)
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_clamps_and_hides_answer() {
        let mut state = State::with_seed(1);
        state.revealed = true;
        state.next_line();
        assert_eq!(state.current_index(), 1);
        assert!(!state.revealed);
        for _ in 0..100 {
            state.next_line();
        }
        assert_eq!(state.current_index(), state.line_count() - 1);
        state.previous_line();
        assert_eq!(state.current_index(), state.line_count() - 2);
    }

    #[test]
    fn scoring_is_scoped_to_the_current_chart_line() {
        let mut state = State::with_seed(1);
        state.set_chart(ChartKind::LogMAR);
        state.score_logmar(9);
        assert_eq!(state.logmar_scores[&0], 5);
        state.set_chart(ChartKind::TumblingE);
        state.answer_tumbling(state.tumbling_line().directions[0]);
        assert_eq!(state.tumbling_correct(), 1);
        state.reset_scores();
        assert!(state.logmar_scores.is_empty());
        assert!(state.tumbling_answers.is_empty());
    }
}
