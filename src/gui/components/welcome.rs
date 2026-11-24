use std::path::PathBuf;

use gtk::prelude::*;
use relm4::{ComponentParts, ComponentSender, SimpleComponent, adw, gtk};

pub struct WelcomeModel {}

#[derive(Debug)]
pub enum WelcomeInput {
    OpenPicker,
}

#[derive(Debug)]
pub enum WelcomeOutput {
    LoadManifest(PathBuf),
}

#[relm4::component(pub)]
impl SimpleComponent for WelcomeModel {
    type Input = WelcomeInput;
    type Output = WelcomeOutput;
    type Init = ();

    view! {
        #[root]
        adw::StatusPage {
            set_title: "Load and apply a playbook",
            set_description: Some("Browse with the file picker to select the playbook"),
            gtk::Button {
                set_label: "Open Files...",
                set_halign: gtk::Align::Center,
                set_css_classes: &["suggested-action", "pill"],
            },
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = WelcomeModel {};
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {
        match message {
            WelcomeInput::OpenPicker => sender
                .output_sender()
                .emit(WelcomeOutput::LoadManifest(PathBuf::new())),
        }
    }
}
