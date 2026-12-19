use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Play {
    pub name: Option<String>,
    pub hosts: String,
    pub tasks: Vec<Task>,
    #[serde(flatten)]
    pub rest: yaml_serde::Mapping,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Task {
    pub name: Option<String>,
    #[serde(flatten)]
    pub rest: yaml_serde::Mapping,
}
