#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum Trace {
    Obstructed,
    Damaged,
    Vertical,
    Horizontal,
    RightDown,
    LeftDown,
    RightUp,
    LeftUp,
}

impl Trace {
    pub fn new(raw_trace: char) -> Self {
        match raw_trace {
            '#' => Self::Obstructed,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::RightDown,
            '7' => Self::LeftDown,
            'L' => Self::RightUp,
            'J' => Self::LeftUp,
            _ => unimplemented!("Invalid trace '{raw_trace}'"),
        }
    }

    pub fn connects_down(&self) -> bool {
        self == &Self::Vertical || self == &Self::RightDown || self == &Self::LeftDown
    }

    pub fn connects_up(&self) -> bool {
        self == &Self::Vertical || self == &Self::RightUp || self == &Self::LeftUp
    }

    pub fn connects_left(&self) -> bool {
        self == &Self::Horizontal || self == &Self::LeftDown || self == &Self::LeftUp
    }

    pub fn connects_right(&self) -> bool {
        self == &Self::Horizontal || self == &Self::RightDown || self == &Self::RightUp
    }

    pub fn base_print_time(&self) -> Option<isize> {
        match self {
            Trace::Obstructed => None,
            Trace::Damaged => None,
            Trace::Vertical => Some(2),
            Trace::Horizontal => Some(3),
            Trace::RightDown => Some(5),
            Trace::LeftDown => Some(7),
            Trace::RightUp => Some(11),
            Trace::LeftUp => Some(13),
        }
    }
}
