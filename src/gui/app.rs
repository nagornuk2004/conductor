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
            adw::ToolbarView {
                add_top_bar = &adw::HeaderBar,
                #[wrap(Some)]
                set_content = &adw::StatusPage {
                    set_valign: gtk::Align::Center,
                    set_vexpand: true,
                    set_title: "Load and apply a playbook",
                    set_description: Some("Browse with the file picker to select the playbook"),
                    gtk::Button {
                        set_label: "Open Files...",
                        set_halign: gtk::Align::Center,
                        set_css_classes: &["suggested-action", "pill"],
                    },
                },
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
