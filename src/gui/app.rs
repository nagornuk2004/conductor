use std::rc::Rc;

use gio::File;
use gtk::{gio, prelude::*};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, SimpleComponent,
    adw, gtk,
};

use crate::{
    engine::catalog::Section,
    gui::components::{
        welcome::{WelcomeModel, WelcomeOutput},
        workspace::{Playbook, WorkspaceInput, WorkspaceModel},
    },
};

pub enum View {
    Welcome,
    Workspace,
}

pub struct AppModel {
    welcome: Controller<WelcomeModel>,
    workspace: Controller<WorkspaceModel>,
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
    type Init = Rc<Vec<Section>>;

    view! {
        adw::ApplicationWindow {
            set_title: Some("Conductor"),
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
                    View::Workspace => {
                        Some(model.workspace.widget().upcast_ref::<gtk::Widget>())
                    }
                }
            },
        },
    }

    fn init(
        init: Self::Init,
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
        let workspace = WorkspaceModel::builder()
            .launch((Playbook::Empty, init.clone()))
            .detach();
        let view = View::Welcome;
        let model = AppModel {
            welcome,
            workspace,
            view,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            AppInput::LoadManifest(file) => {
                self.workspace.emit(WorkspaceInput::Load(file));
                self.view = View::Workspace;
            }
            AppInput::CreateNew => {
                self.workspace.emit(WorkspaceInput::Create);
                self.view = View::Workspace;
            }
        }
    }
}
