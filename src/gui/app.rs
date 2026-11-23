use gtk::prelude::*;
use relm4::{ComponentParts, ComponentSender, SimpleComponent, adw, gtk};

pub struct AppModel {}

#[derive(Debug)]
pub enum AppInput {}

#[relm4::component(pub)]
impl SimpleComponent for AppModel {
    type Input = AppInput;
    type Output = ();
    type Init = ();

    view! {
        adw::ApplicationWindow {
            set_title: Some("Prototype App"),
            set_default_size: (1000, 800),
            set_size_request: (600, 400),
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                adw::HeaderBar,
                gtk::Label {
                    set_label: "Hello World",
                    set_vexpand: true
                }
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = AppModel {};
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {}
    }
}
