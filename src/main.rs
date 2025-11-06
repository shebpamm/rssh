use std::env;

fn is_ssh_argument(arg: &String) -> bool {
    return !is_rssh_argument(arg);
}

fn is_rssh_argument(arg: &String) -> bool {
    return arg.starts_with("--rssh-");
}

fn main() {
    let ssh_binary = "ssh";

    let ssh_arguments = env::args().skip(1).filter(is_ssh_argument).collect::<Vec<String>>();

    println!("SSH Binary: {}", ssh_binary);
    println!("SSH Arguments: {:?}", ssh_arguments);
}
