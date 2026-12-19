use gio::File;
use gtk::{gio, prelude::*};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, SimpleComponent,
    adw, gtk,
};

use crate::gui::components::{
    playbook::{Playbook, PlaybookInput, PlaybookModel},
    welcome::{WelcomeModel, WelcomeOutput},
};

pub enum View {
    Welcome,
    Playbook,
}

pub struct AppModel {
    welcome: Controller<WelcomeModel>,
    playbook: Controller<PlaybookModel>,
    view: View,
}

#[derive(Debug)]
pub enum AppInput {
    LoadManifest(File),
    CreateNew,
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
                #[watch]
                set_content: match model.view {
                    // match statement requires the same return type in all arms
                    View::Welcome => {
                        Some(model.welcome.widget().upcast_ref::<gtk::Widget>())
                    },
                    View::Playbook => {
                        Some(model.playbook.widget().upcast_ref::<gtk::Widget>())
                    }
                }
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
                WelcomeOutput::LoadManifest(file) => AppInput::LoadManifest(file),
                WelcomeOutput::CreateNew => AppInput::CreateNew,
            },
        );
        let playbook = PlaybookModel::builder().launch(Playbook::Empty).detach();
        let view = View::Welcome;
        let model = AppModel {
            welcome,
            playbook,
            view,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            AppInput::LoadManifest(file) => {
                self.playbook.emit(PlaybookInput::Load(file));
                self.view = View::Playbook;
            }
            AppInput::CreateNew => {
                self.playbook.emit(PlaybookInput::Create);
                self.view = View::Playbook;
            }
        }
    }
}
