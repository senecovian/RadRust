pub mod agent;
pub mod codegen;
pub mod components;
pub mod design;
pub mod document;
pub mod model;
pub mod project;
pub mod source;
pub mod tools;

pub type Result<T> = std::result::Result<T, String>;
