use crate::ssh::SSHArgs;

const ANSI_WARN_BACKGROUND: &str = "\x1b]11;#FF0000\x07";
const ANSI_RESET: &str = "\x1bc";

pub fn set_terminal_warning_color(_args: SSHArgs) {
    println!("{}", ANSI_WARN_BACKGROUND);
}

pub fn reset_terminal_color(_args: SSHArgs) {
    println!("{}", ANSI_RESET);
}
