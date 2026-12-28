#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct Span {
    /// Starting byte
    start: usize,

    /// Closing byte
    end: usize,
}

impl Span {
    pub fn start(&self) -> usize {
        self.start
    }

    pub fn end(&self) -> usize {
        self.end
    }

    pub fn new(start: usize, end: usize) -> Self {
        Self {
            start,
            end,
        }
    }
}