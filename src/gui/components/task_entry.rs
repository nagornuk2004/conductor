use adw::prelude::*;
use relm4::{
    FactorySender, adw,
    factory::FactoryView,
    gtk,
    prelude::{DynamicIndex, FactoryComponent},
};
use std::collections::HashMap;

use crate::engine::catalog::FILE_TASKS;

pub struct TaskModel {
    name: String,
    task_type: String,
    args: HashMap<String, String>,
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug)]
pub enum TaskInput {
    SetName(String),
    SetType(String),
    SetArg(String, String),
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
        #[name(task_fields)]
        gtk::ListBox {
            set_selection_mode: gtk::SelectionMode::None,
            set_css_classes: &["boxed-list"],
            set_margin_bottom: 20,
            adw::EntryRow {
                set_title: "Name",
                connect_changed[sender] => move |row| {
                    sender.input_sender().emit(TaskInput::SetName(row.text().to_string()));
                },
            },
            #[name(type_row)]
            adw::ComboRow {
                set_title: "Type",
                set_model: Some(&gtk::StringList::new(
                    &FILE_TASKS.iter().map(|task| task.label).collect::<Vec<_>>()
                )),
                connect_selected_notify[sender] => move |row| {
                    sender.input_sender().emit(TaskInput::SetType(
                        row.selected_item()
                        .unwrap()
                        .downcast::<gtk::StringObject>()
                        .unwrap()
                        .string()
                        .to_string()
                    ));
                },
            },
        }
    }

    fn init_model(_init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        let name = String::from("");
        let task_type = String::from(FILE_TASKS[0].label);
        let args = HashMap::new();
        Self {
            name,
            task_type,
            args,
        }
    }

    fn init_widgets(
        &mut self,
        _index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &<Self::ParentWidget as FactoryView>::ReturnedWidget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();
        let task = &FILE_TASKS[0];
        let args = task.fields;
        args.iter().for_each(|arg| {
            let arg_row = &adw::EntryRow::builder().title(arg.label).build();
            let sender = sender.clone();
            arg_row.connect_changed(move |row| {
                sender.input_sender().emit(TaskInput::SetArg(
                    row.title().to_string(),
                    row.text().to_string(),
                ));
            });
            widgets.task_fields.append(arg_row);
        });
        widgets
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: FactorySender<Self>,
    ) {
        match message {
            TaskInput::SetName(name) => {
                self.name = name;
            }
            TaskInput::SetType(module) => {
                self.task_type = module;
                self.args = HashMap::new();
                while let Some(row) = widgets.task_fields.row_at_index(2) {
                    widgets.task_fields.remove(&row);
                }
                let task = FILE_TASKS
                    .iter()
                    .find(|task| task.label == self.task_type)
                    .unwrap();
                let args = task.fields;
                args.iter().for_each(|arg| {
                    let arg_row = &adw::EntryRow::builder().title(arg.label).build();
                    let sender = sender.clone();
                    arg_row.connect_changed(move |row| {
                        sender.input_sender().emit(TaskInput::SetArg(
                            arg.key.to_string(),
                            row.text().to_string(),
                        ));
                    });
                    widgets.task_fields.append(arg_row);
                });
            }
            TaskInput::SetArg(key, value) => {
                self.args.insert(key, value);
            }
        }
    }
}
