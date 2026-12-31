//! Pure visual-acuity chart generation and scoring, ported from the
//! ophthalmology vision games in `companion.duolingo.com`.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChartKind {
    Snellen,
    LogMAR,
    TumblingE,
}

impl ChartKind {
    pub const ALL: [Self; 3] = [Self::Snellen, Self::LogMAR, Self::TumblingE];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Snellen => "Snellen Chart",
            Self::LogMAR => "LogMAR Chart",
            Self::TumblingE => "Tumbling E Chart",
        }
    }

    pub const fn short_title(self) -> &'static str {
        match self {
            Self::Snellen => "Snellen",
            Self::LogMAR => "LogMAR",
            Self::TumblingE => "Tumbling E",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Snellen => "Classic letter chart from 20/200 to 20/10 for quick screening.",
            Self::LogMAR => {
                "Five letters per line with logarithmic spacing and per-letter scoring."
            }
            Self::TumblingE => "Direction-based E optotypes for non-readers and children.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Right,
    Down,
    Left,
    Up,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::Right, Self::Down, Self::Left, Self::Up];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Right => "→",
            Self::Down => "↓",
            Self::Left => "←",
            Self::Up => "↑",
        }
    }

    /// Clockwise rotation of the upright capital E, matching CSS positive rotation.
    pub const fn radians(self) -> f32 {
        match self {
            Self::Right => 0.0,
            Self::Down => std::f32::consts::FRAC_PI_2,
            Self::Left => std::f32::consts::PI,
            Self::Up => -std::f32::consts::FRAC_PI_2,
        }
    }
}

/// Small deterministic RNG. It is not cryptographic; it only varies optotypes.
#[derive(Clone, Debug)]
pub struct XorShift(u64);

impl XorShift {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn below(&mut self, upper: usize) -> usize {
        debug_assert!(upper > 0);
        (self.next_u64() % upper as u64) as usize
    }

