use std::{process::Child, sync::Mutex};

#[derive(Default)]
pub struct RuntimeInfo {
    pub model: Option<String>,
    pub backend: Option<String>,
    pub device: Option<String>,
    pub auto_fit: bool,
    pub warning: Option<String>,
    pub tokens_per_second: Option<f64>,
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub has_response: bool,
}

#[derive(Default)]
pub struct EngineState {
    pub child: Mutex<Option<Child>>,
    pub info: Mutex<RuntimeInfo>,
}

impl Drop for EngineState {
    fn drop(&mut self) {
        if let Ok(child) = self.child.get_mut() {
            if let Some(mut process) = child.take() {
                let _ = process.kill();
            }
        }
    }
}
