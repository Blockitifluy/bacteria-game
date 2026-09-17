//! A clean interface for handling inputs.

use std::collections::HashMap;

use glfw::{Action, Glfw, GlfwReceiver, Key, Modifiers, MouseButton, WindowEvent};
use ultraviolet::{IVec2, Mat4, Vec2, Vec4};

use crate::{Camera, graphics::gbuffer::GBuffer};

#[doc(hidden)]
#[derive(Debug, Hash, PartialEq, PartialOrd, Eq, Clone, Copy)]
pub enum InnerKey {
    /// Keyboard
    Key(Key),
    /// Mouse
    Mouse(MouseButton),
}

#[doc(hidden)]
#[derive(Debug, Clone, Copy)]
pub struct InputEvent {
    /// Either: [`Action::Press`], [`Action::Release`] and [`Action::Repeat`]
    pub action: Action,
    /// A modifiers to the action e.g: shift and control buttons
    pub modifiers: Modifiers,
}

/// Manages the inputs from events, and provides a clean interface.
#[derive(Default, Debug)]
pub struct InputManager {
    /// The current events of the frame.
    ///
    /// Including: keyboard inputs
    pub inputs: HashMap<InnerKey, InputEvent>,
    #[doc(hidden)]
    pub raw_keys: Vec<WindowEvent>,

    /// The mouse position in screen space.
    pub mouse_pos: Vec2,
    /// The current size of the window
    pub window_size: Vec2,
    /// The character inputed
    pub input_char: Option<char>,
}

impl InputManager {
    /// Creates a new [`InputManager`].
    /// # Parameters
    /// - `window_size`: the inital size of the window.
    #[must_use]
    pub fn new(window_size: Vec2) -> Self {
        Self {
            window_size,
            ..Default::default()
        }
    }

    fn add_input(&mut self, input: InnerKey, action: Action, modifiers: Modifiers) {
        if action == Action::Release {
            let Some(input) = self.inputs.get_mut(&input) else {
                return;
            };
            input.action = Action::Release;
        } else {
            self.inputs.insert(input, InputEvent { action, modifiers });
        }
    }

    fn repeat_to_inputs(&mut self) {
        self.inputs.retain(|_, val| match val.action {
            Action::Press => {
                val.action = Action::Repeat;
                true
            }
            Action::Release => false,
            Action::Repeat => true,
        });
    }

    /// Polls and handles input events.
    pub fn handle_events(
        &mut self,
        glfw: &mut Glfw,
        events: &GlfwReceiver<(f64, WindowEvent)>,
        camera: &mut Camera,
        gbuffer: &mut GBuffer,
    ) {
        self.input_char = None;
        self.raw_keys.clear();
        self.repeat_to_inputs();

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(events) {
            match &event {
                WindowEvent::CursorPos(x, y) => {
                    self.mouse_pos = Vec2::new(*x as f32, *y as f32);
                }
                WindowEvent::Key(key, _, action, modifiers) => {
                    self.add_input(InnerKey::Key(*key), *action, *modifiers);
                }
                WindowEvent::MouseButton(mouse, action, modifiers) => {
                    self.add_input(InnerKey::Mouse(*mouse), *action, *modifiers);
                }
                WindowEvent::Size(x, y) => unsafe {
                    gl::Viewport(0, 0, *x, *y);
                    self.window_size = Vec2::new(*x as f32, *y as f32);
                    camera.update_projection(self.window_size);
                    gbuffer.on_window_resize(IVec2::new(*x, *y));
                },
                WindowEvent::Char(char) => {
                    self.input_char = Some(*char);
                }
                _ => (),
            }
            self.raw_keys.push(event);
        }
    }

    /// If the mouse clicks on an `button` or `textbox` from the GUI, do the following:
    /// - if `button` then void all button inputs to controllers,
    /// - else if `textbox` then void all inputs that aren't [`Action::Repeat`]
    /// # Parameters
    /// - `textbox_focus`: is focusing on a `textbox`
    pub fn ui_subtract(&mut self, textbox_focus: bool) {
        self.inputs.retain(|k, v| {
            !textbox_focus && matches!(k, InnerKey::Mouse(_)) && v.action != Action::Repeat
        });
    }
}

// Button inputs
impl InputManager {
    /// Gets the direction, based on the positive and negative keys on each axes, and is normalised.
    /// # Parameters
    /// - `neg_x`: the negative key for the x axis,
    /// - `pos_x`: the positive key for the x axis,
    /// - `neg_y`: the negative key for the y axis,
    /// - `pos_y`: the positive key for the y axis
    /// # Returns
    /// The key direction
    #[inline]
    #[must_use]
    pub fn key_direction_normalised(
        &self,
        neg_x: impl InputType,
        pos_x: impl InputType,
        neg_y: impl InputType,
        pos_y: impl InputType,
    ) -> Vec2 {
        let raw_dir = self.key_direction(neg_x, pos_x, neg_y, pos_y);

        if raw_dir == Vec2::zero() {
            raw_dir
        } else {
            raw_dir.normalized()
        }
    }

