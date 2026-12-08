use std::str::FromStr;
use strum::{AsRefStr, EnumCount, EnumString, FromRepr, VariantArray};
use non_empty_string::NonEmptyString;

fn main() {
    let input = std::fs::read_to_string("input").unwrap();
    let answer_a = compute_path_length(&input);
    println!("answer a: {answer_a}");

    let sorted = sort_for_max_distance(&input);
    let answer_b = compute_path_length(&sorted);
    println!("answer_b a: {answer_b}");
    //println!("{} {}", input.len(), sorted.len());
}

fn sort_for_max_distance(input: &str) -> String {
    let mut sorted = String::new();
    //we start from red and work backwards
    let (first, rest) = Waypoint::VARIANTS.split_first().unwrap();
    for w in std::iter::once(first).chain(rest.iter().rev()) {
        let letter = w.as_ref();
        let count = input.matches(letter).count();
        for _ in 0..count {
            sorted += letter;
        }
    }
    sorted
}

#[derive(Debug, Clone, Copy, PartialEq, EnumString, FromRepr, EnumCount, VariantArray, AsRefStr)]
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
    Last
}

impl Waypoint {
    fn distance(&self, other: Waypoint) -> usize {
        let start_index = *self as usize;
        let end_index = other as usize;
        
        let dist = end_index as isize - start_index as isize;
        if dist < 1 {
            (dist + Waypoint::Last as isize) as usize
        }
        else {
            dist as usize
        }
    }
}

fn compute_path_length(s: &str) -> usize {
    let mut current_waypoint = Waypoint::Red;
    let mut distance = 0;
    for c in s.matches(|_: char| true) {
        if c.eq("\n") {
            break;
        }
        let next_waypoint = Waypoint::from_str(c).unwrap();
        distance += current_waypoint.distance(next_waypoint);
        current_waypoint = next_waypoint;
    }
    distance
}

#[test]
fn test() {
    /*
        always start from red
        A roygbv would travel a total distance of 11.
        A robot with program vbgyor would travel a total distance of 30.
        A robot with program vvvvvv would travel a total distance of 35.
    */
    assert_eq!(compute_path_length("o"), 1);
    assert_eq!(compute_path_length("oo"), 7);
    assert_eq!(compute_path_length("r"), 6);
    assert_eq!(compute_path_length("rr"), 12);
    assert_eq!(compute_path_length("rro"), 13);
    assert_eq!(compute_path_length("roygbv"), 11);
    assert_eq!(compute_path_length("vbgyor"), 30);
    assert_eq!(compute_path_length("vvvvvv"), 35);
    /*
        So, the program rybryb could be rearranged into rrbbyy, giving a total distance of 32.
        Here are a few more examples:
            The program vrvbvg could be rearranged into rvvvbg, a total distance of 33.
            The program groovyyoyo could be rearranged for a total distance of 55.
            The program roygbvroygbvroygbv could be rearranged for a total distance of 103.
     */
    fn test_sort(input: &str, len: usize) {
        let sorted = sort_for_max_distance(input);
        //println!("{input} => {sorted}");
        let dist = compute_path_length(&sorted);
        assert_eq!(dist, len);
    }
    test_sort("rybryb", 32);
    test_sort("vrvbvg", 33);
    test_sort("groovyyoyo", 55);
    test_sort("roygbvroygbvroygbv", 103);
}