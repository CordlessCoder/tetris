use std::{io::stdout, panic::AssertUnwindSafe};

use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
};

use crate::tetrominoes::Shape;

mod grid;
mod terminal;
mod tetrominoes;
mod timer;

#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub content: Option<Color>,
}

#[derive(Debug, Clone, Copy)]
pub enum Color {
    Violet,
    Red,
    Yellow,
    Green,
    Orange,
    Cyan,
    Blue,
}

impl Distribution<Color> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Color {
        use Color::*;
        let idx = rng.random_range(0..7);
        [Violet, Red, Yellow, Green, Orange, Cyan, Blue][idx]
    }
}

fn main() {
    let s = Shape::from_text(
        "
    .....
    .....
    .####
    .....
    .....
    ",
    );
    eprintln!("{:X}", s);
    eprintln!("{:X}", s.rotated_cw());
    eprintln!("{:X}", s.rotated_cw().rotated_cw());
    eprintln!("{:X}", s.rotated_cw().rotated_ccw());
    let stdout = stdout().lock();
    let mut term = terminal::Terminal::new(stdout);
    let res = {
        let mut term = AssertUnwindSafe(&mut term);
        std::panic::catch_unwind(move || {
            term.make_raw().unwrap();
            term.hide_cursor().unwrap();
            term.enter_alternate().unwrap();
            term.disable_wrapping().unwrap();
        })
    };

    term.reset().unwrap();
    res.unwrap();
}
