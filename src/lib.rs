mod render;
pub use render::{draw_frame, Keyframe, Pixel};

use std::fs::File;
use std::path::Path;

pub fn get_interpolated_frames(keyframes: &[Keyframe]) -> Vec<Keyframe> {
    keyframes
        .windows(2)
        .flat_map(|window| {
            let start = window[0];
            let end = window[1];
            (start.index..end.index).map(move |idx| start.interpolate(end, idx))
        })
        .collect()
}

#[derive(Debug)]
pub enum AnimationError {
    FileCreateError,
    EncoderError,
    FrameCreateError,
    FrameEncodeError,
}

pub struct Animation {
    delay: u16,
    encoder: gif::Encoder<File>,
    frames: Vec<gif::Frame<'static>>,
}

impl Animation {
    pub fn new(
        path: impl AsRef<Path>,
        width: u16,
        height: u16,
        framerate: f32,
    ) -> Result<Self, AnimationError> {
        let file = File::create(path).map_err(|_| AnimationError::FileCreateError)?;
        let mut encoder = gif::Encoder::new(file, width, height, &[])
            .map_err(|_| AnimationError::EncoderError)?;

        encoder
            .set_repeat(gif::Repeat::Infinite)
            .map_err(|_| AnimationError::EncoderError)?;

        let delay = (100.0 / framerate) as u16;

        let frames = Vec::new();

        Ok(Self {
            encoder,
            delay,
            frames,
        })
    }

    pub fn add_frames(&mut self, frames: Vec<Frame>) {
        self.frames.extend(frames.into_iter().map(|f| f.inner));
    }

    pub fn write_animation(self) -> Result<(), AnimationError> {
        let mut encoder = self.encoder;
        let delay = self.delay;
        self.frames
            .into_iter()
            .map(|mut frame| {
                frame.delay = delay;
                encoder.write_frame(&frame)
            })
            .collect::<Result<(), _>>()
            .map_err(|_| AnimationError::FrameEncodeError)
    }
}

#[derive(Debug, Clone)]
pub struct Frame {
    inner: gif::Frame<'static>,
}

impl Frame {
    pub fn empty() -> Self {
        Self {
            inner: gif::Frame::from_rgb(0, 0, &[]),
        }
    }

    pub fn from_pixels(width: u16, height: u16, pixels: Vec<Pixel>) -> Self {
        assert!(pixels.len() == width as usize * height as usize);

        let mut buffer = Vec::with_capacity(4 * pixels.len());
        for pixel in pixels {
            buffer.push(pixel.r);
            buffer.push(pixel.g);
            buffer.push(pixel.b);
            buffer.push(pixel.a);
        }

        let frame = gif::Frame::from_rgba(width, height, &mut buffer);

        Self { inner: frame }
    }
}
