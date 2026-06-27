extern crate gl;
extern crate glfw;

use glfw::{Action, Context, Key};

use crate::{shaders::Shader, sprite::Sprite};

pub mod sprite;
pub mod shaders {
    pub use shaders::*;

    mod shaders;
}

fn main() {
    use glfw::fail_on_errors;
    let mut glfw = glfw::init(fail_on_errors!()).unwrap();

    let (mut window, events) = glfw
        .create_window(900, 900, "Bacteria", glfw::WindowMode::Windowed)
        .expect("failed to create GLFW window");

    window.make_current();
    window.set_key_polling(true);
    gl::load_with(|s| glfw.get_proc_address_raw(s).unwrap() as *const std::os::raw::c_void);

    unsafe {
        window.set_framebuffer_size_callback(|_, width, height| gl::Viewport(0, 0, width, height));
    }

    println!("compiling shaders");
    let shader = Shader::new();

    let mut player = Sprite::default();

    while !window.should_close() {
        window.swap_buffers();

        unsafe {
            gl::ClearColor(0.0, 0.0, 0.0, 0.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }

        player.draw(&shader);

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            println!("{:?}", event);

            match event {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true);
                }
                glfw::WindowEvent::Key(Key::R, _, Action::Press, _) => {
                    player.rotation += 0.1;
                }
                _ => {}
            }
        }
    }
}
