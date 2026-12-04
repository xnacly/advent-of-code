use std::fmt;
use std::ops::{Index, IndexMut};

use crate::point::Point;

#[derive(Default, Clone, PartialEq)]
pub struct Grid<T = u8> {
    cells: Vec<T>,
    width: usize,
    height: usize,
}

impl Grid<u8> {
    pub fn parse<S: AsRef<str>>(lines: impl IntoIterator<Item = S>) -> Self {
        Self::from_rows(lines.into_iter().map(|l| l.as_ref().as_bytes().to_vec()))
    }

    pub fn trim(&self) -> Self {
        Self::from_rows(self.rows().map(|r| r.trim_ascii().to_vec()))
    }

    pub fn strip_whitespace(&self) -> Self {
        Self::from_rows(self.rows().map(|r| {
            r.iter()
                .copied()
                .filter(|b| !b.is_ascii_whitespace())
                .collect()
        }))
    }

    fn from_rows(rows: impl Iterator<Item = Vec<u8>>) -> Self {
        let rows: Vec<Vec<u8>> = rows.filter(|r| !r.is_empty()).collect();
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        let height = rows.len();
        let cells = rows
            .into_iter()
            .flat_map(|mut r| {
                r.resize(width, b' ');
                r
            })
            .collect();
        Grid {
            cells,
            width,
            height,
        }
    }
}

impl<T> Grid<T> {
    pub fn generate(width: usize, height: usize, mut f: impl FnMut(Point) -> T) -> Self {
        let cells = (0..height)
            .flat_map(|y| (0..width).map(move |x| Point::new(x as i32, y as i32)))
            .map(&mut f)
            .collect();
        Grid {
            cells,
            width,
            height,
        }
    }

    pub fn dimensions(&self) -> (i32, i32) {
        (self.width as i32, self.height as i32)
    }

    pub fn has(&self, p: Point) -> bool {
        self.index_of(p).is_some()
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        self.index_of(p).map(|i| &self.cells[i])
    }

    pub fn get_all<const N: usize>(&self, ps: [Point; N]) -> Option<[&T; N]> {
        let cells = ps.map(|p| self.get(p));
        if cells.iter().any(Option::is_none) {
            return None;
        }
        Some(cells.map(Option::unwrap))
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        self.index_of(p).map(|i| &mut self.cells[i])
    }

    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let (w, h) = self.dimensions();
        (0..h).flat_map(move |y| (0..w).map(move |x| Point::new(x, y)))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.points().zip(self.cells.iter())
    }

    pub fn positions<'a>(
        &'a self,
        mut pred: impl FnMut(&T) -> bool + 'a,
    ) -> impl Iterator<Item = Point> + 'a {
        self.iter().filter(move |(_, t)| pred(t)).map(|(p, _)| p)
    }

    pub fn find_all<'a>(&'a self, value: &'a T) -> impl Iterator<Item = Point> + 'a
    where
        T: PartialEq,
    {
        self.positions(move |t| t == value)
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.cells.chunks_exact(self.width.max(1))
    }

    pub fn row(&self, y: i32) -> Option<&[T]> {
        self.rows().nth(usize::try_from(y).ok()?)
    }

    pub fn columns(&self) -> Vec<Vec<T>>
    where
        T: Clone,
    {
        self.transpose().rows().map(<[T]>::to_vec).collect()
    }

    pub fn map<U>(&self, mut f: impl FnMut(Point, &T) -> U) -> Grid<U> {
        Grid::generate(self.width, self.height, |p| f(p, &self[p]))
    }

    pub fn transpose(&self) -> Grid<T>
    where
        T: Clone,
    {
        Grid::generate(self.height, self.width, |p| {
            self[Point::new(p.y, p.x)].clone()
        })
    }

    pub fn rotate(&self, degrees: i32) -> Grid<T>
    where
        T: Clone,
    {
        assert!(
            degrees % 90 == 0,
            "grid can only rotate by multiples of 90, got {degrees}"
        );
        let (w, h) = self.dimensions();
        match degrees.rem_euclid(360) {
            0 => self.clone(),
            90 => Grid::generate(self.height, self.width, |p| {
                self[Point::new(p.y, h - 1 - p.x)].clone()
            }),
            180 => Grid::generate(self.width, self.height, |p| {
                self[Point::new(w - 1 - p.x, h - 1 - p.y)].clone()
            }),
            270 => Grid::generate(self.height, self.width, |p| {
                self[Point::new(w - 1 - p.y, p.x)].clone()
            }),
            _ => unreachable!(),
        }
    }

    pub fn render(&self, mut f: impl FnMut(&T) -> char) -> String {
        let mut s = String::with_capacity((self.width + 1) * self.height);
        for row in self.rows() {
            s.extend(row.iter().map(&mut f));
            s.push('\n');
        }
        s
    }

    fn index_of(&self, p: Point) -> Option<usize> {
        let x = usize::try_from(p.x).ok()?;
        let y = usize::try_from(p.y).ok()?;
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(y * self.width + x)
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, p: Point) -> &T {
        let Some(i) = self.index_of(p) else {
            panic!(
                "{p:?} out of bounds for {}x{} grid",
                self.width, self.height
            )
        };
        &self.cells[i]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, p: Point) -> &mut T {
        let Some(i) = self.index_of(p) else {
            panic!(
                "{p:?} out of bounds for {}x{} grid",
                self.width, self.height
            )
        };
        &mut self.cells[i]
    }
}

impl fmt::Debug for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Grid {{ width: {}, height: {} }}",
            self.width, self.height
        )?;
        write!(f, "{}", self.render(|&b| b as char))
    }
}

