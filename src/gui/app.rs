use gio::File;
use gtk::{gio, prelude::*};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, SimpleComponent,
    adw, gtk,
};

use crate::gui::components::welcome::{WelcomeModel, WelcomeOutput};

pub struct AppModel {
    welcome: Controller<WelcomeModel>,
}

#[derive(Debug)]
pub enum AppInput {
    LoadManifest(File),
}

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
                set_content: Some(model.welcome.widget()),
            },
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let welcome = WelcomeModel::builder().launch(root.clone()).forward(
            &sender.input_sender().clone(),
            |msg| match msg {
                WelcomeOutput::LoadManifest(file_path) => AppInput::LoadManifest(file_path),
            },
        );
        let model = AppModel { welcome };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            AppInput::LoadManifest(file_path) => {
                println!(
                    "{}",
                    String::from_utf8_lossy(
                        &file_path.load_contents(gio::Cancellable::NONE).unwrap().0
                    )
                );
            }
        }
    }
}
