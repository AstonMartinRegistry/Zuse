//! Scratch storage for repeated response generation.
#[derive(Default)]
pub struct ResponseBuffer {
    bytes: Vec<u8>,
    max_retained: usize,
}
impl ResponseBuffer {
    /// Cap retained capacity between calls, without limiting a single response.
    pub fn new(max_retained: usize) -> Self {
        Self {
            bytes: Vec::new(),
            max_retained,
        }
    }
    /// Append a response into empty storage and borrow it until the next call.
    /// Oversized storage is dropped at the start of the next call. Clearing
    /// does not erase old bytes. Do not use for secrets requiring zeroization.
    pub fn write(&mut self, fill: impl FnOnce(&mut Vec<u8>)) -> &[u8] {
        if self.bytes.capacity() > self.max_retained {
            self.bytes = Vec::new()
        }
        self.bytes.clear();
        fill(&mut self.bytes);
        &self.bytes
    }
}
