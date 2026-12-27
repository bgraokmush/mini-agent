#[derive(Debug, Clone, Copy)]
pub enum ToolEnum {
    ReadFile,
}

impl ToolEnum {
    pub fn as_str(&self) -> &'static str {
        match self {
            ToolEnum::ReadFile => "read_file",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "read_file" => Some(ToolEnum::ReadFile),
            _ => None,
        }
    }
}
