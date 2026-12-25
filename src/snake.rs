use std::collections::VecDeque;

pub type Pos = (i32, i32);

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    pub fn delta(self) -> Pos {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }
}

#[derive(Clone)]
pub struct Snake {
    pub direction: Direction,
    /// Head first.
    pub body: VecDeque<Pos>,
    /// Where the last segment was one step ago, so drawing can glide.
    pub old_tail: Pos,
}

impl Snake {
    pub fn new(x: i32, y: i32) -> Snake {
        Snake {
            direction: Direction::Right,
            body: VecDeque::from([(x + 2, y), (x + 1, y), (x, y)]),
            old_tail: (x, y),
        }
    }

    pub fn head(&self) -> Pos {
        self.body[0]
    }

    pub fn next_head(&self) -> Pos {
        let (x, y) = self.head();
        let (dx, dy) = self.direction.delta();
        (x + dx, y + dy)
    }

    pub fn move_forward(&mut self, grow: bool) {
        self.body.push_front(self.next_head());
        self.old_tail = self.body[self.body.len() - 1];
        if !grow {
            self.body.pop_back();
        }
    }

    pub fn contains(&self, pos: Pos) -> bool {
        self.body.contains(&pos)
    }

    /// The tail tip does not count: it moves away in the same step.
    pub fn would_bite(&self, pos: Pos) -> bool {
        self.body.iter().take(self.body.len() - 1).any(|&b| b == pos)
    }
}
