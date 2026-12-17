use std::ops::{Add, Mul};

const MAX_ITER: usize = 255;

#[derive(Clone, Copy)]
pub struct Keyframe {
    pub x_center: f32,
    pub y_center: f32,
    pub x_size: f32,
    pub y_size: f32,
    pub index: usize,
}

impl Keyframe {
    pub(crate) fn interpolate(&self, other: Keyframe, idx: usize) -> Self {
        let t = (idx - self.index) as f32 / (other.index - self.index) as f32;
        let flerp = |a, b| a + (b - a) * t;
        Keyframe {
            x_center: flerp(self.x_center, other.x_center),
            y_center: flerp(self.y_center, other.y_center),
            x_size: flerp(self.x_size, other.x_size),
            y_size: flerp(self.y_size, other.y_size),
            index: idx,
        }
    }

    pub fn get_coordinate(&self, x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
        let x_offset = self.x_center - self.x_size / 2.0;
        let x = (x as f32 / width as f32) * self.x_size + x_offset;

        let y_offset = self.y_center + self.y_size / 2.0;
        let y = y_offset - (y as f32 / height as f32) * self.y_size;

        (x, y)
    }
}

pub struct Pixel {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Pixel {
    pub fn from_rgb(r: f32, g: f32, b: f32) -> Self {
        let r = (255.0 * r) as u8;
        let g = (255.0 * g) as u8;
        let b = (255.0 * b) as u8;

        Self { r, g, b, a: 255 }
    }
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
