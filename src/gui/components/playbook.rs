use gio::File;

use gtk::{gio, prelude::*};
use relm4::{ComponentParts, ComponentSender, RelmWidgetExt, SimpleComponent, adw, gtk};
use vte4::{self, TerminalExt, gtk::gdk::RGBA};

pub enum Playbook {
    Empty,
    #[allow(dead_code)]
    // `file` currently unused; will be once the playbook view starts handling file saving
    Loaded {
        file: File,
        text: String,
    },
}

pub struct PlaybookModel {
    playbook: Playbook,
    show_console: bool,
    console_position: i32,
}

#[derive(Debug)]
pub enum PlaybookInput {
    Load(File),
    ToggleConsole,
}

#[relm4::component(pub)]
impl SimpleComponent for PlaybookModel {
    type Input = PlaybookInput;
    type Output = ();
    type Init = Playbook;

    view! {
        gtk::Paned {
            set_orientation: gtk::Orientation::Vertical,
            #[watch]
            set_position: match model.show_console {
                true => model.console_position,
                false => i32::MAX,
            },
            set_resize_end_child: false,
            set_shrink_end_child: false,
            #[wrap(Some)]
            set_start_child = &gtk::ScrolledWindow {
                adw::Clamp {
                    set_maximum_size: 700,
                    set_margin_all: 10,
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 10,
                        gtk::Label {
                            set_label: "Playbook Content",
                            set_halign: gtk::Align::Start,
                            add_css_class: "heading",
                            set_margin_start: 10,
                        },
                        gtk::ScrolledWindow {
                            set_size_request: (600, 450),
                            add_css_class: "card",
                            gtk::TextView {
                                set_align: gtk::Align::Fill,
                                set_editable: false,
                                set_cursor_visible: false,
                                set_monospace: true,
                                set_margin_all: 8,
                                #[wrap(Some)]
                                set_buffer = &gtk::TextBuffer {
                                    #[watch]
                                    set_text: match &model.playbook {
                                        Playbook::Empty => { "" },
                                        Playbook::Loaded{text, ..} => { &text },
                                    },
                                },
                            },
                        },
                        gtk::Box {
                            set_spacing: 10,
                            set_align: gtk::Align::End,
                            gtk::Button {
                                set_label: "Run",
                                add_css_class: "suggested-action",
                            },
                        },
                    },
                },
            },
            #[wrap(Some)]
            set_end_child = &adw::ToolbarView {
                add_css_class: "flat",
                set_height_request: 30,
                add_top_bar = &adw::HeaderBar {
                    set_show_title: false,
                    set_show_end_title_buttons: false,
                    pack_start = &gtk::Button {
                        set_label: "Console",
                        #[watch]
                        add_css_class: match model.show_console {
                            true => {"raised"},
                            false => {"flat"},
                        },
                        #[watch]
                        remove_css_class: match model.show_console {
                            true => {"flat"},
                            false => {"raised"},
                        },
                        connect_clicked[sender] => move |_| {
                            sender.input(PlaybookInput::ToggleConsole);
                        },
                    },
                },
                #[wrap(Some)]
                set_content = &gtk::ScrolledWindow {
                    #[watch]
                    set_visible: model.show_console,
                    set_height_request: 300,
                    vte4::Terminal {
                        set_color_background: &RGBA::new(0.0, 0.0, 0.0, 0.0),
                        feed: b"\x1b[?25l",
                    },
                },
            },
        },
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = PlaybookModel {
            playbook: init,
            show_console: false,
            console_position: 500, // Currently never changes
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    // Change to update_with_view later
    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            PlaybookInput::Load(file) => {
                let (bytes, _) = file.load_contents(gio::Cancellable::NONE).unwrap();
                let text = String::from_utf8_lossy(&bytes).into();
                self.playbook = Playbook::Loaded { file, text };
            }
            PlaybookInput::ToggleConsole => {
                self.show_console = !self.show_console;
            }
        }
    }
}
