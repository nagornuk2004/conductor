use serde::{Deserialize, Serialize};
use yaml_serde::{Mapping, Value};

#[derive(Debug, Deserialize, Serialize)]
pub struct Play {
    pub name: Option<String>,
    pub hosts: String,
    pub tasks: Vec<Task>,
    #[serde(flatten)]
    pub rest: Mapping,
}

impl Play {
    pub fn new() -> Self {
        let name = Some("My Play".to_string());
        let hosts = "localhost".to_string();
        let tasks = Vec::new();
        let rest = Mapping::new();
        Play {
            name,
            hosts,
            tasks,
            rest,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Task {
    pub name: Option<String>,
    #[serde(flatten)]
    pub rest: Mapping,
}

impl Task {
    pub fn new(name: impl AsRef<str>, module: impl AsRef<str>) -> Self {
        let name = name.as_ref();
        let name = match name {
            "" => None,
            _ => Some(name.to_string()),
        };
        let mut rest = Mapping::new();
        rest.insert(
            Value::String(module.as_ref().to_string()),
            Value::Mapping(Mapping::new()),
        );
        Task { name, rest }
    }

    pub fn get_module(&self) -> &str {
        self.rest
            .keys()
            .find(|k| k.as_str().unwrap().matches('.').count() == 2)
            .unwrap()
            .as_str()
            .unwrap()
    }

    pub fn set_module(&mut self, module: String) {
        self.rest
            .insert(Value::String(module), Value::Mapping(Mapping::new()));
    }

    pub fn set_arg(&mut self, key: Value, value: Value) {
        let module = self.get_module().to_string();
        self.rest
            .get_mut(module)
            .unwrap()
            .as_mapping_mut()
            .unwrap()
            .insert(key, value);
    }

    pub fn set_become_root(&mut self) {
        self.rest
            .insert(Value::String("become".to_string()), Value::Bool(true));
    }
}
