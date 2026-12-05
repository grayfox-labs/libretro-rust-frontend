use minifb::{Key, Window, WindowOptions};
use std::{env, time::{Duration, Instant}};
use libretro_sys::CoreAPI;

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

fn load_core() -> (Library, CoreAPI) {
    unsafe {
        let dylib = Library::new(
            env::var("LIBRETRO_CORE").unwrap_or("cores/gambatte_libretro.so".to_string())
        ).expect("Failed to load core");

        let core_api = CoreAPI {
            retro_set_environment: *(dylib.get(b"retro_set_environment").unwrap()),
            retro_set_video_refresh: *(dylib.get(b"retro_set_video_refresh").unwrap()),
            retro_set_audio_sample: *(dylib.get(b"retro_set_audio_sample").unwrap()),
            retro_set_audio_sample_batch: *(dylib.get(b"retro_set_audio_sample_batch").unwrap()),
            retro_set_input_poll: *(dylib.get(b"retro_set_input_poll").unwrap()),
            retro_set_input_state: *(dylib.get(b"retro_set_input_state").unwrap()),

            retro_init: *(dylib.get(b"retro_init").unwrap()),
            retro_deinit: *(dylib.get(b"retro_deinit").unwrap()),

            retro_api_version: *(dylib.get(b"retro_api_version").unwrap()),

            retro_get_system_info: *(dylib.get(b"retro_get_system_info").unwrap()),
            retro_get_system_av_info: *(dylib.get(b"retro_get_system_av_info").unwrap()),
            retro_set_controller_port_device: *(dylib.get(b"retro_set_controller_port_device").unwrap()),

            retro_reset: *(dylib.get(b"retro_reset").unwrap()),
            retro_run: *(dylib.get(b"retro_run").unwrap()),

            retro_serialize_size: *(dylib.get(b"retro_serialize_size").unwrap()),
            retro_serialize: *(dylib.get(b"retro_serialize").unwrap()),
            retro_unserialize: *(dylib.get(b"retro_unserialize").unwrap()),

            retro_cheat_reset: *(dylib.get(b"retro_cheat_reset").unwrap()),
            retro_cheat_set: *(dylib.get(b"retro_cheat_set").unwrap()),

            retro_load_game: *(dylib.get(b"retro_load_game").unwrap()),
            retro_load_game_special: *(dylib.get(b"retro_load_game_special").unwrap()),
            retro_unload_game: *(dylib.get(b"retro_unload_game").unwrap()),

            retro_get_region: *(dylib.get(b"retro_get_region").unwrap()),
            retro_get_memory_data: *(dylib.get(b"retro_get_memory_data").unwrap()),
            retro_get_memory_size: *(dylib.get(b"retro_get_memory_size").unwrap()),
        };

        let api_version = (core_api.retro_api_version)();
        println!("API Version: {}", api_version);

        if api_version != EXPECTED_LIB_RETRO_VERSION {
            panic!("The loaded core was compiled with an API version that does not match the expected version. Expected {}, got {}", EXPECTED_LIB_RETRO_VERSION, api_version);
        }

        (core_api.retro_set_environment)(libretro_environment_callback);
        (core_api.retro_init)();

        return (dylib, core_api)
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