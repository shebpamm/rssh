use std::process::Command;

#[derive(Copy, Clone)]
pub struct SSHArgs<'a> {
    pub raw: &'a [String],
}

impl <'a> SSHArgs<'a> {
    pub fn host(&self) -> Option<&'a String> {
        self.raw.iter().find(|arg| !arg.starts_with('-'))
    }
}

/// A reusable type for hook functions that receive `SSHArgs`.
pub type HookFunction = dyn for<'a> Fn(SSHArgs<'a>) + Send + Sync + 'static;

struct Hook {
    name: String,
    func: Box<HookFunction>,
}

pub struct CommandHooks {
    pre_exec: Vec<Hook>,
    post_exec: Vec<Hook>,
}

pub struct SSHCommand {
    args: SSHArgs<'static>,
    command_hooks: CommandHooks,
}

impl SSHCommand {
    pub fn builder() -> SSHCommandBuilder {
        SSHCommandBuilder::new()
    }

    pub fn execute(&self) {
        for hook in &self.command_hooks.pre_exec {
            (hook.func)(self.args);
        }

        Command::new("ssh")
            .args(self.args.raw)
            .status()
            .expect("failed to execute ssh command");

        for hook in &self.command_hooks.post_exec {
            (hook.func)(self.args);
        }
    }
}


pub struct SSHCommandBuilder {
    args: SSHArgs<'static>,
    command_hooks: CommandHooks, 
}

impl SSHCommandBuilder {
    pub fn new() -> Self {
        SSHCommandBuilder {
            args: SSHArgs { raw: &[] },
            command_hooks: CommandHooks {
                pre_exec: Vec::new(),
                post_exec: Vec::new(),
            },
        }
    }

    pub fn args(mut self, args: Vec<String>) -> Self {
        // Should find a better way to manage lifetimes here
        // Not ideal...
        self.args = SSHArgs { raw: Box::leak(args.into_boxed_slice()) };
        self
    }

    pub fn pre_exec_hook<F>(mut self, name: &str, func: F) -> Self
    where
        F: for<'a> Fn(SSHArgs<'a>) + Send + Sync + 'static,
    {
        self.command_hooks.pre_exec.push(Hook {
            name: name.to_string(),
            func: Box::new(func),
        });
        self
    }

    pub fn post_exec_hook<F>(mut self, name: &str, func: F) -> Self
    where
        F: for<'a> Fn(SSHArgs<'a>) + Send + Sync + 'static,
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
