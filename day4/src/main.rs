use std::{collections::HashMap, str::FromStr};

use strum::{AsRefStr, EnumCount, EnumString, FromRepr, VariantArray};

fn main() {
    let mut input = std::fs::read_to_string("day4/input").unwrap();
    //let answer_a = score_input_simple(&input);
    //println!("answer_a: {answer_a}");
    input = input.replace("\n", "");
    let answer_b = solve_via_fragment(&input);
    println!("answer_b: {answer_b}");
}

fn score_input_simple(input: &str) -> usize {
    let mut total_cost = 0;
    for (i, line) in input.lines().enumerate() {
        let barcode = BarCode::new(line);
        print!("{i}, {:16} => ", barcode.colors.display_string());
        let program = barcode.blind_brute_force_solve(false);
        let cost = program.cost();
        total_cost += cost;
        println!("{:16}", program.colors.display_string());
    }
    total_cost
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
    const COUNT: usize = Color::Unknown as usize;
    fn increment(self) -> Option<Self> {
        let next = self as usize + 1;
        if next >= Self::COUNT {
            None
        } else {
            Color::from_repr(next).unwrap().into()
        }
    }

    fn increment_slice(input: &mut [Self]) -> bool {
        for c in input.iter_mut().rev() {
            match c.increment() {
                Some(next) => {
                    *c = next;
                    return true;
                }
                None => *c = Color::Red,
            }
        }
        false
    }

    fn slice_all_compatible(input: &[Self]) -> bool {
        let mut first_seen = None::<Color>;
        for color in input {
            if *color == Color::Unknown {
                continue;
            }
            match first_seen {
                Some(item) => {
                    if item != *color {
                        return false;
                    }
                }
                None => first_seen = Some(*color),
            }
        }
        true
    }
}

#[test]
fn test_increment() {
    let mut x = [Color::Red, Color::Red];
    loop {
        println!("{}", x.display_string());
        if !Color::increment_slice(&mut x) {
            break;
        }
    }
}

//was having trouble with iteratively building programs (it felt workable, but cl)
//we build a tree and maybe find ways to simplifer
enum ProgramPattern {
    Single(Color),
    Pattern(Vec<ProgramPattern>),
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
impl DisplayColors for [Color] {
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
    fn new_color(colors: Vec<Color>) -> Self {
        assert!(colors.len() > 0);
        Self { colors }
    }

    fn new(input: &str) -> Self {
        let mut colors = Vec::<Color>::new();
        for c in input.matches(|_: char| true) {
            let color = Color::from_str(c).unwrap();
            colors.push(color);
        }
        assert!(colors.len() > 0);
        Self { colors }
    }

    fn len(&self) -> usize {
        self.colors.len()
    }

    fn compare(&self, other: &Self) -> Option<MismatchReason> {
        if self.colors.len() != other.colors.len() {
            return Some(MismatchReason::BadLength);
        }
        let a = self.colors.display_string();
        let b = other.colors.display_string();
        //println!("compare {a} {b}");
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
        //println!("match");
        None
    }

    //fn find_transition(input: &[Color]) -> Vec<Color> {
    //    input.windows(2).position(|x| x[0]!=x[1])
    //}

    fn seeded_brute_force_solve(&self, must_repeat: bool) -> Program {
        let unknown_length = self.colors.iter().copied().filter(|x| *x==Color::Unknown).count();
        let max_program_len = self.len();
        let mut program_fragment = vec![Color::Red; unknown_length];
        let mut diagnostic_counter = 0usize;
        let now = std::time::Instant::now();
        loop {
            diagnostic_counter += 1;
            if diagnostic_counter.is_multiple_of(1_0_000) {
                println!("{diagnostic_counter} {:?}", now.elapsed());
            }

            let mut full_program = self.colors.clone();
            let mut fragment_index = 0;
            for color in full_program.iter_mut() {
                if *color==Color::Unknown {
                    *color = *program_fragment.get(fragment_index).unwrap();
                    fragment_index += 1;
                }
            }
            assert_eq!(fragment_index, program_fragment.len());

            let candidate = Program::new(full_program);
            let output = candidate.execute(max_program_len);
            if self.compare(&output).is_none() {
                let output = candidate.execute(max_program_len+1);
                let start_color = output.colors.first().unwrap();
                let repeat_color = output.colors.last().unwrap();
                if !must_repeat {
                    return candidate;
                } else if must_repeat && start_color==repeat_color {
                    return candidate;
                }
            }

            if !Color::increment_slice(program_fragment.as_mut_slice()) {
                break;
            }
        }
        println!("barcode {}", self.colors.display_string());
        panic!("no solution found");
    }


