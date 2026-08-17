//! Graphical user interface holder
use std::{collections::HashMap, sync::Arc};

use glfw::{Key, MouseButton, WindowEvent};
use smallvec::SmallVec;
use ultraviolet::{UVec2, Vec2};

use crate::{
    game::GameContext,
    graphics::{Drawable, Shader},
    ui::UIType,
};

/// The keys used in [`GUI::interfaces`].
#[derive(Eq, Hash, PartialEq, Clone, Debug)]
pub enum UIHandle {
    /// FPS counter
    FPS,
    /// Light Color Red
    LightRed,
    /// Light Color Green
    LightGreen,
    /// Light Color Blue
    LightBlue,

    /// Other type of UI.
    Other(Arc<str>),
}

/// Holds all of the graphical user interfaces.
#[derive(Default)]
pub struct GUI {
    /// Map of all interfaces, with the keys of [`UIHandle`].
    pub interfaces: HashMap<UIHandle, UIType>,
    /// The current button being pressed
    pub press_button: Option<UIHandle>,
    /// The current textbox edited
    pub editing_textbox: Option<UIHandle>,
    /// The last textbox edited
    pub last_editing_textbox: Option<UIHandle>,
}

impl GUI {
    /// Gets a UI element as `T`.
    /// # Parameters
    /// - `handle`: the key
    /// # Generic Parameters
    /// - `T`: into target
    /// # Returns
    /// A borrow of `T`, returns [`None`] if element is not found or element is valid.
    #[must_use]
    pub fn get_as<T: 'static>(&self, handle: &UIHandle) -> Option<&T> {
        self.interfaces.get(handle)?.into::<T>()
    }

    /// Gets a UI element as `T` mutably.
    /// # Parameters
    /// - `handle`: the key
    /// # Generic Parameters
    /// - `T`: into target
    /// # Returns
    /// A mutable borrow of `T`, returns [`None`] if element is not found or element is valid.
    #[must_use]
    pub fn get_as_mut<T: 'static>(&mut self, handle: &UIHandle) -> Option<&mut T> {
        self.interfaces.get_mut(handle)?.into_mut::<T>()
    }

    fn set_editing_textbox(&mut self, to: Option<UIHandle>) {
        self.last_editing_textbox = self.editing_textbox.clone();
        self.editing_textbox = to;
    }

    fn click_update(&mut self, interact_over: &[UIHandle]) {
        let mut edit_change = false;
        for (handle, ui) in interact_over.iter().map(|h| (h, &self.interfaces[h])) {
            if ui.as_button().is_some() {
                self.press_button = Some(handle.clone());
            }

            if matches!(ui, UIType::Textbox(_)) {
                self.last_editing_textbox = self.editing_textbox.clone();
                self.editing_textbox = Some(handle.clone());
                edit_change = true;
            }
        }

        if !edit_change {
            self.set_editing_textbox(None);
        }
    }

    fn handle_textbox(&mut self, input_character: Option<char>, backspace: bool) {
        let Some(handle) = &self.editing_textbox else {
            return;
        };

        let Some(UIType::Textbox(textbox)) = self.interfaces.get_mut(handle) else {
            return;
        };

        if backspace {
            textbox.label.text.pop();
        }

        if let Some(c) = input_character {
            textbox.label.text.push(c);
        }
    }

    /// Gets the [`UIHandle`] under `point`.
    /// # Parameters
    /// - `window_size`: the size of the window,
    /// - `point`: the point under the ui
    /// # Returns
    /// All UI under `point`.
    #[must_use]
    pub fn get_ui_at(&self, window_size: UVec2, point: Vec2) -> SmallVec<[UIHandle; 2]> {
        self.interfaces
            .iter()
            .filter_map(|(h, ui)| {
                let button = ui.as_interactable()?;

                button
                    .hitbox(window_size)
                    .point_intersects(point)
                    .then_some(h.clone())
            })
            .collect()
    }

    /// Updates `self`, including the button pressed.
    pub fn update(&mut self, context: &GameContext) {
        let mut exit_textbox = false;
        let mut input_character = None;
        let mut backspace = false;

        let mut is_mouse_press = false;

        for event in &context.window_events {
            match event {
                WindowEvent::MouseButton(MouseButton::Button1, glfw::Action::Press, _) => {
                    is_mouse_press = true;
                }
                WindowEvent::Key(Key::Backspace, _, glfw::Action::Press, _) => {
                    backspace = true;
                }
                WindowEvent::Char(c) => {
                    input_character = Some(*c);
                }
                WindowEvent::Key(Key::Enter, _, glfw::Action::Press, _) => {
                    exit_textbox = true;
                }
                _ => (),
            }
        }

        let mut mouse_pos = context.mouse_pos;
        mouse_pos.y = context.window_size.y as f32 - mouse_pos.y;

        let interact_over = self.get_ui_at(context.window_size, mouse_pos);

        self.press_button = None;
        self.last_editing_textbox = None;
        if is_mouse_press {
            self.click_update(&interact_over);
        }

        if !exit_textbox {
            //     println!("exit {:?}", self.editing_textbox);
            //     self.set_editing_textbox(None);
            // } else {
            self.handle_textbox(input_character, backspace);
        }
    }
}

impl Drawable<(&GameContext, &Shader)> for GUI {
    fn draw(&self, shader: &Shader, (game_context, text_shader): (&GameContext, &Shader)) {
        for ui in self.interfaces.values() {
            ui.draw(shader, (game_context, text_shader));
        }
    }
}
