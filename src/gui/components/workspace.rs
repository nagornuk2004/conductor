use std::{fs, rc::Rc};

use adw::prelude::*;
use gio::File;
use gtk::gio;
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, RelmWidgetExt,
    adw, gtk,
};
use vte4::{
    self, TerminalExt, TerminalExtManual,
    gtk::{gdk::RGBA, glib::SpawnFlags},
};

use crate::{
    engine::{
        catalog::Section,
        play::{Play, Task},
    },
    gui::components::task_list::{TaskListInput, TaskListModel, TaskListOutput},
};

const SNAP_HEIGHT: i32 = 50;

#[derive(PartialEq)]
pub enum Playbook {
    Empty,
    Loaded { file: File, text: String },
}

pub struct WorkspaceModel {
    play: Play,
    playbook: Playbook,
    task_lists: Vec<Controller<TaskListModel>>,
    tasks_collections_due: usize,
    show_console: bool,
    console_position: i32,
}

#[derive(Debug)]
pub enum WorkspaceInput {
    Create,
    Load(File),
    ToggleConsole,
    SetConsoleVisibility(bool),
    SetCurrentView(usize),
    CollectTasks,
    TasksCollected(Vec<Task>),
    Run,
}

#[relm4::component(pub)]
impl Component for WorkspaceModel {
    type Input = WorkspaceInput;
    type Output = ();
    type Init = (Playbook, Rc<Vec<Section>>);
    type CommandOutput = ();

