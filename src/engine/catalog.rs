use serde::Deserialize;
use yaml_serde::Value;

#[derive(Debug, Deserialize)]
pub struct Section {
    pub label: String,
    pub tasks: Vec<TaskEntry>,
}

#[derive(Debug, Deserialize)]
pub struct TaskEntry {
    pub id: String,
    pub label: String,
    pub module: String,
    pub fields: Vec<TaskField>,
    pub default_fields: Vec<String>,
    pub default_values: Vec<Value>,
    pub needs_root: bool,
}

#[derive(Debug, Deserialize)]
pub struct TaskField {
    pub key: String,
    pub label: String,
    pub kind: FieldKind,
    pub required: bool,
}

#[derive(Debug, Deserialize)]
pub enum FieldKind {
    String,
}
