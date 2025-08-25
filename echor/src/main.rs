use clap::{Command, Arg, ArgAction};
use clap::Parser;

fn _use_clap() {
    // println!("{:?}", std::env::args());

    //using underscore to indicator _matches is not intended to use
    let matches = Command::new("echor").version("0.1.0")
    .arg(
        Arg::new("text").value_name("TEXT").help("Input Text").required(true).num_args(1..),
    )
    .arg(
        Arg::new("omit_newline").short('n').action(ArgAction::SetTrue).help("Do not print newline"),
    )
    .get_matches();

    let text:Vec<String> = matches.get_many("text").unwrap().cloned().collect();
    let omit_newline = matches.get_flag("omit_newline");

    //In Rust, if is an expression. An expression returns a value but a statement doesn't
    // let ending = if omit_newline {""} else {"\n"};

    // println!("{:#?}", matches);
    print!("{}{}", text.join(" "), if omit_newline {""} else {"\n"});
}

#[derive(Debug, Parser)] //The  derive attribute expands the capabilities of the struct. Here, using the standard Debug to allow 
                         //for debug printing of the struct and the imported clap::Parser.

#[command(author, version, about)] //command will turn the struct into a clap::Command object, the values for author and version can be derived from Cargo.toml

/// Rust version of `echo`
struct Args {
    /// Input text
    #[arg(required(true))] //Each member of the struct becomes a clap::Arg. This #[arg] annotation additionally specifies that text is a required
    text: Vec<String>,

    /// Do not print new line
    #[arg(short('n'))]
    omit_newline: bool,
}



fn main()
{
    let args = Args::parse();
    // dbg!(args); // Use the dbg! (debug) macro to pretty-print the arguments.

    print!("{}{}", args.text.join(" "), if args.omit_newline {""} else {"\n"});
}

//step2: using derive feature of clap
//2 ways:
//1: update Cargo.toml to include this crate feature:
//[dependencies]
//clap = { version = "4.5.0", features = ["derive"] }
//2: 