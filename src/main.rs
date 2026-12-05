use minifb::{Key, Window, WindowOptions};

const WIDTH: usize = 640;
const HEIGHT: usize = 480;

fn main() {
    let mut buffer: Vec<u32> = vec![0; HEIGHT * WIDTH];
    let mut window = Window::new(
        "Libretro",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    ).unwrap_or_else(|e| {
        panic!("{}", e);
    });

    // Limit to 60fps
    // window.limit_update_rate(Some(std::time::Duration::from_micros(16600)));
    window.set_target_fps(60);

    let mut x: usize = 0;
    let mut y: usize = 0;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Clear buffer for every frame
        for pixel in &mut buffer {
            *pixel = 0x00000000;
        }

        if window.is_key_down(Key::Left) && x > 0 {
            x -= 1;
        }
        if window.is_key_down(Key::Right) && x < WIDTH - 1 {
            x += 1;
        }
        if window.is_key_down(Key::Up) && y > 0 {
            y -= 1;
        }
        if window.is_key_down(Key::Down) && y < HEIGHT - 1 {
            y += 1;
        }

        buffer[y * WIDTH + x] = 0x0000FFFF;

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}