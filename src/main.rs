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
