use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use gtk::gio::prelude::*;
use gtk::glib;
use gtk::prelude::*;
use gtk::{Align, ContentFit, Orientation, gdk};

use image::RgbImage;

use crate::canvas::place_image;
use crate::imaging::load_rgb_image;
use crate::sheet::Comparison;

const CSS: &str = r#"
.comparison-row {
    background-color: rgba(128, 128, 128, 0.08);
    border-radius: 10px;
    padding: 12px;
}
.cell-title {
    font-weight: 700;
}
.cell-area.drop-hover {
    box-shadow: inset 0 0 0 3px #3584e4;
}
.cell-error {
    color: #c01c28;
}
.cell-hint {
    color: rgba(255, 255, 255, 0.88);
    font-size: 1.15em;
}
"#;

pub fn install_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(CSS);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

#[derive(Default)]
struct RowImages {
    left: Option<RgbImage>,
    right: Option<RgbImage>,
}

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
}

#[derive(Clone)]
struct RowWidgets {
    images: Rc<RefCell<RowImages>>,
    left_picture: gtk::Picture,
    delta_picture: gtk::Picture,
    right_picture: gtk::Picture,
    left_placeholder: gtk::Label,
    delta_placeholder: gtk::Label,
    right_placeholder: gtk::Label,
    left_error: gtk::Label,
    right_error: gtk::Label,
}

impl RowWidgets {
    fn set_image(&self, side: Side, image: RgbImage) {
        {
            let mut images = self.images.borrow_mut();
            match side {
                Side::Left => images.left = Some(image),
                Side::Right => images.right = Some(image),
            }
        }
        self.refresh();
    }

    fn set_error(&self, side: Side, message: &str) {
        let label = self.error_label(side);
        label.set_text(message);
        label.set_visible(true);
    }

    fn clear_error(&self, side: Side) {
        let label = self.error_label(side);
        label.set_text("");
        label.set_visible(false);
    }

    fn error_label(&self, side: Side) -> &gtk::Label {
        match side {
            Side::Left => &self.left_error,
            Side::Right => &self.right_error,
        }
    }

    fn refresh(&self) {
        let images = self.images.borrow();

        match (images.left.as_ref(), images.right.as_ref()) {
            (Some(left), Some(right)) => {
                let comparison = Comparison::new(left, right);
                let delta_display = comparison.delta_display();

                set_picture(&self.left_picture, comparison.left);
                set_picture(&self.right_picture, comparison.right);
                set_picture(&self.delta_picture, delta_display);

                self.left_placeholder.set_visible(false);
                self.right_placeholder.set_visible(false);
                self.delta_placeholder.set_visible(false);
            }
            (Some(left), None) => {
                let placed = place_image(left, left.width(), left.height());
                set_picture(&self.left_picture, placed);
                clear_picture(&self.right_picture);
                clear_picture(&self.delta_picture);

                self.left_placeholder.set_visible(false);
                self.right_placeholder.set_visible(true);
                self.delta_placeholder.set_visible(true);
            }
            (None, Some(right)) => {
                let placed = place_image(right, right.width(), right.height());
                set_picture(&self.right_picture, placed);
                clear_picture(&self.left_picture);
                clear_picture(&self.delta_picture);

                self.left_placeholder.set_visible(true);
                self.right_placeholder.set_visible(false);
                self.delta_placeholder.set_visible(true);
            }
            (None, None) => {
                clear_picture(&self.left_picture);
                clear_picture(&self.right_picture);
                clear_picture(&self.delta_picture);

                self.left_placeholder.set_visible(true);
                self.right_placeholder.set_visible(true);
                self.delta_placeholder.set_visible(true);
            }
        }
    }
}

struct CellParts {
    root: gtk::Box,
    area: gtk::Overlay,
    picture: gtk::Picture,
    placeholder: gtk::Label,
    error: gtk::Label,
}

pub fn build_row() -> gtk::Box {
    let row = gtk::Box::new(Orientation::Horizontal, 12);
    row.add_css_class("comparison-row");
    row.set_homogeneous(true);

    let CellParts {
        root: left_root,
        area: left_area,
        picture: left_picture,
        placeholder: left_placeholder,
        error: left_error,
    } = build_cell("Left");
    let CellParts {
        root: delta_root,
        area: _delta_area,
        picture: delta_picture,
        placeholder: delta_placeholder,
        error: _delta_error,
    } = build_cell("Delta");
    let CellParts {
        root: right_root,
        area: right_area,
        picture: right_picture,
        placeholder: right_placeholder,
        error: right_error,
    } = build_cell("Right");

    left_placeholder.set_text("Drop an image here");
    right_placeholder.set_text("Drop an image here");
    delta_placeholder.set_text("Waiting for both images");

    let row_widgets = RowWidgets {
        images: Rc::new(RefCell::new(RowImages::default())),
        left_picture,
        delta_picture,
        right_picture,
        left_placeholder,
        delta_placeholder,
        right_placeholder,
        left_error,
        right_error,
    };

    attach_drop_target(&left_area, &row_widgets, Side::Left);
    attach_drop_target(&right_area, &row_widgets, Side::Right);

    row.append(&left_root);
    row.append(&delta_root);
    row.append(&right_root);

    row_widgets.refresh();
    row
}

