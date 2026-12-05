use minifb::{Key, Window, WindowOptions};
use std::{env, time::{Duration, Instant}};

extern crate libloading;
use libloading::Library;

const WIDTH: usize = 640;
const HEIGHT: usize = 480;
const WINDOW_TITLE: &'static str = "Libretro";
const EXPECTED_LIB_RETRO_VERSION: u32 = 1;

pub type EnvironmentCallback = unsafe extern "C" fn(command: libc::c_uint, data: *mut libc::c_void) -> bool;

unsafe extern "C" fn libretro_environment_callback(command: u32, data: *mut libc::c_void) -> bool {
    println!("libretro_environment_callback called with command: {}", command);
    false
}

fn load_core() {
    unsafe {
        let core = Library::new(
            env::var("LIBRETRO_CORE").unwrap_or("cores/gambatte_libretro.so".to_string())
        ).expect("Failed to load core");

        let retro_init: unsafe extern "C" fn() = *(core.get(b"retro_init").unwrap());
        let retro_api_version: unsafe extern "C" fn() -> libc::c_uint = *(core.get(b"retro_api_version").unwrap());
        let retro_set_environment: unsafe extern "C" fn(callback: EnvironmentCallback) = *(core.get(b"retro_set_environment").unwrap());

        let api_version = retro_api_version();

        println!("API Version: {}", api_version);

        if api_version != EXPECTED_LIB_RETRO_VERSION {
            panic!("The selected core was compiled for a LibRetro API that is unsupported. Expected {}, got {}", EXPECTED_LIB_RETRO_VERSION, api_version);
        }

        retro_set_environment(libretro_environment_callback);
        retro_init();
    }
}

fn main() {
    let mut buffer: Vec<u32> = vec![0; HEIGHT * WIDTH];
    let mut window = Window::new(
        WINDOW_TITLE,
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    ).unwrap_or_else(|e| {
        panic!("{}", e);
    });

    // Limit to 60fps
    window.set_target_fps(60);

    let mut x: usize = 0;
    let mut y: usize = 0;

    let mut fps_timer = Instant::now();
    let mut fps_counter = 0;

    load_core();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Clear buffer for every frame
        buffer.fill(0x00000000);

        fps_counter += 1;
        let elapsed = fps_timer.elapsed();
        if elapsed >= Duration::from_secs(1) {
            let fps = fps_counter as f64 / elapsed.as_secs_f64();
            window.set_title(&format!("{} : {:.2}fps", WINDOW_TITLE, fps));
            fps_counter = 0;
            fps_timer = Instant::now();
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