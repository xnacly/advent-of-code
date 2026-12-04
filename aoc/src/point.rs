use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    pub y: i32,
    pub x: i32,
}

impl Point {
    pub const ORIGIN: Point = Point::new(0, 0);
    pub const UP: Point = Point::new(0, -1);
    pub const DOWN: Point = Point::new(0, 1);
    pub const LEFT: Point = Point::new(-1, 0);
    pub const RIGHT: Point = Point::new(1, 0);
    pub const UP_LEFT: Point = Point::new(-1, -1);
    pub const UP_RIGHT: Point = Point::new(1, -1);
    pub const DOWN_LEFT: Point = Point::new(-1, 1);
    pub const DOWN_RIGHT: Point = Point::new(1, 1);

    pub const ORTHOGONAL: [Point; 4] = [Point::UP, Point::RIGHT, Point::DOWN, Point::LEFT];
    pub const DIAGONAL: [Point; 4] = [
        Point::UP_LEFT,
        Point::UP_RIGHT,
        Point::DOWN_RIGHT,
        Point::DOWN_LEFT,
    ];
    pub const ADJACENT: [Point; 8] = [
        Point::UP_LEFT,
        Point::UP,
        Point::UP_RIGHT,
        Point::LEFT,
        Point::RIGHT,
        Point::DOWN_LEFT,
        Point::DOWN,
        Point::DOWN_RIGHT,
    ];

    pub const fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Point::new(self.x + dx, self.y + dy)
    }

    pub const fn turn_right(self) -> Self {
        Point::new(-self.y, self.x)
    }

    pub const fn turn_left(self) -> Self {
        Point::new(self.y, -self.x)
    }

    pub const fn manhattan(self, other: Point) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Point::new(x, y)
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Mul<i32> for Point {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self {
        Point::new(self.x * rhs, self.y * rhs)
    }
}

impl Neg for Point {
    type Output = Self;

    fn neg(self) -> Self {
        Point::new(-self.x, -self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning() {
        assert_eq!(Point::UP.turn_right(), Point::RIGHT);
        assert_eq!(Point::RIGHT.turn_right(), Point::DOWN);
        assert_eq!(Point::DOWN.turn_right(), Point::LEFT);
        assert_eq!(Point::LEFT.turn_right(), Point::UP);
        for dir in Point::ORTHOGONAL {
            assert_eq!(dir.turn_right().turn_left(), dir);
            assert_eq!(dir.turn_right().turn_right(), -dir);
        }
    }

    #[test]
    fn orthogonal_is_clockwise() {
        for (i, dir) in Point::ORTHOGONAL.iter().enumerate() {
            assert_eq!(dir.turn_right(), Point::ORTHOGONAL[(i + 1) % 4]);
        }
    }

    #[test]
    fn adjacent_is_orthogonal_and_diagonal() {
        let mut both: Vec<Point> = Point::ORTHOGONAL
            .into_iter()
            .chain(Point::DIAGONAL)
            .collect();
        both.sort();
        let mut adjacent = Point::ADJACENT.to_vec();
        adjacent.sort();
        assert_eq!(both, adjacent);
    }

    #[test]
    fn reading_order() {
        let mut ps = vec![Point::new(1, 1), Point::new(0, 1), Point::new(5, 0)];
        ps.sort();
        assert_eq!(ps, [Point::new(5, 0), Point::new(0, 1), Point::new(1, 1)]);
    }

    #[test]
    fn manhattan() {
        assert_eq!(Point::new(1, -2).manhattan(Point::new(-3, 4)), 10);
        assert_eq!(Point::ORIGIN.manhattan(Point::ORIGIN), 0);
    }

    #[test]
    fn ops() {
        let p = Point::new(2, 3);
        assert_eq!(p + Point::RIGHT * 2, Point::new(4, 3));
        assert_eq!(p - p, Point::ORIGIN);
        assert_eq!(-p, Point::new(-2, -3));
        assert_eq!(p.offset(-1, 1), Point::new(1, 4));
        assert_eq!(Point::from((2, 3)), p);
    }
}
