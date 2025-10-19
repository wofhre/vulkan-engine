use std::collections::HashMap;

pub struct Shell {
    commands: HashMap<u64, ShellCommand>,
}

struct ShellCommand {

}

impl Shell {
    pub fn new() -> Self {
        Self {
            commands: HashMap::new(),
        }
    }
}