    fn blind_brute_force_solve(&self, must_repeat: bool) -> Program {
        let _solutions = HashMap::<usize, Program>::new();
        let max_program_len = self.len();
        let mut diagnostic_counter = 0usize;
        let now = std::time::Instant::now();
        for step_length in 1..=max_program_len {
            let mut program = vec![Color::Red; step_length];
            loop {
                diagnostic_counter += 1;
                if diagnostic_counter.is_multiple_of(1_000_000) {
                    println!("{diagnostic_counter} {:?}", now.elapsed());
                }
                //println!("{}", program.display_string());

                let candidate = Program::new(program.clone());
                let output = candidate.execute(max_program_len);
                if self.compare(&output).is_none() {
                    let output = candidate.execute(max_program_len+1);
                    let start_color = output.colors.first().unwrap();
                    let repeat_color = output.colors.last().unwrap();
                    if !must_repeat {
                        return candidate;
                    } else if must_repeat && start_color==repeat_color {
                        return candidate;
                    }
                }
                if !Color::increment_slice(program.as_mut_slice()) {
                    break;
                }
            }
        }
        println!("barcode {}", self.colors.display_string());
        panic!("no solution found");
    }

    fn brute_force_solve_old(&self) -> Program {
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
        let colors = vec![first_instruction];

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
                }
                None => break,
            }
        }

        candidate
    }
}

#[derive(Debug, Clone)]
struct RepeatingFragment {
    length: usize,
    must_repeat: bool,
    positional_constraints: Vec<Vec<Color>>,
}

impl RepeatingFragment {
    fn brute_force_smallest_program(&self) -> Program {
        let colors: Vec<Color> = self.positional_constraints.iter().map(|x| {
            x.iter().copied().find(|x| *x!=Color::Unknown).unwrap_or(Color::Unknown)
        }).collect();
        let equivalent_barcode = BarCode::new_color(colors);
        let program = equivalent_barcode.seeded_brute_force_solve(self.must_repeat);
        program
    }
}

fn find_repeating_fragment(input: &str) -> RepeatingFragment {
    let mut required_step_size = input.len();
    let mut constraints = Vec::new();
    for step in 1..=input.len() {
        println!("{step}/{}", input.len());
        //for x in &colors {
        //    println!("{}", x.as_ref());
        //}
        constraints = Vec::new();
        let mut valid = true;
        for offset in 0..step {
            
            let colors: Vec<Color> = input
                .chars()
                .skip(offset)
                .step_by(step)
                .map(|x| x.to_string())
                .map(|x| Color::from_str(&x).unwrap())
                .collect();
            if !Color::slice_all_compatible(&colors) {
                valid = false;
            }
            constraints.push(colors);
        }
        if valid {
            required_step_size = step;
            break;
        }
    }
    let must_repeat_constraint = required_step_size < input.len();
    RepeatingFragment {
        length: required_step_size,
        must_repeat: must_repeat_constraint,
        positional_constraints: constraints,
    }
}

fn solve_via_fragment(input: &str) -> usize {
    let fragment = find_repeating_fragment(input);
    let program = fragment.brute_force_smallest_program();
    let cost = program.cost();
    cost
}

#[cfg(test)]
mod test {
    use super::*;
    fn assert_cost(expected_cost: usize, input: &str) {
        let actual_cost = score_input_simple(input);
        assert_eq!(actual_cost, expected_cost);
    }

    #[test]
    fn test() {
        assert_cost(3, "rgbrgbrgbr");
        assert_cost(2, "?rv");
        assert_cost(5, "o??v???y");
        assert_cost(4, "??bg?v??");
        assert_cost(1, "??b?????");
        assert_cost(1, "???");
    }

    #[test]
    fn test_whole() {
        assert_cost(
            16,
            r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#,
        );
    }

    #[test]
    fn test_rr() {
        assert_cost(1, "rr");
    }

    #[test]
    fn test_long() {
        //assert_cost(1, "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r");

        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";


        let fragment = find_repeating_fragment(input);
        
        
        println!("{fragment:?}");

        let program = fragment.brute_force_smallest_program();
        let cost = program.cost();
        println!("{program:?}");
        println!("{cost:?}");
        //let program = determine_repeating_fragment_contents(input_fragment, repeat);
        
        //println!("{program:?}");

        let cost = solve_via_fragment(input);
        println!("{cost:?}");
    }
}
