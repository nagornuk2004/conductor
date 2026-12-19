use crate::engine::play::{Play, Task};
use std::fs;
use yaml_serde::{Mapping, Value};

#[test]
fn basic_play() {
    let play = Play {
        name: Some(String::from("Empty play")),
        hosts: String::from("localhost"),
        tasks: vec![],
        rest: Mapping::new(),
    };
    let yaml_actual = yaml_serde::to_string(&play).unwrap();
    let yaml_expected = "\
        name: Empty play\n\
        hosts: localhost\n\
        tasks: []\n\
        ";
    assert_eq!(yaml_actual, yaml_expected);
}

#[test]
fn one_task() {
    let mut module_args = Mapping::new();
    module_args.insert("path".into(), "~/.bashrc".into());
    module_args.insert("line".into(), "alias c=\"clear\"".into());
    module_args.insert("create".into(), true.into());
    let mut task_args = Mapping::new();
    task_args.insert(
        "ansible.builtin.lineinfile".into(),
        Value::Mapping(module_args),
    );
    let task = Task {
        name: Some(String::from("Ensure clear alias exists in ~/.bashrc")),
        rest: task_args,
    };
    let play = Play {
        name: Some(String::from("One line edit playbook")),
        hosts: String::from("localhost"),
        tasks: vec![task],
        rest: Mapping::new(),
    };
    let yaml_actual = yaml_serde::to_string(&play).unwrap();
    let yaml_expected = r#"name: One line edit playbook
hosts: localhost
tasks:
- name: Ensure clear alias exists in ~/.bashrc
  ansible.builtin.lineinfile:
    path: ~/.bashrc
    line: alias c="clear"
    create: true
"#;
    assert_eq!(yaml_actual, yaml_expected);
}

#[test]
fn read_one_line_edit_playbook() {
    let manifest = fs::read_to_string("samples/one-line-edit.yaml")
        .expect("Should have been able to read the playbook");
    let playbook: Vec<Play> = yaml_serde::from_str(&manifest)
        .expect("Should have been able to parse the manifest string");
    let play = &playbook[0];
    assert_eq!(play.name.as_deref(), Some("One line edit playbook"));
    assert_eq!(play.hosts, "localhost");
    assert_eq!(
        play.tasks[0].rest["ansible.builtin.lineinfile"]["line"],
        "alias c=\"clear\""
    );
}
