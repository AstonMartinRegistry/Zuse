//! Request RGBA8 directly from zune-jpeg without an intermediate RGB image.
pub use zune_core::options::DecoderOptions;
use zune_core::{bytestream::ZCursor, colorspace::ColorSpace};
use zune_jpeg::JpegDecoder;

#[derive(Debug, PartialEq, Eq)]
pub struct Rgba {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

/// Decode with the caller's dimension, strictness and decoder settings, changing
/// only the output color. The byte limit covers output, not decoder scratch space.
/// Returns None for unsupported layouts, decoder errors or oversized output.
/// No EXIF rotation, ICC transform or metadata retention.
pub fn jpeg_rgba_with(data: &[u8], options: DecoderOptions, max_bytes: usize) -> Option<Rgba> {
    let options = options.jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(data), options);
    decoder.decode_headers().ok()?;
    let (width, height) = decoder.dimensions()?;
    let len = width.checked_mul(height)?.checked_mul(4)?;
    if len == 0
        || len > max_bytes
        || decoder.output_colorspace() != Some(ColorSpace::RGBA)
        || decoder.output_buffer_size() != Some(len)
    {
        return None;
    }
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(len).ok()?;
    pixels.resize(len, 0);
    decoder.decode_into(&mut pixels).ok()?;
    Some(Rgba {
        width,
        height,
        pixels,
    })
}

/// Decode into RGBA with strict mode and explicit dimension and output limits.
pub fn jpeg_rgba(
    data: &[u8],
    max_width: usize,
    max_height: usize,
    max_bytes: usize,
) -> Option<Rgba> {
    let options = DecoderOptions::default()
        .set_strict_mode(true)
        .set_max_width(max_width)
        .set_max_height(max_height);
    jpeg_rgba_with(data, options, max_bytes)
        .filter(|i| i.width <= max_width && i.height <= max_height)
}
