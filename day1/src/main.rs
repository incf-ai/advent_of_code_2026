use std::collections::HashMap;

#[derive(
    Debug,
    Clone,
    Copy,
    Hash,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    derive_more::From,
    derive_more::Into,
    derive_more::Display,
)]
struct Id(usize);

#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    derive_more::From,
    derive_more::Into,
    derive_more::Add,
    derive_more::AddAssign,
    derive_more::Mul,
    derive_more::Display,
)]
struct Count(usize);

fn parse_string(input: &str) -> HashMap<Id, Count> {
    let mut ids = HashMap::<Id, Count>::new();
    for line in input.lines() {
        let id: usize = line.parse().unwrap();
        *ids.entry(id.into()).or_insert(Default::default()) += 1.into();
    }
    ids
}

fn main() {
    let input = std::fs::read_to_string("input").unwrap();
    let ids: HashMap<Id, Count> = parse_string(&input);
    ids.get_top_n(3).print();
    let product: usize = ids.get_top_n(3).iter().map(|x| x.0.0).product();
    println!("most common: {product}");
    let product: usize = ids.get_bottom_n(3).iter().map(|x| x.0.0).product();
    println!("least common: {product}");
}

trait AocHashHelper {
    fn get_id_count(&self, id: usize) -> usize;
    fn get_sorted_asc(&self) -> Vec<(Id, Count)>;
    fn get_top_n(&self, n: usize) -> Vec<(Id, Count)> {
        self.get_sorted_asc().clone().into_iter().rev().take(n).collect()
    }
    fn get_bottom_n(&self, n: usize) -> Vec<(Id, Count)> {
        self.get_sorted_asc().clone().into_iter().take(n).collect()
    }
}
impl AocHashHelper for HashMap<Id, Count> {
    fn get_id_count(&self, id: usize) -> usize {
        self.get(&id.into()).map(|x| x.0).unwrap_or_default()
    }
    fn get_sorted_asc(&self) -> Vec<(Id, Count)> {
        let mut ids: Vec<(Id, Count)> = self.clone().into_iter().collect();
        ids.sort_by_key(|x| x.1);
        ids
    }
}

trait AocVecHelper {
    fn print(&self);
}
impl AocVecHelper for Vec<(Id, Count)> {
    fn print(&self) {
        for (id, count) in self {
            println!("{id} {count}");
        }
    }
}

#[test]
fn test_parse() {
    let mut input = String::new();
    for id in 1..=10 {
        for _ in 0..id {
            input += &format!("{id}\n");
        }
    }
    for _ in 0..20 {
        input += &format!("1\n");
    }
    let ids = parse_string(&input);
    assert_eq!(0, ids.get_id_count(0));
    assert_eq!(21, ids.get_id_count(1));
    assert_eq!(2, ids.get_id_count(2));
    assert_eq!(9, ids.get_id_count(9));
    assert_eq!(10, ids.get_id_count(10));
    let top = ids.get_top_n(5);
    top.print();
    println!();
    let bottom = ids.get_bottom_n(5);
    bottom.print();
}
