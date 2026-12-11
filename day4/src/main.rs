use std::str::FromStr;

use strum::{AsRefStr, EnumCount, EnumString, FromRepr, VariantArray};

fn main() {
    println!("Hello, world!");
}

#[derive(
    Debug, Clone, Copy, PartialEq, EnumString, FromRepr, EnumCount, VariantArray, AsRefStr,
)]
#[repr(usize)]
enum Color {
    #[strum(serialize = "r")]
    Red,
    #[strum(serialize = "o")]
    Orange,
    #[strum(serialize = "y")]
    Yellow,
    #[strum(serialize = "g")]
    Green,
    #[strum(serialize = "b")]
    Blue,
    #[strum(serialize = "v")]
    Violet,
    #[strum(serialize = "?")]
    Unknown,
}

impl Color {
    //fn is_transition(a: Color, b: Color) -> bool {
    //    if a==Color::Unknown || b==Color::Unknown
    //}
}

trait DisplayColors {
    fn display_string(&self) -> String;
}
impl DisplayColors for Vec<Color> {
    fn display_string(&self) -> String {
        let mut output = String::new();
        for color in self {
            let s = color.as_ref();
            output += s;
        }
        output
    }
}

#[derive(Debug, Clone)]
struct Program {
    colors: Vec<Color>,
}

impl Program {
    fn new(colors: Vec<Color>) -> Self {
        assert!(colors.len() > 0);
        Self { colors }
    }
    fn push(&mut self, color: Color) {
        self.colors.push(color);
    }
    fn cost(&self) -> usize {
        self.colors.len()
    }
    fn len(&self) -> usize {
        self.colors.len()
    }

    fn execute(&self, length: usize) -> BarCode {
        let mut output = BarCode { colors: vec![] };
        for color in self.colors.iter().cycle().take(length) {
            output.colors.push(*color);
        }
        output
    }
}

enum MismatchReason {
    BadLength,
    BadColor {
        position: usize,
        expected: Color,
        actual: Color,
    },
}

#[derive(Debug, Clone)]
struct BarCode {
    colors: Vec<Color>,
}

impl BarCode {
    fn new(input: &str) -> Self {
        let mut colors = Vec::<Color>::new();
        for c in input.matches(|_: char| true) {
            let color = Color::from_str(c).unwrap();
            colors.push(color);
        }
        assert!(colors.len() > 0);
        Self { colors }
    }

    fn compare(&self, other: &Self) -> Option<MismatchReason> {
        if self.colors.len() != other.colors.len() {
            return Some(MismatchReason::BadLength);
        }
        let a = self.colors.display_string();
        let b = other.colors.display_string();
        println!("compare {a} {b}");
        for (position, (expected, actual)) in self
            .colors
            .iter()
            .copied()
            .zip(other.colors.clone())
            .enumerate()
        {
            if expected == Color::Unknown || actual == Color::Unknown {
                continue;
            }
            if expected != actual {
                return Some(MismatchReason::BadColor {
                    position,
                    expected,
                    actual,
                });
            }
        }
        println!("match");
        None
    }

    //fn find_transition(input: &[Color]) -> Vec<Color> {
    //    input.windows(2).position(|x| x[0]!=x[1])
    //}

    fn brute_force_solve(&self) -> Program {
        /*
            we scan for the first color mentioned, defaulting to red
        */
        let program_length = self.colors.len();
        let first_instruction = self
            .colors
            .iter()
            .copied()
            .find(|x| *x != Color::Unknown)
            .unwrap_or(Color::Red);
        let mut colors = vec![first_instruction];

        let mut candidate = Program::new(colors);
        loop {
            if candidate.len() > program_length {
                panic!("can't solve {self:?} {candidate:?}");
            }
            let output = candidate.execute(program_length);
            match self.compare(&output) {
                Some(MismatchReason::BadLength) => panic!("output wrong length"),
                Some(MismatchReason::BadColor {
                    position,
                    expected,
                    actual,
                }) => {
                    candidate.push(expected);
                    
                    //if the color was at a multiple 
                    println!("{position} expect {expected:?} actual {actual:?}")

                },
                None => break,
            }
        }

        candidate
    }
}

fn calculate_optimal_cost(input: &str) -> usize {
    let barcode = BarCode::new(input);
    let program = barcode.brute_force_solve();
    program.cost()
}

#[test]
fn test() {
    fn assert_cost(expected_cost: usize, input: &str) {
        let actual_cost = calculate_optimal_cost(input);
        assert_eq!(actual_cost, expected_cost);
    }
    assert_cost(3, "rgbrgbrgbr");
    assert_cost(2, "?rv");
    assert_cost(5, "o??v???y");
    assert_cost(4, "??bg?v??");
    assert_cost(1, "??b?????");
    assert_cost(1, "???");
}
