mod args;
mod ssh;
mod hooks;

fn main() {
    let ssh_binary = "ssh";

    let ssh_arguments = args::ssh_arguments();
    let rssh_arguments = args::rssh_arguments();

    println!("SSH Binary: {}", ssh_binary);
    println!("SSH Arguments: {:?}", ssh_arguments);
    println!("RSSH Arguments: {:?}", rssh_arguments);

    let ssh_command = ssh::SSHCommand::builder()
        .args(ssh_arguments)
        .pre_exec_hook("set-warning-color", hooks::colors::set_terminal_warning_color)
        .post_exec_hook("reset-color", hooks::colors::reset_terminal_color)
        .build();


    ssh_command.execute();
}
