extern crate gl;
extern crate glfw;

use std::ffi::CString;

use glfw::{Action, Context, Key};

use crate::{
    graphics::{Shader, texture::Texture},
    sprite::Sprite,
};

pub mod sprite;
pub mod graphics {
    pub use shader::Shader;

    pub mod shader;
    pub mod texture;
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
        gl::Enable(gl::TEXTURE_2D);
    }

    println!("compiling shaders");
    let shader = Shader::new();

    let test_texture = include_bytes!("resources/test.png");

    let test_texture = Texture::from_bytes(test_texture).expect("couldn't load texture");

    let mut player = Sprite::new_from_texture(test_texture);

    unsafe {
        let texture0_name = CString::new("texture0").unwrap();
        shader.use_prog();
        gl::Uniform1i(shader.get_uniform_location(&texture0_name), 0);
    }

    while !window.should_close() {
        window.swap_buffers();

        unsafe {
            gl::ClearColor(1.0, 0.0, 1.0, 1.0);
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
