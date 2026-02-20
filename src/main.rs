#[allow(unused_imports)]
use std::io::{self, Write};
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt; // Access permissions bits Unix
use std::process::Command; //Execute
use shell_words; //Parser arguments
use console::Term;



fn cmd_echo(args: &[&str]){
    println!("{}", args.join(" "));
}


fn check_executables(command : &str) -> Option<fs::DirEntry> {
     // Get PATH directories
    let mut paths = String::from("");
    match env::var("PATH"){
        Ok(value) =>paths=value,
        Err(_) => println!("Couldn't read PATH directories")
    }
    let paths_tab = paths.split(':').collect::<Vec<_>>();
    // println!("PATH {:?}", paths_tab);


    //Reading each file name
    for path in paths_tab{
        let dir= fs::read_dir(path).unwrap();

        for file in dir{
            let file = file.unwrap();
            let filename = file.file_name();
            let permissions = file.metadata().expect("REASON").permissions();
            let is_executable = permissions.mode() & 0o111 != 0; // 0o : value in base 8 mask : 000 001 001 001
            
            
            if filename == command && is_executable{
                return Some(file);
            }
        }  
    }

    return None;
}


fn cmd_type(args : &[&str]){
    let len = args.len();
    if len > 1{
        println!("type : too many arguments");
        return;
    }
    if len == 0{
        return;
    }

    match args[0]{
        // Testing if the command is built in or an executable

        "type" | "echo" | "exit 0" | "pwd" |"cd" => println!("{} is a shell builtin", args[0]),
        _=>
        {
            if let Some(file) = check_executables(args[0]){
                println!("{} is {}", args[0], file.path().display());
            }
        
            else{
                println!("{} : not found", args[0]);
            }
        }
    }
}

fn cmd_pwd(_ : &[&str]){
    let path = env::current_dir();
    println!("{}", path.unwrap().display()) ;
}



fn cmd_cd(args : &[&str]){

    fn set_directory(dir : &str){
        match env::set_current_dir(dir){
            Ok(_)=>(),
            Err(_)=>{
                println!("cd : {}: No such file or directory", dir)
            }
        }
    }

    let len = args.len();
    if len>1{
        println!("cd : too many arguments");
        return;
    }
    if len == 0{        
        let home = env::var("HOME").unwrap();
        set_directory(&home);
        return;
    }
    let dir = args[0];
    match dir{
        "~" => {
            let home = env::var("HOME").unwrap();
            set_directory(&home);
            return;
        }
        _=>{
            set_directory(&dir);
            return;
        }
    }

}

fn cmd_tab(){
    println!("Trouve");
}
fn main() {
    
    
    loop{
        print!("$ ");
        io::stdout().flush().unwrap();
        
        let term=Term::stdout();
        //println!("{:?}",term.read_char());
        // Wait for user input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        
        let command = shell_words::split(&input).unwrap();
        let command_refs: Vec<&str> = command.iter().map(|s| s.as_str()).collect();
        //println!("{:?}", command_refs);
        
        
        match command_refs.as_slice() {
            // Builtins
            ["exit", "0"] => std::process::exit(0),
            ["echo", args@ ..] => cmd_echo(args),
            ["type", args@ ..] => cmd_type(args),
            ["pwd", args@ ..] => cmd_pwd(args),
            ["cd", args@ ..] => cmd_cd(args),
            //Executable files
            [exec, args@ ..] => 
            {
                //Command is an executable file in PATH
                if let Some(file) = check_executables(exec){
                    // println!("{}", file.path().display());
          
                    let mut main = Command::new(file.path());
                    // Adding args
                    for arg in args{
                        main.arg(arg);
                        println!("{}", arg)
                    }

                    let output = main.output().unwrap();
                    if output.status.success(){
                        let _= io::stdout().write_all(&output.stdout);
                    }
                    else{
                        println!("Couldn't execute {} with these arguments", exec);
                    }
                }
                
            
                else{
                    println!("{} : not found", exec);
                }
            
                
            }
            _=> println!("{}: command not found", input.trim())
        }

        
        

    }

}
