#![no_std]

#[cfg(feature = "terminal")]
extern crate std;

//! Portable animation data and allocation-free row decoding.
//!
//! This module has no operating-system or terminal dependency. The text
//! representation supports the existing desktop frontend; `PackedAnimation`
//! exposes the CAT1 representation for bounded embedded decoders.

pub mod hardware;

#[cfg(feature = "terminal")]
pub mod host;

pub const FRAME_SEPARATOR: &str = "\n---FRAME---\n";
pub const EXPECTED_FRAME_COUNT: usize = 72;
pub const CAT1_GLYPHS: &[u8; 8] = b" ^@#~ow|";

/// Borrowed view of the canonical, human-readable animation text.
///
/// Frames are separated by [`FRAME_SEPARATOR`]; the source is embedded in
/// the binary with `include_str!`, so iterating frames does not allocate.
pub struct Animation {
    data: &'static str,
}

impl Animation {
    /// Creates an animation view over a compile-time/static text resource.
    pub const fn new(data: &'static str) -> Self {
        Self { data }
    }

    /// Returns the main animation resource embedded from `3Df.txt`.
    pub const fn main_cat() -> Self {
        Self::new(include_str!("../TEXT/3Df.txt"))
    }

    /// Returns the compact animation resource embedded from `3Df2.txt`.
    pub const fn mini_cat() -> Self {
        Self::new(include_str!("../TEXT/3Df2.txt"))
    }

    /// Iterates over all frames without copying their text.
    pub fn frames(&self) -> FrameIter<'static> {
        FrameIter {
            inner: self.data.trim_end_matches('\n').split(FRAME_SEPARATOR),
        }
    }

    /// Counts frames by consuming a temporary iterator.
    pub fn frame_count(&self) -> usize {
        self.frames().count()
    }

    /// Returns the zero-based frame as a borrowed string slice.
    pub fn frame_at(&self, index: usize) -> Option<&'static str> {
        self.frames().nth(index)
    }

    /// Checks whether this text resource contains the expected 72 frames.
    pub fn is_valid(&self) -> bool {
        self.frame_count() == EXPECTED_FRAME_COUNT
    }
}

/// Zero-copy iterator over text frames.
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

/// Immutable CAT1 data in ROM/Flash. The decoder never allocates.
///
/// `frame_at` scans the self-delimiting stream to locate the requested frame;
/// `PackedFrame::decode_row` expands only one row into caller-owned storage.
pub struct PackedAnimation {
    data: &'static [u8],
}

impl PackedAnimation {
    /// Creates a view over a static CAT1 byte resource.
    pub const fn new(data: &'static [u8]) -> Self {
        Self { data }
    }

    /// Returns the embedded packed main animation.
    pub const fn main_cat() -> Self {
        Self::new(include_bytes!("../TEXT/main.cat1"))
    }

    /// Returns the embedded packed mini animation.
    pub const fn mini_cat() -> Self {
        Self::new(include_bytes!("../TEXT/mini.cat1"))
    }

    /// Returns the declared frame count when the CAT1 header is recognized.
    pub fn frame_count(&self) -> usize {
        if self.data.get(..6) == Some(&b"CAT1"[..]) && self.data[5] == 8 {
            self.data[4] as usize
        } else {
            0
        }
    }

    /// Checks the CAT1 header and verifies that the last declared frame is reachable.
    pub fn is_valid(&self) -> bool {
        self.data.get(..4) == Some(&b"CAT1"[..])
            && self.data.get(4).copied() == Some(EXPECTED_FRAME_COUNT as u8)
            && self.data.get(5).copied() == Some(CAT1_GLYPHS.len() as u8)
            && self.frame_at(EXPECTED_FRAME_COUNT - 1).is_some()
    }

    /// Locates a frame and returns a borrowed view into the packed resource.
    /// No frame data is copied or allocated.
    pub fn frame_at(&self, index: usize) -> Option<PackedFrame<'_>> {
        if self.frame_count() == 0 || index >= self.frame_count() {
            return None;
        }

        let mut offset = 6usize;
        for current in 0..=index {
            let start = offset;
            let height = *self.data.get(offset)?;
            offset += 1;

            for _ in 0..height {
                let width = *self.data.get(offset)? as usize;
                offset += 1;
                let mut decoded = 0usize;

                while decoded < width {
                    let count = *self.data.get(offset)? as usize;
                    let glyph = *self.data.get(offset + 1)?;
                    if count == 0 || glyph as usize >= CAT1_GLYPHS.len() {
                        return None;
                    }

                    decoded = decoded.checked_add(count)?;
                    if decoded > width {
                        return None;
                    }
                    offset = offset.checked_add(2)?;
                }
            }

            if current == index {
                return Some(PackedFrame {
                    data: &self.data[start..offset],
                    height,
                });
            }
        }

        None
    }
}

/// A borrowed frame view. Expand one row into caller-owned storage and reuse it.
pub struct PackedFrame<'a> {
    data: &'a [u8],
    height: u8,
}

impl PackedFrame<'_> {
    /// Returns the number of rows in this frame.
    pub const fn height(&self) -> usize {
        self.height as usize
    }

    /// Decodes one row and returns its visible byte width.
    /// Returns `None` for an invalid row, malformed run or undersized buffer.
    pub fn decode_row(&self, row_index: usize, output: &mut [u8]) -> Option<usize> {
        if row_index >= self.height() {
            return None;
        }

        let mut offset = 1usize;
        for row in 0..=row_index {
            let width = *self.data.get(offset)? as usize;
            offset += 1;

            if row != row_index {
                let mut consumed = 0usize;
                while consumed < width {
                    let count = *self.data.get(offset)? as usize;
                    if count == 0 {
                        return None;
                    }
                    consumed = consumed.checked_add(count)?;
                    offset = offset.checked_add(2)?;
                }
                continue;
            }

            if output.len() < width {
                return None;
            }

            let mut written = 0usize;
            while written < width {
                let count = *self.data.get(offset)? as usize;
                let glyph = *self.data.get(offset + 1)? as usize;
                if count == 0 || glyph >= CAT1_GLYPHS.len() {
                    return None;
                }

                let end = written.checked_add(count)?;
                if end > width {
                    return None;
                }

                output[written..end].fill(CAT1_GLYPHS[glyph]);
                written = end;
                offset += 2;
            }

            return Some(width);
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::{Animation, PackedAnimation, CAT1_GLYPHS, EXPECTED_FRAME_COUNT};

    fn round_trip(text: Animation, packed: PackedAnimation) {
        assert!(packed.is_valid());
        assert_eq!(text.frame_count(), EXPECTED_FRAME_COUNT);

        let mut row = [0u8; 64];
        for index in 0..EXPECTED_FRAME_COUNT {
            let source = text.frame_at(index).unwrap();
            let frame = packed.frame_at(index).unwrap();
            assert_eq!(frame.height(), source.lines().count());

            for (line, expected) in source.lines().enumerate() {
                let width = frame.decode_row(line, &mut row).unwrap();
                assert_eq!(&row[..width], expected.trim_end_matches(' ').as_bytes());
            }
        }

        assert!(packed.frame_at(EXPECTED_FRAME_COUNT).is_none());
    }

    #[test]
    fn packed_main_round_trips() {
        round_trip(Animation::main_cat(), PackedAnimation::main_cat());
    }

    #[test]
    fn packed_mini_round_trips() {
        round_trip(Animation::mini_cat(), PackedAnimation::mini_cat());
    }

    #[test]
    fn glyph_table_is_ascii() {
        assert!(CAT1_GLYPHS.iter().all(u8::is_ascii));
    }
}