    pub fn shuffle(&mut self, values: &mut [char]) {
        for index in (1..values.len()).rev() {
            let swap = self.below(index + 1);
            values.swap(index, swap);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineSpec {
    pub size: f32,
    pub count: usize,
    pub label: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnellenLine {
    pub size: f32,
    pub count: usize,
    pub label: &'static str,
    pub letters: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LogMARLine {
    pub size: f32,
    pub logmar: &'static str,
    pub snellen: &'static str,
    pub score: f32,
    pub letters: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TumblingELine {
    pub size: f32,
    pub count: usize,
    pub label: &'static str,
    pub directions: Vec<Direction>,
}

pub const SNELLEN_SPECS: &[LineSpec] = &[
    LineSpec {
        size: 144.0,
        count: 1,
        label: "20/200",
    },
    LineSpec {
        size: 96.0,
        count: 2,
        label: "20/100",
    },
    LineSpec {
        size: 72.0,
        count: 3,
        label: "20/70",
    },
    LineSpec {
        size: 51.0,
        count: 4,
        label: "20/50",
    },
    LineSpec {
        size: 40.0,
        count: 5,
        label: "20/40",
    },
    LineSpec {
        size: 29.0,
        count: 6,
        label: "20/30",
    },
    LineSpec {
        size: 22.0,
        count: 7,
        label: "20/25",
    },
    LineSpec {
        size: 18.0,
        count: 8,
        label: "20/20",
    },
    LineSpec {
        size: 13.0,
        count: 9,
        label: "20/15",
    },
    LineSpec {
        size: 10.0,
        count: 10,
        label: "20/10",
    },
];

pub const TUMBLING_E_SPECS: &[LineSpec] = SNELLEN_SPECS;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogMARSpec {
    pub size: f32,
    pub logmar: &'static str,
    pub snellen: &'static str,
    pub score: f32,
}

pub const LOGMAR_SPECS: &[LogMARSpec] = &[
    LogMARSpec {
        size: 144.0,
        logmar: "1.0",
        snellen: "20/200",
        score: 1.0,
    },
    LogMARSpec {
        size: 112.0,
        logmar: "0.9",
        snellen: "20/160",
        score: 0.9,
    },
    LogMARSpec {
        size: 88.0,
        logmar: "0.8",
        snellen: "20/125",
        score: 0.8,
    },
    LogMARSpec {
        size: 67.0,
        logmar: "0.7",
        snellen: "20/100",
        score: 0.7,
    },
    LogMARSpec {
        size: 51.0,
        logmar: "0.6",
        snellen: "20/80",
        score: 0.6,
    },
    LogMARSpec {
        size: 40.0,
        logmar: "0.5",
        snellen: "20/63",
        score: 0.5,
    },
    LogMARSpec {
        size: 30.0,
        logmar: "0.4",
        snellen: "20/50",
        score: 0.4,
    },
    LogMARSpec {
        size: 22.0,
        logmar: "0.3",
        snellen: "20/40",
        score: 0.3,
    },
    LogMARSpec {
        size: 18.0,
        logmar: "0.2",
        snellen: "20/32",
        score: 0.2,
    },
    LogMARSpec {
        size: 13.0,
        logmar: "0.1",
        snellen: "20/25",
        score: 0.1,
    },
    LogMARSpec {
        size: 10.0,
        logmar: "0.0",
        snellen: "20/20",
        score: 0.0,
    },
    LogMARSpec {
        size: 7.0,
        logmar: "-0.1",
        snellen: "20/16",
        score: -0.1,
    },
    LogMARSpec {
        size: 6.0,
        logmar: "-0.2",
        snellen: "20/12",
        score: -0.2,
    },
    LogMARSpec {
        size: 4.0,
        logmar: "-0.3",
        snellen: "20/10",
        score: -0.3,
    },
];

pub const SNELLEN_LETTERS: &[char] = &[
    'C', 'D', 'E', 'F', 'H', 'K', 'L', 'N', 'O', 'P', 'R', 'S', 'T', 'U', 'V',
];

pub const LOGMAR_LETTERS: &[char] = &['C', 'D', 'E', 'F', 'H', 'K', 'N', 'P', 'R', 'S', 'V', 'Z'];

fn random_letters(rng: &mut XorShift, count: usize, pool: &[char]) -> String {
    (0..count)
        .map(|_| pool[rng.below(pool.len())])
        .collect::<String>()
}

pub fn generate_snellen(rng: &mut XorShift) -> Vec<SnellenLine> {
    SNELLEN_SPECS
        .iter()
        .map(|spec| SnellenLine {
            size: spec.size,
            count: spec.count,
            label: spec.label,
            letters: random_letters(rng, spec.count, SNELLEN_LETTERS),
        })
        .collect()
}

pub fn generate_logmar(rng: &mut XorShift) -> Vec<LogMARLine> {
    LOGMAR_SPECS
        .iter()
        .map(|spec| {
            let mut pool = LOGMAR_LETTERS.to_vec();
            rng.shuffle(&mut pool);
            LogMARLine {
                size: spec.size,
                logmar: spec.logmar,
                snellen: spec.snellen,
                score: spec.score,
                letters: pool.iter().take(5).collect(),
            }
        })
        .collect()
}

pub fn generate_tumbling_e(rng: &mut XorShift) -> Vec<TumblingELine> {
    TUMBLING_E_SPECS
        .iter()
        .map(|spec| TumblingELine {
            size: spec.size,
            count: spec.count,
            label: spec.label,
            directions: (0..spec.count)
                .map(|_| Direction::ALL[rng.below(Direction::ALL.len())])
                .collect(),
        })
        .collect()
}

/// Total LogMAR score as implemented by the source app: the line's LogMAR value
/// plus the whole-line penalty, less credit for each correct letter.
pub fn logmar_total(lines: &[LogMARLine], scores: &HashMap<usize, u8>) -> f32 {
    scores
        .iter()
        .filter_map(|(index, correct)| {
            lines
                .get(*index)
                .map(|line| line.score - (f32::from(*correct) * 0.02 - 0.1))
        })
        .sum()
}

pub fn tumbling_correct_count(
    lines: &[TumblingELine],
    answers: &HashMap<usize, Direction>,
) -> usize {
    answers
        .iter()
        .filter(|(index, answer)| {
            lines.get(**index).and_then(|line| line.directions.first()) == Some(answer)
        })
        .count()
}

pub fn spaced_letters(letters: &str) -> String {
    letters
        .chars()
        .map(|letter| letter.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_charts_match_source_dimensions() {
        let mut rng = XorShift::new(42);
        let snellen = generate_snellen(&mut rng);
        let logmar = generate_logmar(&mut rng);
        let tumbling = generate_tumbling_e(&mut rng);

        assert_eq!(snellen.len(), 10);
        assert_eq!(logmar.len(), 14);
        assert_eq!(tumbling.len(), 10);
        assert_eq!(snellen[0].letters.len(), 1);
        assert_eq!(snellen[9].letters.len(), 10);
        assert!(logmar.iter().all(|line| line.letters.len() == 5));
        assert!(
            tumbling
                .iter()
                .all(|line| line.directions.len() == line.count)
        );
    }

    #[test]
    fn logmar_scoring_matches_source_formula() {
        let mut rng = XorShift::new(7);
        let lines = generate_logmar(&mut rng);
        let mut scores = HashMap::new();
        scores.insert(0, 5_u8);
        scores.insert(1, 3_u8);
        let expected = (1.0 - (5.0 * 0.02 - 0.1)) + (0.9 - (3.0 * 0.02 - 0.1));
        assert!((logmar_total(&lines, &scores) - expected).abs() < 0.0001);
    }

    #[test]
    fn tumbling_correct_counts_only_single_line_answers() {
        let lines = vec![
            TumblingELine {
                size: 1.0,
                count: 1,
                label: "20/200",
                directions: vec![Direction::Up],
            },
            TumblingELine {
                size: 1.0,
                count: 2,
                label: "20/100",
                directions: vec![Direction::Up, Direction::Down],
            },
        ];
        let mut answers = HashMap::new();
        answers.insert(0, Direction::Up);
        answers.insert(1, Direction::Up);
        assert_eq!(tumbling_correct_count(&lines, &answers), 2);
    }
}