    /// Gets the direction, based on the positive and negative keys on each axes.
    /// # Parameters
    /// - `neg_x`: the negative key for the x axis,
    /// - `pos_x`: the positive key for the x axis,
    /// - `neg_y`: the negative key for the y axis,
    /// - `pos_y`: the positive key for the y axis
    /// # Note
    /// The direction is not normalised, for normalisation use [`Self::key_direction_normalised`].
    /// # Returns
    /// The key direction
    #[inline]
    #[must_use]
    pub fn key_direction(
        &self,
        neg_x: impl InputType,
        pos_x: impl InputType,
        neg_y: impl InputType,
        pos_y: impl InputType,
    ) -> Vec2 {
        Vec2::new(self.key_axis(neg_x, pos_x), self.key_axis(neg_y, pos_y))
    }

    /// Returns -1.0, 0.0 or 1.0 based if `neg` or `pos` is pressed.
    ///
    /// If neg is only active then it returns `-1.0`.
    /// If pos is only active then it returns `1.0`.
    /// Else, it returns `0.0`.
    #[must_use]
    pub fn key_axis(&self, neg: impl InputType, pos: impl InputType) -> f32 {
        let neg_status = self.key_held(neg);
        let pos_status = self.key_held(pos);

        if neg_status && !pos_status {
            -1.0
        } else if !neg_status && pos_status {
            1.0
        } else {
            0.0
        }
    }

    /// Gets the [`InputEvent`] of the key.
    #[must_use]
    pub fn key_input(&self, key: impl InputType) -> Option<&InputEvent> {
        self.inputs.get(&key.to_inner())
    }

    /// Gets the current action of the `key`.
    #[must_use]
    pub fn key_action(&self, key: impl InputType) -> Option<Action> {
        self.inputs.get(&key.to_inner()).map(|x| x.action)
    }

    /// Returns [`Some`] with the inputs modifiers when the `key` is pressed.
    #[must_use]
    pub fn key_pressed_modifier(&self, key: impl InputType) -> Option<Modifiers> {
        self.key_input(key).and_then(|x| {
            if x.action == Action::Press {
                Some(x.modifiers)
            } else {
                None
            }
        })
    }

    /// Returns [`Some`] with the inputs modifiers when the `key` has been released.
    #[must_use]
    pub fn key_pressed(&self, key: impl InputType) -> bool {
        self.key_action(key).is_some_and(|k| k == Action::Press)
    }

    /// Returns [`Some`] with the inputs modifiers when the `key` is pressed.
    #[must_use]
    pub fn key_release_modifier(&self, key: impl InputType) -> Option<Modifiers> {
        self.key_input(key).and_then(|x| {
            if x.action == Action::Release {
                Some(x.modifiers)
            } else {
                None
            }
        })
    }

    /// Returns `true` when the `key` is has been released.
    #[must_use]
    pub fn key_release(&self, key: impl InputType) -> bool {
        self.key_action(key).is_some_and(|k| k == Action::Release)
    }

    /// Returns [`Some`] with the inputs modifiers when the `key` is repeated.
    #[must_use]
    pub fn key_repeat_modifier(&self, key: impl InputType) -> Option<Modifiers> {
        self.key_input(key).and_then(|x| {
            if x.action == Action::Repeat {
                Some(x.modifiers)
            } else {
                None
            }
        })
    }

    /// Returns `true` when the `key` is repeated.
    #[must_use]
    pub fn key_repeat(&self, key: impl InputType) -> bool {
        self.key_action(key).is_some_and(|k| k == Action::Repeat)
    }

    /// Returns `true` if the `key` is active in anyway.
    #[must_use]
    pub fn key_held(&self, key: impl InputType) -> bool {
        self.key_action(key).is_some()
    }
}

// Mouse position
impl InputManager {
    /// The mouse position normalised to the bottom left corner of the screen.
    #[must_use]
    pub fn mouse_pos_normalised(&self) -> Vec2 {
        self.mouse_pos / self.window_size
    }

    /// The mouse position normalised centered at the center of the screen.
    #[must_use]
    pub fn mouse_dir(&self) -> Vec2 {
        let mut dir = (self.mouse_pos_normalised() - Vec2::one() * 0.5) * 2.0;
        dir.y = -dir.y;
        dir
    }

    /// Projects the mouse position to the camera's projection matrix.
    /// # Note
    /// This doesn't translate to world space (instead it's view space).
    /// # Returns
    /// The mouse position in view space
    #[must_use]
    pub fn mouse_pos_to_screen(&self, mat: Mat4) -> Vec2 {
        let norm = self.mouse_dir();

        let v4 = Vec4::new(norm.x, norm.y, 0.0, 1.0);
        let dir = mat.inversed() * v4;
        dir.xy()
    }

    /// Projects the mouse position to the camera's projection matrix and view.
    /// # Note
    /// This doesn't translate to world space (instead it's view space).
    /// # Returns
    /// The mouse position in world space.
    #[must_use]
    pub fn mouse_pos_to_world(&self, projection: Mat4, view: Mat4) -> Vec2 {
        let dir = -self.mouse_dir();
        let v4 = Vec4::new(dir.x, dir.y, 0.0, 1.0);

        -(view * projection.inversed() * v4).xy()
    }
}

/// A input type that is either a mouse or keyboard.
pub trait InputType: Copy {
    /// Gets `self` as [`InnerKey`].
    fn to_inner(self) -> InnerKey;
}

impl InputType for MouseButton {
    fn to_inner(self) -> InnerKey {
        InnerKey::Mouse(self)
    }
}

impl InputType for Key {
    fn to_inner(self) -> InnerKey {
        InnerKey::Key(self)
    }
}
