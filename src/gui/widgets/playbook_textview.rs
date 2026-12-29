use gtk::prelude::*;
use relm4::{RelmWidgetExt, gtk};

pub fn playbook_textview(text: &str) -> impl IsA<gtk::Widget> {
    let label = gtk::Label::builder()
        .label("Playbook Content")
        .halign(gtk::Align::Start)
        .build();
    label.add_css_class("heading");
    label.set_margin_start(10);

    let text_buffer = gtk::TextBuffer::builder().text(text).build();

    let text_view = gtk::TextView::builder()
        .buffer(&text_buffer)
        .halign(gtk::Align::Fill)
        .editable(false)
        .cursor_visible(false)
        .monospace(true)
        .build();
    text_view.set_margin_all(8);

    let scrolled_window = gtk::ScrolledWindow::builder().build();
    scrolled_window.set_size_request(600, 450);
    scrolled_window.add_css_class("card");
    scrolled_window.set_child(Some(&text_view));

    scrolled_window.upcast::<gtk::Widget>()
}
