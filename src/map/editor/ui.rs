//! Loads user interface to the game if the game mode is `Editor`.

use prisma::Rgb;

use crate::{
    graphics::texture::get_texture,
    ui::{
        Image, Textbox, UDim2, UIType, Visibility,
        gui::{GUI, UIHandle},
        textbox::TextboxBuilder,
    },
};

/// Loads the UI for the editor.
pub fn load_ui(gui: &mut GUI) {
    editor_icons(gui);

    let editor_root = Textbox::builder()
        .size(UDim2::from_offset(100.0, 30.0))
        .text_scale(0.75)
        .texture(get_texture("transparent"))
        .z_index(0.0);

    let style_textbox = Textbox::builder()
        .size(UDim2::from_offset(500.0, 30.0))
        .z_index(0.0)
        .texture(get_texture("transparent"))
        .text_scale(0.75);
    let mut tile_id_textbox = style_textbox
        .clone()
        .pos(UDim2::new(1.0, -80.0, 0.0, 130.0))
        .placeholder_text("Tile ID")
        .build_u();
    "0".clone_into(&mut tile_id_textbox.input_text);

    gui.interfaces.insert(
        UIHandle::EditorTileID,
        UIType::Textbox(Box::new(tile_id_textbox)),
    );

    let controller_select = style_textbox
        
        .pos(UDim2::new(1.0, -100.0, 0.0, 180.0))
        .placeholder_text("controller")
        .build_u();

    gui.interfaces.insert(
        UIHandle::EditorControllerSelect,
        UIType::Textbox(Box::new(controller_select)),
    );

    load_light_text(&editor_root, gui);
    load_prop_text(&editor_root, gui);
}

fn editor_icons(gui: &mut GUI) {
    let tool_icons = [
        (UIHandle::EditorBrush, "editor-button-brush"),
        (UIHandle::EditorBucket, "editor-button-bucket"),
        (UIHandle::EditorLight, "editor-button-light"),
        (UIHandle::EditorProp, "editor-button-prop"),
        (UIHandle::EditorTile, "editor-button-tile"),
        (UIHandle::EditorController, "editor-button-controller"),
        (UIHandle::EditorShading, "editor-button-shading"),
    ];

    let mod_icons = [
        (UIHandle::EditorAdd, "editor-button-add"),
        (UIHandle::EditorMinus, "editor-button-minus"),
        (UIHandle::EditorModify, "editor-button-pencil"),
        (UIHandle::EditorHidden, "editor-button-hidden"),
    ];

    load_row(gui, &tool_icons, 30.0);
    load_row(gui, &mod_icons, 80.0);
}

fn load_row(gui: &mut GUI, icons: &[(UIHandle, &str)], y: f32) {
    const X_MARGIN: f32 = -60.0;

    let mut editor_builder = Image::builder()
        .size(UDim2::from_offset(40.0, 40.0))
        .z_index(0.0)
        .to_button();

    for (i, (handle, texture)) in icons.iter().cloned().enumerate() {
        let margin_x = i as f32 * X_MARGIN;

        editor_builder = editor_builder.map(|b| {
            b.texture(get_texture(texture))
                .pos(UDim2::new(1.0, -60.0 + margin_x, 0.0, y))
        });

        gui.interfaces.insert(
            handle,
            crate::ui::UIType::ImageButton(Box::new(editor_builder.build_u())),
        );
    }
}

macro_rules! add_ui {
    ($gui:expr, $handle:expr, $ui:expr) => {
        $gui.interfaces.insert($handle, $ui);
    };
}

fn load_light_text(editor_root: &TextboxBuilder, gui: &mut GUI) {
    use crate::UIType::Textbox as TBox;

    let mut paint_red = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 0.0, 0.0))
        .placeholder_text("red")
        .build_u();
    paint_red.set_visibility(false);
    let mut paint_green = editor_root
        .clone()
        .text_color(Rgb::new(0.0, 1.0, 0.0))
        .placeholder_text("green")
        .pos(UDim2::from_offset(0.9, 40.0))
        .build_u();
    paint_green.set_visibility(false);
    let mut paint_blue = editor_root
        .clone()
        .text_color(Rgb::new(0.0, 0.0, 1.0))
        .placeholder_text("blue")
        .pos(UDim2::from_offset(0.0, 80.0))
        .build_u();
    paint_blue.set_visibility(false);

    let mut light_range = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("range")
        .pos(UDim2::from_offset(0.0, 120.0))
        .build_u();
    light_range.set_visibility(false);
    let mut light_intensity = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("intensity")
        .pos(UDim2::from_offset(0.0, 160.0))
        .build_u();
    light_intensity.set_visibility(false);

    add_ui!(gui, UIHandle::LightRed, TBox(Box::new(paint_red)));
    add_ui!(gui, UIHandle::LightGreen, TBox(Box::new(paint_green)));
    add_ui!(gui, UIHandle::LightBlue, TBox(Box::new(paint_blue)));
    add_ui!(gui, UIHandle::LightRange, TBox(Box::new(light_range)));
    add_ui!(
        gui,
        UIHandle::LightIntensity,
        TBox(Box::new(light_intensity))
    );
}

fn load_prop_text(editor_root: &TextboxBuilder, gui: &mut GUI) {
    use crate::UIType::Textbox as TBox;

    let mut prop_texture = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("texture")
        .build_u();
    prop_texture.set_visibility(false);
    let mut prop_x = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("scale x")
        .pos(UDim2::from_offset(0.0, 40.0))
        .build_u();
    prop_x.set_visibility(false);
    let mut prop_y = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("scale y")
        .pos(UDim2::from_offset(0.0, 80.0))
        .build_u();
    prop_y.set_visibility(false);
    let mut prop_rotation = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("rotation")
        .pos(UDim2::from_offset(0.0, 120.0))
        .build_u();
    prop_rotation.set_visibility(false);
    let mut prop_zindex = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("z-index")
        .pos(UDim2::from_offset(0.0, 160.0))
        .build_u();
    prop_zindex.set_visibility(false);
    let mut prop_frame = editor_root
        .clone()
        .text_color(Rgb::new(1.0, 1.0, 1.0))
        .placeholder_text("frame")
        .pos(UDim2::from_offset(0.0, 200.0))
        .build_u();
    prop_frame.set_visibility(false);

    add_ui!(gui, UIHandle::PropTexture, TBox(Box::new(prop_texture)));
    add_ui!(gui, UIHandle::PropScaleX, TBox(Box::new(prop_x)));
    add_ui!(gui, UIHandle::PropScaleY, TBox(Box::new(prop_y)));
    add_ui!(gui, UIHandle::PropRotation, TBox(Box::new(prop_rotation)));
    add_ui!(gui, UIHandle::PropZIndex, TBox(Box::new(prop_zindex)));
    add_ui!(gui, UIHandle::PropFrame, TBox(Box::new(prop_frame)));
}
