fn main() {
    let input = std::fs::read_to_string("day3/input").unwrap();
    let answer_a = count_squares_simple(&input);
    println!("answer_a: {answer_a}");
    let answer_b = count_squares_rotated(&input);
    println!("answer_b: {answer_b}");
}

#[derive(Debug, Clone, Copy)]
enum Item {
    Nothing,
    Tree,
}

struct ValidMap {
    size: Coord,
    map: Vec<Vec<Item>>,
}

#[derive(Debug, Clone, Copy)]
enum SearchStyle {
    Simple,
    Rotated,
}

impl ValidMap {
    fn new(input: &str) -> Result<Self, String> {
        let mut size = Coord { x: 0, y: 0 };
        let mut map: Vec<Vec<Item>> = Vec::new();
        for line in input.lines() {
            if line.len() == 0 {
                continue;
            }
            let mut row = Vec::<Item>::new();
            for char in line.chars() {
                let item = match char {
                    '.' => Item::Nothing,
                    '#' => Item::Tree,
                    _ => return Err("bad item".into()),
                };
                row.push(item);
            }
            size.x = size.x.max(row.len());
            map.push(row);
        }
        size.y = map.len();

        if let Some(_) = map.iter().find(|row| row.len() != size.x) {
            return Err("row wrong length".into());
        }
        if size.x <= 1 || size.y <= 1 {
            return Err("map too small".into());
        }
        Ok(Self { size, map })
    }

    fn perform_search(&self, style: SearchStyle) -> usize {
        //starting from the biggest possible square size and working down to a size of size 1
        let biggest_square = self.size.x.min(self.size.y);
        let mut count = 0;
        for size in 1..=biggest_square {
            count += self.search(size, style);
        }
        count
    }

    fn search(&self, size: usize, style: SearchStyle) -> usize {
        let x_steps = self.size.x - size;
        let y_steps = self.size.y - size;
        let mut count = 0;
        for x in 0..x_steps {
            for y in 0..y_steps {
                let start = Coord { x, y };
                let square = ValidSquare::new_sized(start, size, &self).unwrap();
                count += square.count_squares(style);
            }
        }
        count
    }
}

#[derive(Debug, Clone, Copy)]
struct Coord {
    x: usize,
    y: usize,
}

struct ValidSquare<'a> {
    //overkill, probably...
    input: &'a ValidMap,
    //upper left
    start: Coord,
    //lower right
    end: Coord,
}

impl<'a> ValidSquare<'a> {
    fn new_sized(start: Coord, size: usize, input: &'a ValidMap) -> Result<Self, String> {
        if size < 1 {
            return Err("bad size".into());
        }
        let end = Coord {
            x: start.x + size,
            y: start.y + size,
        };
        Self::new(start, end, input)
    }

    fn new(start: Coord, end: Coord, input: &'a ValidMap) -> Result<Self, String> {
        if start.x >= end.x {
            return Err("bad start X".into());
        }
        if start.y >= end.y {
            return Err("bad start Y".into());
        }
        //zero indexed
        if end.x >= input.size.x {
            return Err("bad end X".into());
        }
        if end.y >= input.size.y {
            return Err("bad end Y".into());
        }
        Ok(Self { input, start, end })
    }

    fn bounding_box_size(&self) -> usize {
        1 + self.end.x - self.start.x
    }

    fn count_squares(&self, style: SearchStyle) -> usize {
        match style {
            SearchStyle::Simple => self.simple_count(),
            SearchStyle::Rotated => self.rotated_count(),
        }
    }

    fn simple_count(&self) -> usize {
        let item1 = self.input.map[self.start.y][self.start.x];
        let item2 = self.input.map[self.start.y][self.end.x];
        let item3 = self.input.map[self.end.y][self.start.x];
        let item4 = self.input.map[self.end.y][self.end.x];
        if let (Item::Tree, Item::Tree, Item::Tree, Item::Tree) = (item1, item2, item3, item4) {
            1
        } else {
            0
        }
    }

    fn rotated_count(&self) -> usize {
        //all rotation examples had odd bounding box lengths 3 or more
        if self.bounding_box_size() < 3 {
            return self.simple_count();
        }
        //we sweep line 1 of the perimeter which omits
        //the last cell of the square
        // 11112
        // 4   2
        // 4   2
        // 4   2
        // 43333
        let mut count = 0;
        for offset in 0..(self.bounding_box_size() - 1) {
            let item1 = self.input.map[self.start.y][self.start.x + offset];
            let item2 = self.input.map[self.start.y + offset][self.end.x];
            let item3 = self.input.map[self.end.y][self.end.x - offset];
            let item4 = self.input.map[self.end.y - offset][self.start.x];
            if let (Item::Tree, Item::Tree, Item::Tree, Item::Tree) = (item1, item2, item3, item4) {
                count += 1;
            }
        }
        count
    }
}

fn count_squares_simple(input: &str) -> usize {
    let input = ValidMap::new(input).unwrap();
    input.perform_search(SearchStyle::Simple)
}

fn count_squares_rotated(input: &str) -> usize {
    let input = ValidMap::new(input).unwrap();
    input.perform_search(SearchStyle::Rotated)
}

#[test]
fn test_simple() {
    fn assert_num_squares(count: usize, input: &str) {
        assert_eq!(count_squares_simple(input), count);
    }

    assert_num_squares(
        1,
        r#"
#...#
.....
.....
.....
#...#
"#,
    );
    assert_num_squares(
        1,
        r#"
.#..#
.....
.....
.#..#
.....
"#,
    );
    assert_num_squares(
        1,
        r#"
.....
.....
.##..
.##..
.....
"#,
    );
    assert_num_squares(
        1,
        r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#,
    );
    assert_num_squares(
        2,
        r#"
#..#
.##.
.##.
#..#
"#,
    );
    assert_num_squares(
        2,
        r#"
#...#
.....
..#.#
.....
#.#.#
"#,
    );
    assert_num_squares(
        2,
        r#"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"#,
    );
    assert_num_squares(
        2,
        r#"
.##..
.##.#
.....
#.##.
..##.
"#,
    );
    assert_num_squares(
        5,
        r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#,
    );
    assert_num_squares(
        30,
        r#"
#####
#####
#####
#####
#####
"#,
    );
}

#[test]
fn test_rotated() {
    fn assert_num_squares(count: usize, input: &str) {
        assert_eq!(count_squares_rotated(input), count);
    }

    assert_num_squares(
        1,
        r#"
#...#
.....
.....
.....
#...#
"#,
    );

    assert_num_squares(
        1,
        r#"
.#...
....#
.....
#....
...#.
"#,
    );

    assert_num_squares(
        1,
        r#"
..#..
.....
#...#
.....
..#..
"#,
    );

    assert_num_squares(
        1,
        r#"
....#..
.......
#......
.......
......#
.......
..#....
"#,
    );

    assert_num_squares(
        6,
        r#"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#,
    );

    assert_num_squares(
        6,
        r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#,
    );

    assert_num_squares(
        5,
        r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#,
    );

    assert_num_squares(
        196,
        r#"
#######
#######
#######
#######
#######
#######
#######
"#,
    );
}
