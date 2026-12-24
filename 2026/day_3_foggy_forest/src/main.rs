use std::fs;
use std::ops::Add;

const TRANSLATE_DOWN: Vector = Vector(0, 1);
const TRANSLATE_RIGHT: Vector = Vector(1, 0);

fn main() {
    let contents = fs::read_to_string("input.txt").expect("input.txt should be present");

    let lines: Vec<&str> = contents.trim().lines().collect();

    let height = lines.len();
    let width = lines[0].len();

    assert_eq!(height, width, "Grid must be square");

    let mut square_count = 0;

    for size in 1..height {
        println!("{size}");
        let raster = Raster::new(width as i32, height as i32, size as i32);

        for square in raster {
            let mut pivot_square = square;
            loop {
                if encodes_square(&pivot_square, &lines) {
                    square_count += 1;
                }
                pivot_square = pivot_square.rotate(); // rotate for next iteration.
                if pivot_square.rotation == 0 {
                    // 360 deg spin complete.
                    break;
                }
            }
        }
    }

    println!("{square_count}");
}

fn encodes_square(square: &Square, lines: &[&str]) -> bool {
    let points = square.get_points();
    let top_left = get_char(&points[0], lines);
    let top_right = get_char(&points[1], lines);
    let bottom_right = get_char(&points[2], lines);
    let bottom_left = get_char(&points[3], lines);
    top_left == '#' && bottom_right == '#' && bottom_left == '#' && top_right == '#'
}

fn get_char(point: &Point, lines: &[&str]) -> char {
    let x = *point.x() as usize;
    let y = *point.y() as usize;

    lines
        .get(y)
        .and_then(|line| line.chars().nth(x))
        .unwrap_or_else(|| panic!("Invalid point: ({x}, {y})"))
}

// --------------------------------------------------
// Raster iterator
// --------------------------------------------------

struct Raster {
    width: i32,
    height: i32,
    square: Square,
    finished: bool,
}

impl Raster {
    fn new(width: i32, height: i32, size: i32) -> Self {
        Self {
            width,
            height,
            square: Square::new(0, 0, size, size),
            finished: false,
        }
    }
}

impl Iterator for Raster {
    type Item = Square;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }

        // Bottom-right coordinates are inclusive.
        if self.square.bottom_right.y() >= &self.height
            || self.square.bottom_right.x() >= &self.width
        {
            self.finished = true;
            return None;
        }

        let result = self.square;

        if self.square.bottom_right.y() + 1 < self.height {
            self.square = self.square.translate(&TRANSLATE_DOWN);
        } else if self.square.bottom_right.x() + 1 < self.width {
            let dy = self.square.bottom_right.y() - self.square.height();
            let carriage_return = Vector(0, -dy) + TRANSLATE_RIGHT;
            self.square = self.square.translate(&carriage_return);
        } else {
            // Last square.
            self.finished = true;
        }

        Some(result)
    }
}

// --------------------------------------------------
// Geometry
// --------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
struct Square {
    top_left: Point,
    bottom_right: Point,
    rotation: i32,
}

impl Square {
    fn new(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        Self {
            top_left: Point(x1, y1),
            bottom_right: Point(x2, y2),
            rotation: 0,
        }
    }

    fn width(&self) -> i32 {
        self.bottom_right.x() - self.top_left.x()
    }

    fn height(&self) -> i32 {
        self.bottom_right.y() - self.top_left.y()
    }

    fn translate(&self, vector: &Vector) -> Self {
        Self {
            top_left: self.top_left.translate(vector),
            bottom_right: self.bottom_right.translate(vector),
            rotation: self.rotation,
        }
    }

    fn rotate(&self) -> Self {
        Self {
            top_left: self.top_left,
            bottom_right: self.bottom_right,
            rotation: (self.rotation + 1) % self.width(),
        }
    }

    fn get_points(&self) -> [Point; 4] {
        let top_left = self.top_left.translate(&Vector(self.rotation, 0));
        let top_right = self
            .top_left
            .translate(&Vector(self.width(), self.rotation));
        let bottom_right = self.bottom_right.translate(&Vector(-self.rotation, 0));
        let bottom_left = self
            .bottom_right
            .translate(&Vector(-self.width(), -self.rotation));
        [top_left, top_right, bottom_right, bottom_left]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Vector(i32, i32);

impl Vector {
    fn x(&self) -> &i32 {
        &self.0
    }

    fn y(&self) -> &i32 {
        &self.1
    }
}

impl Add for Vector {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.x() + other.x(), self.y() + other.y())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Point(i32, i32);

impl Point {
    fn x(&self) -> &i32 {
        &self.0
    }

    fn y(&self) -> &i32 {
        &self.1
    }

    fn translate(&self, vector: &Vector) -> Self {
        Self(self.x() + vector.x(), self.y() + vector.y())
    }
}
