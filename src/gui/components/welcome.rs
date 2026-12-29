use gio::File;
use gtk::{gio, prelude::*};
use relm4::{ComponentParts, ComponentSender, RelmWidgetExt, SimpleComponent, adw, gtk};

pub struct WelcomeModel {
    window: adw::ApplicationWindow,
}

#[derive(Debug)]
pub enum WelcomeInput {
    OpenPicker,
    CreateNew,
}

#[derive(Debug)]
pub enum WelcomeOutput {
    LoadManifest(File),
    CreateNew,
}

#[relm4::component(pub)]
impl SimpleComponent for WelcomeModel {
    type Input = WelcomeInput;
    type Output = WelcomeOutput;
    type Init = adw::ApplicationWindow;

    view! {
        #[root]
        adw::ToolbarView {
            add_top_bar = &adw::HeaderBar,
            #[wrap(Some)]
            set_content = &adw::StatusPage {
                set_title: "Load and apply a playbook",
                set_description: Some("Browse with the file picker to select the playbook"),
                gtk::Box {
                    set_halign: gtk::Align::Center,
                    gtk::Button {
                        set_margin_horizontal: 10,
                        set_label: "Create New...",
                        set_css_classes: &["suggested-action", "pill"],
                        connect_clicked[sender] => move |_| {sender.input(WelcomeInput::CreateNew)},
                    },
                    gtk::Button {
                        set_margin_horizontal: 10,
                        set_label: "Open Files...",
                        set_css_classes: &["pill"],
                        connect_clicked[sender] => move |_| {sender.input(WelcomeInput::OpenPicker)},
                    },
                },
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
            WelcomeInput::CreateNew => sender.output(WelcomeOutput::CreateNew).unwrap(),
        }
    }
}
