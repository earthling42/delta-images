mod canvas;
mod imaging;
mod ops;
mod sheet;
mod ui;

use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, HeaderBar};

const APP_ID: &str = "com.example.DeltaImages";

fn main() -> gtk::glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
    ui::install_css();

    let window = ApplicationWindow::builder()
        .application(app)
        .title("deltaImages")
        .default_width(1200)
        .default_height(760)
        .build();

    let header = HeaderBar::new();
    let title = gtk::Label::new(Some("deltaImages"));
    title.add_css_class("title");
    header.set_title_widget(Some(&title));

    let add_button = gtk::Button::with_label("Add row");
    add_button.set_tooltip_text(Some("Add another Left / Delta / Right comparison row"));
    header.pack_end(&add_button);
    window.set_titlebar(Some(&header));

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);

    let intro = gtk::Label::new(Some(
        "Drag images from the file system onto the Left or Right boxes. \
         Delta shows Left − Right: mid-grey = equal, brighter = Left higher, \
         darker = Right higher.",
    ));
    intro.set_wrap(true);
    intro.set_justify(gtk::Justification::Center);
    intro.set_margin_top(12);
    intro.set_margin_start(16);
    intro.set_margin_end(16);
    intro.add_css_class("dim-label");
    root.append(&intro);

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .vexpand(true)
        .hexpand(true)
        .build();

    let rows = gtk::Box::new(gtk::Orientation::Vertical, 16);
    rows.set_margin_top(12);
    rows.set_margin_bottom(16);
    rows.set_margin_start(16);
    rows.set_margin_end(16);
    rows.append(&ui::build_row());

    scroller.set_child(Some(&rows));
    root.append(&scroller);
    window.set_child(Some(&root));

    {
        let rows = rows.clone();
        add_button.connect_clicked(move |_| {
            rows.append(&ui::build_row());
        });
    }

    window.present();
}
