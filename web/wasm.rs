#[path = "../src/render.rs"]
mod render;

use std::cell::RefCell;

thread_local! {
    static RGBA: RefCell<Vec<u8>> = RefCell::new(Vec::new());
}

#[no_mangle]
pub extern "C" fn render_frame(size: u32, x: f32, y: f32, span: f32) -> *const u8 {
    let size = size.clamp(1, 600);
    let frame = render::Keyframe {
        x_center: x,
        y_center: y,
        x_size: span,
        y_size: span,
        index: 0,
    };
    RGBA.with(|buffer| {
        let mut buffer = buffer.borrow_mut();
        buffer.clear();
        for pixel in render::draw_frame(size, size, frame) {
            buffer.extend_from_slice(&[pixel.r, pixel.g, pixel.b, pixel.a]);
        }
        buffer.as_ptr()
    })
}
