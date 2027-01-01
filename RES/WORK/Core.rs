#![no_std]

//! Portable animation data and frame iteration.
//!
//! This crate-level module intentionally depends only on `core`, so it can be
//! compiled for `no_std` targets. Platform-specific display, timing and input
//! are provided by frontends.

pub const FRAME_SEPARATOR: &str = "\n---FRAME---\n";
pub const EXPECTED_FRAME_COUNT: usize = 72;

pub struct Animation {
    data: &'static str,
}

impl Animation {
    pub const fn new(data: &'static str) -> Self {
        Self { data }
    }

    pub const fn main_cat() -> Self {
        Self::new(include_str!("../TEXT/3Df.txt"))
    }

    pub const fn mini_cat() -> Self {
        Self::new(include_str!("../TEXT/3Df2.txt"))
    }

    pub fn frames(&self) -> FrameIter<'static> {
        FrameIter {
            inner: self.data.trim_end_matches('\n').split(FRAME_SEPARATOR),
        }
    }

    pub fn frame_count(&self) -> usize {
        self.frames().count()
    }

    /// Returns a frame by index without allocating or copying the animation.
    pub fn frame_at(&self, index: usize) -> Option<&'static str> {
        self.frames().nth(index)
    }

    pub fn is_valid(&self) -> bool {
        self.frame_count() == EXPECTED_FRAME_COUNT
    }
}

pub struct FrameIter<'a> {
    inner: core::str::Split<'a, &'static str>,
}

impl<'a> Iterator for FrameIter<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}
