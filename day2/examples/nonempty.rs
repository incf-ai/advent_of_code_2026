use non_empty_string::NonEmptyString;
use strum::{EnumCount, EnumString, FromRepr, VariantArray};

#[derive(Debug, Clone, Copy, PartialEq, EnumString, FromRepr, EnumCount, VariantArray)]
#[repr(usize)]
enum Waypoint {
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
}

/// Parse a program that is guaranteed non-empty into waypoints.
fn parse_program(program: &NonEmptyString) -> Vec<Waypoint> {
    program
        .as_str()
        .chars()
        .map(|c| c.to_string().parse::<Waypoint>().expect("bad waypoint char"))
        .collect()
}

fn main() {
    // --- building a NonEmptyString ---
    let a = NonEmptyString::new("roygbv".to_string()).unwrap(); // from String
    let b = NonEmptyString::try_from("vbgyor").unwrap(); // from &str
    let c: NonEmptyString = "vvvvvv".parse().unwrap(); // via FromStr

    // empty input is rejected
    assert!(NonEmptyString::try_from("").is_err());
    match NonEmptyString::new(String::new()) {
        Ok(_) => unreachable!(),
        Err(original) => println!("rejected empty string: {original:?}"),
    }

    // --- using it ---
    for program in [&a, &b, &c] {
        let first = program.as_str().chars().next().unwrap(); // safe: never empty
        let waypoints = parse_program(program);
        let indices: Vec<usize> = waypoints.iter().map(|w| *w as usize).collect();
        println!(
            "{:<8} len={} first={first:?} -> {waypoints:?} idx={indices:?}",
            program.as_str(),
            program.len()
        );
    }

    // --- strum extras ---
    println!("COUNT = {}", Waypoint::COUNT);
    println!("from_repr(3) = {:?}", Waypoint::from_repr(3));
    println!("VARIANTS = {:?}", Waypoint::VARIANTS);

    // back to a plain String when needed
    let s: String = a.into_inner();
    println!("inner String: {s}");
}