impl fmt::Debug for Grid<bool> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Grid {{ width: {}, height: {} }}",
            self.width, self.height
        )?;
        write!(f, "{}", self.render(|&b| if b { 't' } else { 'f' }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(lines: &[&str]) -> Grid {
        Grid::parse(lines)
    }

    fn rows(g: &Grid) -> Vec<String> {
        g.rows()
            .map(|r| String::from_utf8(r.to_vec()).unwrap())
            .collect()
    }

    #[test]
    fn empty_grid() {
        let g: Grid = Grid::default();
        assert_eq!(g.dimensions(), (0, 0));
        assert_eq!(g.rows().count(), 0);
        assert_eq!(g.columns().len(), 0);
        assert_eq!(g.get(Point::ORIGIN), None);
        assert_eq!(Grid::parse(Vec::<String>::new()), g);
    }

    #[test]
    fn get_all() {
        let g = grid(&["123", "456"]);
        assert_eq!(
            g.get_all([Point::new(0, 0), Point::new(2, 1)]),
            Some([&b'1', &b'6'])
        );
        assert_eq!(g.get_all([Point::new(0, 0), Point::new(3, 0)]), None);
        assert_eq!(g.get_all([]), Some([]));
    }

    #[test]
    fn get_and_bounds() {
        let g = grid(&["123", "456"]);
        assert_eq!(g.dimensions(), (3, 2));
        assert_eq!(g.get(Point::new(0, 0)), Some(&b'1'));
        assert_eq!(g.get(Point::new(2, 1)), Some(&b'6'));
        assert_eq!(g.get(Point::new(3, 0)), None);
        assert_eq!(g.get(Point::new(0, 2)), None);
        assert_eq!(g.get(Point::new(-1, 0)), None);
        assert!(!g.has(Point::new(0, -1)));
        assert_eq!(g.row(1), Some(&b"456"[..]));
        assert_eq!(g.row(2), None);
    }

    #[test]
    fn index_mut() {
        let mut g = grid(&["12", "34"]);
        g[Point::new(1, 1)] = b'9';
        *g.get_mut(Point::ORIGIN).unwrap() = b'0';
        assert_eq!(rows(&g), ["02", "39"]);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn index_out_of_bounds_panics() {
        let _ = grid(&["12"])[Point::new(2, 0)];
    }

    #[test]
    fn parse_keeps_whitespace() {
        let g = Grid::parse("\n a b\n c d\n".lines());
        assert_eq!(rows(&g), [" a b", " c d"]);
    }

    #[test]
    fn parse_pads_uneven_rows() {
        let g = grid(&["ab", "abcd", "a"]);
        assert_eq!(rows(&g), ["ab  ", "abcd", "a   "]);
    }

    #[test]
    fn trim() {
        let g = Grid::parse("\n    #.#\n    . .\n    ".lines()).trim();
        assert_eq!(rows(&g), ["#.#", ". ."]);
    }

    #[test]
    fn trim_uneven_indentation() {
        let g = Grid::parse(["  ab", "    cd  "]).trim();
        assert_eq!(rows(&g), ["ab", "cd"]);
    }

    #[test]
    fn strip_whitespace() {
        let g = Grid::parse("\n  # . #\n\n  . . .\n".lines()).strip_whitespace();
        assert_eq!(rows(&g), ["#.#", "..."]);
    }

    #[test]
    fn trim_then_map() {
        let g = Grid::parse(["  #.", "  .#"]).trim().map(|_, &b| b == b'#');
        assert_eq!(g.dimensions(), (2, 2));
        assert_eq!(
            g.find_all(&true).collect::<Vec<_>>(),
            [Point::new(0, 0), Point::new(1, 1)]
        );
    }

    #[test]
    fn iter_positions_map() {
        let g = grid(&["ab", "ba"]);
        let it: Vec<_> = g.iter().map(|(p, &b)| (p, b)).collect();
        assert_eq!(it[1], (Point::new(1, 0), b'b'));
        assert_eq!(
            g.positions(|&b| b == b'a').collect::<Vec<_>>(),
            [Point::new(0, 0), Point::new(1, 1)]
        );
        let m = g.map(|p, &b| p.x + (b == b'a') as i32);
        assert_eq!(m[Point::new(1, 1)], 2);
        assert_eq!(m.dimensions(), (2, 2));
    }

    #[test]
    fn columns() {
        let g = grid(&["123", "456"]);
        assert_eq!(
            g.columns(),
            [b"14".to_vec(), b"25".to_vec(), b"36".to_vec()]
        );
    }

    #[test]
    fn transpose() {
        let g = grid(&["12345", "67890"]).transpose();
        assert_eq!(g.dimensions(), (2, 5));
        assert_eq!(rows(&g), ["16", "27", "38", "49", "50"]);
        assert_eq!(g.transpose(), grid(&["12345", "67890"]));
    }

    #[test]
    fn rotate() {
        let g = grid(&["abc", "def"]);
        assert_eq!(rows(&g.rotate(0)), ["abc", "def"]);
        assert_eq!(rows(&g.rotate(90)), ["da", "eb", "fc"]);
        assert_eq!(rows(&g.rotate(180)), ["fed", "cba"]);
        assert_eq!(rows(&g.rotate(270)), ["cf", "be", "ad"]);
        assert_eq!(g.rotate(-90), g.rotate(270));
        assert_eq!(g.rotate(450), g.rotate(90));
        assert_eq!(g.rotate(90).rotate(-90), g);
    }

    #[test]
    #[should_panic(expected = "multiples of 90")]
    fn rotate_bad_angle_panics() {
        grid(&["ab"]).rotate(45);
    }
}
