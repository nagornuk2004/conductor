use std::rc::Rc;

use adw::prelude::*;
use relm4::{
    FactorySender, adw,
    factory::FactoryView,
    gtk,
    prelude::{DynamicIndex, FactoryComponent},
};

use crate::engine::{
    catalog::{Section, TaskEntry, TaskField},
    play::Task,
};

#[derive(Clone)]
pub struct TaskModel {
    pub task: Task,
    tasks_def: Rc<Vec<Section>>,
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug)]
pub enum TaskInput {
    SetName(String),
    SetType(String),
    SetArg(String, String),
    SetBecomeRoot,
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
    type Init = Rc<Vec<Section>>;
    type CommandOutput = ();

    view! {
        #[name(task_fields)]
        gtk::ListBox {
            set_selection_mode: gtk::SelectionMode::None,
            set_css_classes: &["boxed-list"],
            set_margin_bottom: 20,
            adw::EntryRow {
                set_title: "Name",
                add_suffix = &gtk::Button {
                    set_icon_name: "user-trash-symbolic",
                    set_valign: gtk::Align::Center,
                    connect_clicked[sender, index] => move |_| {
                        sender.output(TaskOutput::Remove(index.clone())).unwrap();
                    },
                },
                connect_changed[sender] => move |row| {
                    sender.input(TaskInput::SetName(row.text().to_string()));
                },
            },
            #[name(type_row)]
            adw::ComboRow {
                set_title: "Type",
                set_model: Some(&gtk::StringList::new(
                    self.tasks_def.first().unwrap().tasks.iter().map(|task| task.label.as_str()).collect::<Vec<_>>().as_slice()
                )),
                connect_selected_notify[sender] => move |row| {
                    sender.input(TaskInput::SetType(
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

    fn init_model(init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        let tasks_def = init;
        let name = String::from("");
        let module = tasks_def.first().unwrap().tasks[0].module.clone();
        let task = Task::new(name, module);
        Self { task, tasks_def }
    }

    fn init_widgets(
        &mut self,
        index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &<Self::ParentWidget as FactoryView>::ReturnedWidget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let mut widgets = view_output!();
        let task = self.tasks_def.first().unwrap().tasks.first().unwrap();
        build_arg_rows(&task.fields, &mut widgets.task_fields, sender.clone());
        set_default_fields(task, sender);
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
                let task_entry = self
                    .tasks_def
                    .first()
                    .unwrap()
                    .tasks
                    .iter()
                    .find(|task| task.label == label)
                    .unwrap();
                let module = task_entry.module.to_string();
                self.task.set_module(module);
                while let Some(row) = widgets.task_fields.row_at_index(2) {
                    widgets.task_fields.remove(&row);
                }
                build_arg_rows(&task_entry.fields, &mut widgets.task_fields, sender.clone());
                set_default_fields(task_entry, sender);
            }
            TaskInput::SetArg(key, value) => {
                self.task.set_arg(
                    yaml_serde::Value::String(key),
                    yaml_serde::Value::String(value),
                );
            }
            TaskInput::SetBecomeRoot => {
                self.task.set_become_root();
            }
        }
    }
}

fn build_arg_rows(args: &[TaskField], widget: &mut gtk::ListBox, sender: FactorySender<TaskModel>) {
    args.iter().for_each(|arg| {
        let arg_row = &adw::EntryRow::builder().title(arg.label.clone()).build();
        let key = arg.key.clone();
        let sender = sender.clone();
        arg_row.connect_changed(move |row| {
            sender.input(TaskInput::SetArg(key.clone(), row.text().to_string()));
        });
        widget.append(arg_row);
    });
}

fn set_default_fields(task_entry: &TaskEntry, sender: FactorySender<TaskModel>) {
    task_entry
        .default_fields
        .iter()
        .enumerate()
        .for_each(|(index, field)| {
            sender.input(TaskInput::SetArg(
                field.to_string(),
                task_entry.default_values[index]
                    .as_str()
                    .unwrap()
                    .to_string(),
            ))
        });
    if task_entry.needs_root {
        sender.input(TaskInput::SetBecomeRoot);
    }
}