fn build_cell(title: &str) -> CellParts {
    let root = gtk::Box::new(Orientation::Vertical, 6);
    root.set_hexpand(true);

    let title_label = gtk::Label::new(Some(title));
    title_label.set_halign(Align::Start);
    title_label.add_css_class("cell-title");
    root.append(&title_label);

    let area = gtk::Overlay::new();
    area.add_css_class("cell-area");
    area.set_hexpand(true);
    area.set_vexpand(true);

    // The checkerboard sits behind the picture so that transparent pixels in
    // placed originals and in the delta are visibly transparent.
    let checkerboard = gtk::DrawingArea::new();
    checkerboard.set_hexpand(true);
    checkerboard.set_vexpand(true);
    checkerboard.set_size_request(-1, 260);
    checkerboard.set_can_target(false);
    checkerboard.set_draw_func(|_area, cr, width, height| {
        draw_checkerboard(cr, width, height);
    });
    area.set_child(Some(&checkerboard));

    let picture = gtk::Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(ContentFit::Contain);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    picture.set_halign(Align::Fill);
    picture.set_valign(Align::Fill);
    picture.set_can_target(false);
    area.add_overlay(&picture);

    let placeholder = gtk::Label::new(None);
    placeholder.set_halign(Align::Center);
    placeholder.set_valign(Align::Center);
    placeholder.set_justify(gtk::Justification::Center);
    placeholder.set_wrap(true);
    placeholder.set_can_target(false);
    placeholder.add_css_class("cell-hint");
    area.add_overlay(&placeholder);

    root.append(&area);

    let error = gtk::Label::new(None);
    error.set_halign(Align::Start);
    error.set_wrap(true);
    error.set_visible(false);
    error.add_css_class("cell-error");
    root.append(&error);

    CellParts {
        root,
        area,
        picture,
        placeholder,
        error,
    }
}

fn draw_checkerboard(cr: &gtk::cairo::Context, width: i32, height: i32) {
    const SQUARE: i32 = 12;

    let _ = cr.set_source_rgb(0.16, 0.17, 0.19);
    let _ = cr.paint();

    let _ = cr.set_source_rgb(0.23, 0.24, 0.27);
    let mut y = 0;
    while y < height {
        let mut x = 0;
        while x < width {
            if ((x / SQUARE) + (y / SQUARE)) % 2 == 1 {
                cr.rectangle(x as f64, y as f64, SQUARE as f64, SQUARE as f64);
                let _ = cr.fill();
            }
            x += SQUARE;
        }
        y += SQUARE;
    }
}

fn attach_drop_target(area: &gtk::Overlay, row: &RowWidgets, side: Side) {
    let target = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    target.connect_accept(|_, _| true);

    {
        let area = area.clone();
        target.connect_enter(move |_, _x, _y| {
            area.add_css_class("drop-hover");
            gdk::DragAction::COPY
        });
    }

    {
        let area = area.clone();
        target.connect_leave(move |_| {
            area.remove_css_class("drop-hover");
        });
    }

    {
        let area = area.clone();
        let row = row.clone();
        target.connect_drop(move |_, value, _x, _y| {
            area.remove_css_class("drop-hover");
            handle_drop(&row, side, value)
        });
    }

    area.add_controller(target);
}

fn handle_drop(row: &RowWidgets, side: Side, value: &glib::Value) -> bool {
    let file_list = match value.get::<gdk::FileList>() {
        Ok(file_list) => file_list,
        Err(_) => {
            row.set_error(side, "Unsupported drop data.");
            return false;
        }
    };

    let files = file_list.files();
    let Some(file) = files.first() else {
        row.set_error(side, "The drop did not contain a file.");
        return false;
    };

    let Some(path) = file.path() else {
        row.set_error(side, "Only local image files can be dropped here.");
        return false;
    };

    load_path_into(row, side, &path);
    true
}

fn load_path_into(row: &RowWidgets, side: Side, path: &Path) -> bool {
    match load_rgb_image(path) {
        Ok(image) => {
            row.clear_error(side);
            row.set_image(side, image);
            true
        }
        Err(error) => {
            row.set_error(side, &format!("Could not load {}: {error}", path.display()));
            false
        }
    }
}

fn set_picture(picture: &gtk::Picture, image: image::RgbaImage) {
    let texture = texture_from_rgba(image);
    picture.set_paintable(Some(&texture));
}

fn clear_picture(picture: &gtk::Picture) {
    picture.set_paintable(None::<&gdk::Texture>);
}

fn texture_from_rgba(image: image::RgbaImage) -> gdk::MemoryTexture {
    let (width, height) = image.dimensions();
    let stride = width as usize * 4;
    let bytes = glib::Bytes::from_owned(image.into_raw());

    gdk::MemoryTexture::new(
        width as i32,
        height as i32,
        gdk::MemoryFormat::R8g8b8a8,
        &bytes,
        stride,
    )
}
