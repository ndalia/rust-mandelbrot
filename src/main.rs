use std::ops::{Add, Mul};
use std::sync::{Arc, Mutex};
use std::thread;

use rayon::prelude::*;

use mandelbrot::*;

const WIDTH: u16 = 500;
const HEIGHT: u16 = 500;

const FRAMERATE: f32 = 24.0;

const KEYFRAMES: [Keyframe; 3] = [
    Keyframe {
        x_center: -0.75,
        y_center: 0.0,
        x_size: 3.5,
        y_size: 3.5,
        index: 0,
    },
    Keyframe {
        x_center: -1.35,
        y_center: 0.0,
        x_size: 0.2,
        y_size: 0.2,
        index: 100,
    },
    Keyframe {
        x_center: -0.75,
        y_center: 0.0,
        x_size: 3.5,
        y_size: 3.5,
        index: 300,
    },
];

const MAX_ITER: usize = 255;

fn main() -> Result<(), String> {
    let mut preview = false;
    let mut threads = false;
    let mut output = String::from("anim.gif");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--preview" => preview = true,
            "--threads" => threads = true,
            "--output" => output = args.next().ok_or("--output requires a file path")?,
            "--help" => {
                println!("mandelbrot [--preview] [--threads] [--output FILE]");
                return Ok(());
            }
            _ => return Err(format!("Unknown argument: {} (see --help)", arg)),
        }
    }
    let (width, height) = if preview { (160, 160) } else { (WIDTH, HEIGHT) };
    let mut keyframes = KEYFRAMES;
    if preview {
        for key in &mut keyframes {
            key.index /= 5;
        }
    }
    let mut animation = Animation::new(&output, width, height, FRAMERATE)
        .map_err(|error| format!("Could not create {}: {:?}", output, error))?;
    println!("Rendering {}x{} frames...", width, height);
    let frames = if threads {
        frames_native(width, height, &keyframes)
    } else {
        frames_rayon(width, height, &keyframes)
    };
    let count = frames.len();
    animation.add_frames(frames);
    animation
        .write_animation()
        .map_err(|error| format!("Encoding failed: {:?}", error))?;
    println!("Wrote {} frames to {}", count, output);
    Ok(())
}

/// Parallel frame builder that only uses Rust threads and synchronization primitives.
pub fn frames_native(width: u16, height: u16, keyframes: &[Keyframe]) -> Vec<Frame> {
    let keys = get_interpolated_frames(keyframes);
    let len = keys.len();
    let vec = vec![Frame::empty(); len];
    let mut handles = vec![];
    let mutex = Arc::new(Mutex::new(vec));
    for i in 0..len {
        let mutex = Arc::clone(&mutex);
        let val = keys[i];
        handles.push(thread::spawn(move || {
            let pixels = draw_frame(width.into(), height.into(), val);
            let frame = Frame::from_pixels(width, height, pixels);
            let mut guard = mutex.lock().unwrap();
            guard[i] = frame;
        }));
    }
    handles.into_iter().for_each(|t| t.join().unwrap());
    Mutex::into_inner(Arc::try_unwrap(mutex).unwrap()).unwrap()
}

/// Parallel frame builder that uses Rayon.
pub fn frames_rayon(width: u16, height: u16, keyframes: &[Keyframe]) -> Vec<Frame> {
    let keys = get_interpolated_frames(keyframes);
    keys.par_iter()
        .map(|frame| {
            let pixels = draw_frame(width.into(), height.into(), *frame);
            Frame::from_pixels(width, height, pixels)
        })
        .collect()
}

pub fn calc_pixel((x, y): (f32, f32)) -> Pixel {
    let c = Complex::new(x, y);
    let mut z = Complex::new(0.0, 0.0);
    let mut iters = 0;

    while z.norm() < 8192.0 && iters < MAX_ITER {
        z = z * z + c;
        iters += 1;
    }

    let mut intensity: f32 = 0.0;
    if iters < MAX_ITER {
        let log_zn = z.norm().log2() / 2.0;
        let nu = log_zn.log2();
        intensity = ((iters as f32) + 1.0 - nu) / (MAX_ITER as f32);
    }
    let r = intensity.powf(2.0);
    let g = intensity;
    let b = intensity.sqrt();
    Pixel::from_rgb(r, g, b)
}

pub fn draw_frame(width: u32, height: u32, keyframe: Keyframe) -> Vec<Pixel> {
    let mut vec = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let (new_x, new_y) = keyframe.get_coordinate(x, y, width, height);
            let pix = calc_pixel((new_x, new_y));
            vec.push(pix);
        }
    }
    vec
}

#[derive(Clone, Copy, Debug)]
struct Complex {
    x: f32,
    y: f32,
}

impl Complex {
    pub fn new(x: f32, y: f32) -> Self {
        Complex { x, y }
    }

    pub fn norm(&self) -> f32 {
        self.x.powi(2) + self.y.powi(2)
    }
}

impl Add for Complex {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        let new_x = self.x + rhs.x;
        let new_y = self.y + rhs.y;
        Complex::new(new_x, new_y)
    }
}

impl Mul for Complex {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let new_x = (self.x * rhs.x) - (self.y * rhs.y);
        let new_y = (self.x * rhs.y) + (self.y * rhs.x);
        Complex::new(new_x, new_y)
    }
}
