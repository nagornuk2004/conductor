pub struct Section {
    pub label: &'static str,
    pub tasks: &'static [TaskEntry]
}

pub struct TaskEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub module: &'static str,
    pub fields: &'static [&'static TaskField],
    pub default_fields: &'static [&'static str],
    pub default_values: &'static [&'static str],
    pub needs_root: bool, // become: true
}

pub struct TaskField {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: FieldKind,
    pub required: bool,
}

pub enum FieldKind {
    String,
    Integer,
    Bool,
    Choice(&'static [&'static str])
}