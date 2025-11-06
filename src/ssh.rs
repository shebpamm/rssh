use std::process::Command;

struct Hook {
    name: String,
    func: Box<dyn Fn()>,
}

pub struct CommandHooks {
    pre_exec: Vec<Hook>,
    post_exec: Vec<Hook>,
}

pub struct SSHCommand {
    args: Vec<String>,
    command_hooks: CommandHooks,
}

impl SSHCommand {
    pub fn builder() -> SSHCommandBuilder {
        SSHCommandBuilder::new()
    }

    pub fn execute(&self) {
        for hook in &self.command_hooks.pre_exec {
            (hook.func)();
        }

        Command::new("ssh")
            .args(&self.args)
            .status()
            .expect("failed to execute ssh command");

        for hook in &self.command_hooks.post_exec {
            (hook.func)();
        }
    }
}


pub struct SSHCommandBuilder {
    args: Vec<String>,
    command_hooks: CommandHooks, 
}

impl SSHCommandBuilder {
    pub fn new() -> Self {
        SSHCommandBuilder {
            args: Vec::new(),
            command_hooks: CommandHooks {
                pre_exec: Vec::new(),
                post_exec: Vec::new(),
            },
        }
    }

    pub fn args(mut self, args: Vec<String>) -> Self {
        self.args = args;
        self
    }

    pub fn pre_exec_hook<F>(mut self, name: &str, func: F) -> Self
    where
        F: Fn() + 'static,
    {
        self.command_hooks.pre_exec.push(Hook {
            name: name.to_string(),
            func: Box::new(func),
        });
        self
    }

    pub fn post_exec_hook<F>(mut self, name: &str, func: F) -> Self
    where
        F: Fn() + 'static,
    {
        self.command_hooks.post_exec.push(Hook {
            name: name.to_string(),
            func: Box::new(func),
        });
        self
    }

    pub fn build(self) -> SSHCommand {
        SSHCommand {
            args: self.args,
            command_hooks: self.command_hooks,
        }
    }
}
