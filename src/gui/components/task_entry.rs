use adw::prelude::*;
use relm4::{
    FactorySender, adw,
    factory::FactoryView,
    gtk,
    prelude::{DynamicIndex, FactoryComponent},
};

use crate::engine::{catalog::FILE_TASKS, play::Task};

pub struct TaskModel {
    task: Task,
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug)]
pub enum TaskInput {
    SetName(String),
    SetType(String),
    SetArgs(String, String),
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
        let module = String::from(FILE_TASKS[0].module);
        let task = Task::new(name, module);
        println!("{:?}", task);
        Self { task }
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
                sender.input_sender().emit(TaskInput::SetArgs(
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
                if name.is_empty() {
                    self.task.name = None
                } else {
                    self.task.name = Some(name)
                }
            }
            TaskInput::SetType(label) => {
                // TODO: Make lookup more efficient
                let task_entry = FILE_TASKS.iter().find(|task| task.label == label).unwrap();
                let module = task_entry.module.to_string();
                self.task.set_module(module);
                while let Some(row) = widgets.task_fields.row_at_index(2) {
                    widgets.task_fields.remove(&row);
                }
                let args = task_entry.fields;
                args.iter().for_each(|arg| {
                    let arg_row = &adw::EntryRow::builder().title(arg.label).build();
                    let sender = sender.clone();
                    arg_row.connect_changed(move |row| {
                        sender.input_sender().emit(TaskInput::SetArgs(
                            arg.key.to_string(),
                            row.text().to_string(),
                        ));
                    });
                    widgets.task_fields.append(arg_row);
                });
            }
            TaskInput::SetArgs(key, value) => {
                self.task.set_arg(
                    yaml_serde::Value::String(key),
                    yaml_serde::Value::String(value),
                );
            }
        }
        println!("{:?}", self.task);
    }
}
