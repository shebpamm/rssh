use std::env;

fn is_ssh_argument(arg: &String) -> bool {
    return !is_rssh_argument(arg);
}

fn is_rssh_argument(arg: &String) -> bool {
    return arg.starts_with("--rssh-");
}


pub fn ssh_arguments() -> Vec<String> {
    let args: Vec<String> = env::args().skip(1).collect();
    return args.into_iter().filter(|arg| is_ssh_argument(arg)).collect();
}

pub fn rssh_arguments() -> Vec<String> {
    let args: Vec<String> = env::args().skip(1).collect();
    return args.into_iter().filter(|arg| is_rssh_argument(arg)).collect();
}
