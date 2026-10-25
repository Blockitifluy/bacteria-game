//! Graphical user interface holder
use std::{collections::HashMap, sync::Arc};

use glfw::{Key, MouseButton};
use smallvec::SmallVec;
use ultraviolet::Vec2;

use crate::{
    game::GameContext,
    graphics::{Drawable, shader::ui_shader},
    ui::{Interact, Text, UIType, Visibility},
};

/// The keys used in [`GUI::interfaces`].
#[derive(Eq, Hash, PartialEq, Clone, Debug)]
#[allow(missing_docs)]
pub enum UIHandle {
    /// FPS counter
    FPS,
    /// Light Color Red
    LightRed,
    /// Light Color Green
    LightGreen,
    /// Light Color Blue
    LightBlue,
    /// Light Range
    LightRange,
    /// Light Intensity
    LightIntensity,

    /// Prop Texture
    PropTexture,
    /// Prop Scale X
    PropScaleX,
    /// Prop Scale Y
    PropScaleY,
    /// Prop Rotation
    PropRotation,
    /// Prop Z-Index
    PropZIndex,
    /// Prop Frame
    PropFrame,

    EditorNone,
    EditorAdd,
    EditorBrush,
    EditorBucket,
    EditorHidden,
    EditorLight,
    EditorMinus,
    EditorModify,
    EditorProp,
    EditorTile,
    EditorShading,
    EditorTileID,
    EditorController,
    EditorControllerSelect,

    /// Other type of UI.
    Other(Arc<str>),
}

/// Holds all of the graphical user interfaces.
#[derive(Default)]
pub struct GUI {
    /// Map of all interfaces, with the keys of [`UIHandle`].
    pub interfaces: HashMap<UIHandle, UIType>,

    focus_button: Option<UIHandle>,
    focus_textbox: Option<UIHandle>,
    /// The last textbox edited
    last_focus_textbox: Option<UIHandle>,
}

impl GUI {
    /// Gets the handle of the currently focused button.
    ///
    /// Can return [`None`], if nothing is focused.
    #[must_use]
    pub const fn focused_button(&self) -> Option<&UIHandle> {
        self.focus_button.as_ref()
    }

    /// Gets the handle of the currently focused textbox.
    ///
    /// Can return [`None`], if nothing is focused.
    #[must_use]
    pub const fn focused_textbox(&self) -> Option<&UIHandle> {
        self.focus_textbox.as_ref()
    }

    /// Gets the handle of the textbox focused last frame.
    ///
    /// Can return [`None`], if nothing is focused.
    #[must_use]
    pub const fn last_focused_textbox(&self) -> Option<&UIHandle> {
        self.last_focus_textbox.as_ref()
    }

    /// Removes inputs based on the status of the focused interfaces.
    pub fn ui_substract(&self, input: &mut crate::input::InputManager) {
        let textbox_focus = self.focused_textbox().is_some();
        if textbox_focus || self.focused_button().is_some() {
            input.ui_subtract(textbox_focus);
        }
    }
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

    /// Enables the UI element attached to `handle`.
    /// # Parameters
    /// - `handle`: the handle of the UI element,
    /// - `text`: optionally set the text of the UI element (if the element is a [`super::TextButton`]).
    pub fn enable_ui(&mut self, handle: &UIHandle, text: Option<String>) {
        let Some(ui) = self.interfaces.get_mut(handle) else {
            return;
        };

        match ui {
            UIType::Label(e) => {
                e.set_visibility(true);
                if let Some(text) = text {
                    e.set_text(text);
                }
            }
            UIType::Image(e) => {
                e.set_visibility(true);
            }
            UIType::TextButton(e) => {
                e.set_visibility(true);
                e.enable(true);
                if let Some(text) = text {
                    e.set_text(text);
                }
            }
            UIType::ImageButton(e) => {
                e.set_visibility(true);
                e.enable(true);
            }
            UIType::Textbox(e) => {
                e.set_visibility(true);
                e.enable(true);
                if let Some(text) = text {
                    e.input_text = text;
                }
            }
        }
    }

    /// Disables the UI element attached to `handle`.
    /// # Parameters
    /// - `handle`: the handle of the UI element
    pub fn disable_ui(&mut self, handle: &UIHandle) {
        let Some(ui) = self.interfaces.get_mut(handle) else {
            return;
        };

        match ui {
            UIType::Label(e) => {
                e.set_visibility(false);
            }
            UIType::Image(e) => {
                e.set_visibility(false);
            }
            UIType::TextButton(e) => {
                e.set_visibility(false);
                e.enable(false);
            }
            UIType::ImageButton(e) => {
                e.set_visibility(false);
                e.enable(false);
            }
            UIType::Textbox(e) => {
                e.set_visibility(false);
                e.enable(false);
            }
        }
    }

    fn set_editing_textbox(&mut self, to: Option<UIHandle>) {
        self.last_focus_textbox = self.focus_textbox.clone();
        self.focus_textbox = to;
    }

    fn click_update(&mut self, interact_over: &[UIHandle]) {
        let mut edit_change = false;
        for (handle, ui) in interact_over.iter().map(|h| (h, &self.interfaces[h])) {
            let Some(interact) = ui.as_interactable() else {
                continue;
            };

            if !interact.enabled() {
                continue;
            }

            if ui.as_button().is_some() {
                self.focus_button = Some(handle.clone());
            }

            if matches!(ui, UIType::Textbox(_)) {
                self.last_focus_textbox = self.focus_textbox.clone();
                self.focus_textbox = Some(handle.clone());
                edit_change = true;
            }
        }

        if !edit_change {
            self.set_editing_textbox(None);
        }
    }

    fn handle_textbox(&mut self, input_character: Option<char>, backspace: bool) {
        let Some(handle) = &self.focus_textbox else {
            return;
        };

        let Some(UIType::Textbox(textbox)) = self.interfaces.get_mut(handle) else {
            return;
        };

        if backspace {
            textbox.input_text.pop();
        }

        if let Some(c) = input_character {
            textbox.input_text.push(c);
        }
    }

    /// Gets the [`UIHandle`] under `point`.
    /// # Parameters
    /// - `window_size`: the size of the window,
    /// - `point`: the point under the ui
    /// # Returns
    /// All UI under `point`.
    #[must_use]
    pub fn get_ui_at(&self, window_size: Vec2, point: Vec2) -> SmallVec<[UIHandle; 2]> {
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
        let mouse_click = context.input.key_pressed(MouseButton::Button1);
        let exit_textbox = context.input.key_pressed(Key::Enter);
        let backspace = context.input.key_pressed(Key::Backspace);

        let mut mouse_pos = context.input.mouse_pos;
        mouse_pos.y = context.input.window_size.y - mouse_pos.y;

        let interact_over = self.get_ui_at(context.input.window_size, mouse_pos);

        self.focus_button = None;
        self.last_focus_textbox = None;
        if mouse_click {
            self.click_update(&interact_over);
        }

        if exit_textbox {
            self.set_editing_textbox(None);
        } else {
            self.handle_textbox(context.input.input_char, backspace);
        }
    }
}

impl Drawable<&GameContext> for GUI {
    fn draw(&self, game_context: &GameContext) {
        // Draw on top
        unsafe {
            gl::Clear(gl::DEPTH_BUFFER_BIT);
        }

        ui_shader().use_prog();
        for ui in self.interfaces.values() {
            ui.draw(game_context);
        }
    }
}
