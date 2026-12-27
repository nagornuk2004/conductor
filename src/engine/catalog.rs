// TODO: Move contents here to a dedicated RON file later.

use crate::engine::catalog_def::{FieldKind, Section, TaskEntry, TaskField};

pub static FILE_TASKS: &[TaskEntry] = &[
    TaskEntry {
        id: "add-line",
        label: "Add line",
        module: "ansible.builtin.lineinfile",
        fields: &[
            &TaskField {
                key: "line",
                kind: FieldKind::String,
                label: "Line to add",
                required: true,
            },
            &TaskField {
                key: "path",
                kind: FieldKind::String,
                label: "File path",
                required: true,
            },
        ],
        default_fields: &["create"],
        default_values: &["true"],
        needs_root: false,
    },
    TaskEntry {
        id: "remove-line",
        label: "Remove line",
        module: "ansible.builtin.lineinfile",
        fields: &[
            &TaskField {
                key: "regexp",
                kind: FieldKind::String,
                label: "Regex to match",
                required: true,
            },
            &TaskField {
                key: "path",
                kind: FieldKind::String,
                label: "File path",
                required: true,
            },
        ],
        default_fields: &["state"],
        default_values: &["absent"],
        needs_root: false,
    },
];

pub static SECTIONS: &[Section] = &[Section {
    label: "File Editing",
    tasks: FILE_TASKS,
}];
