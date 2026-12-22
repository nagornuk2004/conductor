use adw::prelude::*;
use relm4::{
    FactorySender, adw,
    factory::FactoryView,
    gtk,
    prelude::{DynamicIndex, FactoryComponent},
};
use std::collections::HashMap;

pub struct TaskModel {
    name: String,
    module: String,
    args: HashMap<String, String>,
}

#[derive(Debug)]
pub enum TaskInput {
    SetName(String),
    SetModule(String),
}

#[derive(Debug)]
pub enum TaskOutput {
    Remove(DynamicIndex),
}

#[relm4::factory(pub)]
impl FactoryComponent for TaskModel {
    type ParentWidget = gtk::Box;
    type Input = TaskInput;
    type Output = TaskOutput;
    type Init = ();
    type CommandOutput = ();

    view! {
        gtk::ListBox {
            set_selection_mode: gtk::SelectionMode::None,
            set_css_classes: &["boxed-list"],
            adw::EntryRow {
                set_title: "Name",
                connect_changed[sender] => move |row| {
                    sender.input_sender().emit(TaskInput::SetName(row.text().to_string()));
                },
            },
            adw::EntryRow {
                set_title: "Module",
                connect_changed[sender] => move |row| {
                    sender.input_sender().emit(TaskInput::SetModule(row.text().to_string()));
                },
            },
        }
    }

    fn init_model(_init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        let name = String::from("");
        let module = String::from("");
        let args = HashMap::new();
        Self { name, module, args }
    }

    fn init_widgets(
        &mut self,
        _index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &<Self::ParentWidget as FactoryView>::ReturnedWidget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();
        widgets
    }

    fn update(&mut self, message: Self::Input, _sender: FactorySender<Self>) {
        match message {
            TaskInput::SetName(name) => {
                self.name = name;
            }
            TaskInput::SetModule(module) => {
                self.module = module;
            }
        }
    }
}
