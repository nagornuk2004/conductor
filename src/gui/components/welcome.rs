use gio::File;
use gtk::{gio, prelude::*};
use relm4::{ComponentParts, ComponentSender, SimpleComponent, adw, gtk};

pub struct WelcomeModel {
    window: adw::ApplicationWindow,
}

#[derive(Debug)]
pub enum WelcomeInput {
    OpenPicker,
}

#[derive(Debug)]
pub enum WelcomeOutput {
    LoadManifest(File),
}

#[relm4::component(pub)]
impl SimpleComponent for WelcomeModel {
    type Input = WelcomeInput;
    type Output = WelcomeOutput;
    type Init = adw::ApplicationWindow;

    view! {
        #[root]
        adw::StatusPage {
            set_title: "Load and apply a playbook",
            set_description: Some("Browse with the file picker to select the playbook"),
            gtk::Button {
                set_label: "Open Files...",
                set_halign: gtk::Align::Center,
                set_css_classes: &["suggested-action", "pill"],
                connect_clicked[sender] => move |_| {sender.input(WelcomeInput::OpenPicker)},
            },
        },
    }

    fn init(
        window: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = WelcomeModel { window };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {
        match message {
            WelcomeInput::OpenPicker => {
                let file_dialog = gtk::FileDialog::builder().modal(true).build();
                file_dialog.open(
                    Some(&self.window),
                    gio::Cancellable::NONE,
                    move |file_result| {
                        if let Ok(file) = file_result {
                            sender.output(WelcomeOutput::LoadManifest(file)).unwrap();
                        }
                    },
                );
            }
        }
    }
}
