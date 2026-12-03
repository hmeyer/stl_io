use crate::TriangleIterator;
use crate::types::{Normal, Triangle, Vertex};
use std::io::{BufReader, Read, Result, Seek, SeekFrom};

/// Struct for binary STL reader.
pub struct BinaryStlReader<'a> {
    reader: Box<dyn Read + 'a>,
    index: usize,
    size: usize,
}

impl<'a> BinaryStlReader<'a> {
    /// Test whether the total length of `read` is exactly `84 + 50 * N`, where `N` is the
    /// triangle count stored in the header. This is a definitive indicator for binary STL, since
    /// binary headers may legitimately start with "solid".
    ///
    /// The stream position is reset to the start.
    pub fn probe<F: Read + Seek>(read: &mut F) -> Result<()> {
        let result = Self::probe_inner(read);
        read.seek(SeekFrom::Start(0))?;
        result
    }

    fn probe_inner<F: Read + Seek>(read: &mut F) -> Result<()> {
        let invalid = |msg| std::io::Error::new(std::io::ErrorKind::InvalidData, msg);
        let len = read.seek(SeekFrom::End(0))?;
        if len < 84 {
            return Err(invalid("binary STL must be at least 84 bytes"));
        }
        read.seek(SeekFrom::Start(0))?;
        let num_faces = Self::get_num_faces(read)?;
        if len == 84 + 50 * u64::from(num_faces) {
            Ok(())
        } else {
            Err(invalid(
                "file size does not match binary STL triangle count",
            ))
        }
    }

    /// Skips the 80-byte header and reads the triangle count of a binary STL.
    fn get_num_faces<R: Read + ?Sized>(read: &mut R) -> Result<u32> {
        let mut header = [0u8; 80];
        read.read_exact(&mut header)?;
        let mut count_buf = [0u8; 4];
        read.read_exact(&mut count_buf)?;
        Ok(u32::from_le_bytes(count_buf))
    }

    /// Factory to create a new BinaryStlReader from read.
    pub fn create_triangle_iterator(
        read: &'a mut dyn Read,
    ) -> Result<Box<dyn TriangleIterator<Item = Result<Triangle>> + 'a>> {
        let mut reader = Box::new(BufReader::new(read));
        let num_faces = Self::get_num_faces(&mut reader)? as usize;
        Ok(Box::new(BinaryStlReader {
            reader,
            index: 0,
            size: num_faces,
        })
            as Box<dyn TriangleIterator<Item = Result<Triangle>>>)
    }

    fn next_face(&mut self) -> Result<Triangle> {
        // Each triangle: 12 floats (normal + 3 vertices) * 4 bytes + 2 bytes attribute = 50 bytes
        let mut buf = [0u8; 50];
        self.reader.read_exact(&mut buf)?;

        let f = |offset: usize| -> f32 {
            f32::from_le_bytes([
                buf[offset],
                buf[offset + 1],
                buf[offset + 2],
                buf[offset + 3],
            ])
        };

        let normal = Normal::new([f(0), f(4), f(8)]);
        let vertices = [
            Vertex::new([f(12), f(16), f(20)]),
            Vertex::new([f(24), f(28), f(32)]),
            Vertex::new([f(36), f(40), f(44)]),
        ];
        // buf[48..50] is the attribute byte count, ignored

        Ok(Triangle { normal, vertices })
    }
}

impl<'a> Iterator for BinaryStlReader<'a> {
    type Item = Result<Triangle>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.size {
            self.index += 1;
            return Some(self.next_face());
        }
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.size - self.index, Some(self.size - self.index))
    }
}

impl<'a> TriangleIterator for BinaryStlReader<'a> {}
