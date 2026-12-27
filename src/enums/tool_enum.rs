use crate::structs::Tool;
use strum::{EnumIter, IntoEnumIterator};

#[derive(Debug, Clone, Copy, EnumIter)]
pub enum ToolEnum {
    ReadFile,
    ListFiles,
    WriteFiles,
}

impl ToolEnum {
    pub fn definition(&self) -> Tool {
        match self {
            ToolEnum::ReadFile => Tool::read_file(),
            ToolEnum::ListFiles => Tool::list_files(),
            ToolEnum::WriteFiles => Tool::write_files(),
        }
    }

    pub fn all_definitions() -> Vec<Tool> {
        Self::iter().map(|tool| tool.definition()).collect()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ToolEnum::ReadFile => "read_file",
            ToolEnum::ListFiles => "list_files",
            ToolEnum::WriteFiles => "write_files",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "read_file" => Some(ToolEnum::ReadFile),
            "list_files" => Some(ToolEnum::ListFiles),
            "write_files" => Some(ToolEnum::WriteFiles),
            _ => None,
        }
    }
}