    view! {
        adw::ToolbarView {
            set_top_bar_style: adw::ToolbarStyle::Raised,
            add_top_bar = &adw::HeaderBar,
            #[wrap(Some)]
            set_content = &adw::OverlaySplitView {
                #[wrap(Some)]
                set_sidebar = &adw::NavigationPage {
                    set_title: "Workspace",
                    adw::ToolbarView {
                        #[name(sidebar_list)]
                        gtk::ListBox {
                            set_css_classes: &["navigation-sidebar"],
                            connect_row_selected[sender] => move |_, selected_row| {
                                let Some(row) = selected_row else {
                                    return; // Without this, it panics on shutdown (when clearing row)
                                };
                                sender.input(WorkspaceInput::SetCurrentView(row.index() as usize));
                            },
                        },
                    },
                },
                #[wrap(Some)]
                #[name(paned)]
                set_content = &gtk::Paned {
                    set_orientation: gtk::Orientation::Vertical,
                    // Any value works here that is bigger than 0
                    set_position: root.size(gtk::Orientation::Vertical) - 1,
                    set_resize_end_child: false,
                    #[wrap(Some)]
                    set_start_child = &gtk::ScrolledWindow {
                        adw::Clamp {
                            set_maximum_size: 700,
                            set_margin_all: 10,
                            #[name(tasks_widget)]
                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_spacing: 10,
                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_spacing: 10,
                                    #[watch]
                                    set_visible: match model.playbook {
                                        Playbook::Empty => false,
                                        Playbook::Loaded{..} => true,
                                    },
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
                                },
                                gtk::Box {
                                    set_spacing: 10,
                                    set_align: gtk::Align::End,
                                    gtk::Button {
                                        set_label: "Run",
                                        add_css_class: "suggested-action",
                                        connect_clicked[sender] => move |_| {
                                            // Emit a signal to each task list to send its tasks up the
                                            // component tree. Run the playbook once all task lists were
                                            // added to the play's task list.
                                            sender.input(WorkspaceInput::CollectTasks);
                                        },
                                    },
                                },
                            },
                        },
                    },
                    // Handle the signal synchronously here instead of in update_with_view() to prevent the
                    // console from flickering while the drag position is within the "snap" range
                    connect_position_notify[sender, console_bar] => move |paned| {
                        let paned_height = paned.height();
                        let bar_height = console_bar.height();
                        // Prevent toolbar from being hidden on paned initialisation
                        if paned_height <= 0 || bar_height <= 0 {
                            return;
                        }
                        let paned_position = paned.position();
                        let collapse = (paned_position + bar_height) > (paned_height - SNAP_HEIGHT);
                        if collapse {
                            paned.set_position(paned.max_position() - bar_height);
                        }
                        sender.input(WorkspaceInput::SetConsoleVisibility(!collapse));
                    },
                    #[wrap(Some)]
                    set_end_child = &adw::ToolbarView {
                        add_css_class: "flat",
                        set_height_request: 30,
                        #[name(console_bar)]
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
                                    sender.input(WorkspaceInput::ToggleConsole);
                                },
                            },
                        },
                        #[wrap(Some)]
                        set_content = &gtk::ScrolledWindow {
                            #[watch]
                            set_visible: model.show_console,
                            set_height_request: 300,
                            #[name(console)]
                            vte4::Terminal {
                                set_color_background: &RGBA::new(0.0, 0.0, 0.0, 0.0),
                                feed: b"\x1b[?25l",
                            },
                        },
                    },
                },
            }
        }

    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let task_lists: Vec<Controller<TaskListModel>> = init
            .1
            .iter()
            .map(|_| {
                TaskListModel::builder().launch(init.1.clone()).forward(
                    sender.clone().input_sender(),
                    |msg| match msg {
                        TaskListOutput::TasksCollected(tasks) => {
                            WorkspaceInput::TasksCollected(tasks)
                        }
                    },
                )
            })
            .collect();
        let play = Play::new();
        let model = WorkspaceModel {
            play,
            playbook: init.0,
            task_lists,
            tasks_collections_due: 0,
            show_console: false,
            console_position: 500,
        };
        let widgets = view_output!();
        widgets
            .tasks_widget
            .prepend(&model.task_lists[0].widget().clone());
        init.1.iter().for_each(|section| {
            let item = adw::ActionRow::builder().title(&section.label).build();
            widgets.sidebar_list.append(&item);
        });
        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            WorkspaceInput::Create => {
                self.playbook = Playbook::Empty;
            }
            WorkspaceInput::Load(file) => {
                let (bytes, _) = file.load_contents(gio::Cancellable::NONE).unwrap();
                let text = String::from_utf8_lossy(&bytes).into();
                self.playbook = Playbook::Loaded { file, text };
            }
            // Do not update show_console in the model from here;
            // the signal closure in view! does that
            WorkspaceInput::ToggleConsole => {
                if !self.show_console {
                    widgets.paned.set_position(self.console_position);
                } else {
                    self.console_position = widgets.paned.position();
                    widgets
                        .paned
                        .set_position(root.size(gtk::Orientation::Vertical) - 1);
                }
            }
            WorkspaceInput::SetConsoleVisibility(is_visible) => {
                self.show_console = is_visible;
            }
            WorkspaceInput::SetCurrentView(index) => {
                widgets
                    .tasks_widget
                    .remove(&widgets.tasks_widget.first_child().unwrap());
                widgets
                    .tasks_widget
                    .prepend(self.task_lists[index].widget());
            }
            WorkspaceInput::CollectTasks => {
                self.play.tasks = Vec::new();
                self.tasks_collections_due = self.task_lists.len();
                self.task_lists.iter().for_each(|task_list| {
                    task_list.emit(TaskListInput::CollectTasks);
                });
            }
            WorkspaceInput::TasksCollected(mut tasks) => {
                self.play.tasks.append(&mut tasks);
                self.tasks_collections_due -= 1;
                if self.tasks_collections_due == 0 {
                    sender.input(WorkspaceInput::Run);
                }
            }
            WorkspaceInput::Run => {
                if !self.show_console {
                    sender.input(WorkspaceInput::ToggleConsole);
                }
                widgets.console.reset(true, true);
                widgets.console.feed(b"\x1b[?25l");
                if let Playbook::Loaded { file, .. } = &self.playbook {
                    let Some(loaded_playbook_path) = file.path() else {
                        panic!("Expected valid path")
                    };
                    let loaded_playbook_path = loaded_playbook_path.to_string_lossy().to_string();
                    widgets.console.spawn_async(
                        vte4::PtyFlags::DEFAULT,
                        Some(&std::env::var("HOME").unwrap()),
                        &["ansible-playbook", &loaded_playbook_path],
                        &[],
                        SpawnFlags::DEFAULT,
                        || {},
                        600,
                        gio::Cancellable::NONE,
                        |_| {},
                    );
                }
                if !self.play.tasks.is_empty() {
                    let temp_playbook_path = format!("/tmp/conductor-{}.yaml", "temp"); // TODO: Timestamp
                    let yaml =
                        "---\n".to_string() + &yaml_serde::to_string(&vec![&self.play]).unwrap();
                    fs::write(&temp_playbook_path, yaml).unwrap();
                    widgets.console.spawn_async(
                        vte4::PtyFlags::DEFAULT,
                        Some(&std::env::var("HOME").unwrap()),
                        &["ansible-playbook", &temp_playbook_path],
                        &[],
                        SpawnFlags::DEFAULT,
                        || {},
                        600,
                        gio::Cancellable::NONE,
                        |_| {},
                    );
                }
            }
        }
        self.update_view(widgets, sender);
    }
}
