use std::rc::Rc;

use gtk::prelude::*;
use relm4::{
    ComponentParts, ComponentSender, SimpleComponent,
    factory::{DynamicIndex, FactoryVecDeque},
    gtk,
    prelude::*,
};

use crate::{
    engine::{catalog::Section, play::Task},
    gui::components::{
        task_entry::{TaskModel, TaskOutput},
        task_list::TaskListInput::RemoveTask,
    },
};

pub struct TaskListModel {
    tasks: FactoryVecDeque<TaskModel>,
    tasks_def: Rc<Vec<Section>>,
}

#[derive(Debug)]
pub enum TaskListInput {
    AddTask,
    RemoveTask(DynamicIndex),
    CollectTasks,
}

#[derive(Debug)]
pub enum TaskListOutput {
    TasksCollected(Vec<Task>),
}

#[relm4::component(pub)]
impl SimpleComponent for TaskListModel {
    type Input = TaskListInput;
    type Output = TaskListOutput;
    type Init = Rc<Vec<Section>>;

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_margin_vertical: 5,
            #[local_ref]
            tasks_box -> gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
            },
            gtk::Button {
                set_label: "Add Task",
                connect_clicked => TaskListInput::AddTask,
            },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let tasks =
            FactoryVecDeque::builder()
                .launch_default()
                .forward(sender.input_sender(), |msg| match msg {
                    TaskOutput::Remove(index) => RemoveTask(index),
                });
        let model = TaskListModel {
            tasks,
            tasks_def: init,
        };
        let tasks_box = model.tasks.widget();
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {
        let mut tasks_guard = self.tasks.guard();
        match message {
            TaskListInput::AddTask => {
                tasks_guard.push_back(self.tasks_def.clone());
            }
            TaskListInput::RemoveTask(index) => {
                tasks_guard.remove(index.current_index());
            }
            TaskListInput::CollectTasks => {
                let tasks_vec: Vec<Task> = tasks_guard
                    .iter()
                    .map(|task_model| task_model.task.clone())
                    .collect();
                sender
                    .output_sender()
                    .emit(TaskListOutput::TasksCollected(tasks_vec));
            }
        }
    }
}
