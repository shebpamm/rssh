mod args;
mod ssh;

const ANSI_RED_BACKGROUND: &str = "\x1b]11;#FF0000\x07";
const ANSI_RESET: &str = "\x1bc";

fn main() {
    let ssh_binary = "ssh";

    let ssh_arguments = args::ssh_arguments();
    let rssh_arguments = args::rssh_arguments();

    println!("SSH Binary: {}", ssh_binary);
    println!("SSH Arguments: {:?}", ssh_arguments);
    println!("RSSH Arguments: {:?}", rssh_arguments);

    let ssh_command = ssh::SSHCommand::builder()
        .args(ssh_arguments)
        .pre_exec_hook("log_start", || {
            println!("{}", ANSI_RED_BACKGROUND);
            println!("[hook] Starting SSH command execution...");
        })
        .post_exec_hook("log_end", || {
            println!("{}", ANSI_RESET);
            println!("[hook] Finished SSH command execution.");
        })
        .build();


    ssh_command.execute();
}
