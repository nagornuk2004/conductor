use gtk::prelude::*;
use relm4::{
    ComponentParts, ComponentSender, SimpleComponent,
    factory::{DynamicIndex, FactoryVecDeque},
    gtk,
    prelude::*,
};

use crate::gui::components::{
    task_entry::{TaskModel, TaskOutput},
    task_list::TaskListInput::RemoveTask,
};

pub struct TaskListModel {
    tasks: FactoryVecDeque<TaskModel>,
}

#[derive(Debug)]
pub enum TaskListInput {
    AddTask,
    RemoveTask(DynamicIndex),
}

#[relm4::component(pub)]
impl SimpleComponent for TaskListModel {
    type Input = TaskListInput;
    type Output = ();
    type Init = ();

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 20,
            set_margin_vertical: 5,
            #[local_ref]
            tasks_box -> gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 20,
            },
            gtk::Button {
                set_label: "Add Task",
                connect_clicked => TaskListInput::AddTask,
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let tasks =
            FactoryVecDeque::builder()
                .launch_default()
                .forward(sender.input_sender(), |msg| match msg {
                    TaskOutput::Remove(index) => RemoveTask(index),
                });
        let model = TaskListModel { tasks };
        let tasks_box = model.tasks.widget();
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        let mut tasks_guard = self.tasks.guard();
        match message {
            TaskListInput::AddTask => {
                tasks_guard.push_back(());
            }
            TaskListInput::RemoveTask(index) => {
                tasks_guard.remove(index.current_index());
            }
        }
    }
}
