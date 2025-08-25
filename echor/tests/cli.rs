use std::fs;
use anyhow::Result;

use assert_cmd::Command;
use predicates::prelude::*;



#[test]
//now test functions return anyhow::Result
//Previously, Result::unwrap is used to unpack `Ok` values and panic in the event of an `Err`, causing the test to fail
//Now, replace `unwrap` with `?` operator to either unpack an `Ok` value or propgate the `Err` value to the return type
//That is, this will cause the function to return the `Err` variant of `Result` to the caller, which will in turn case the test to fail
fn dies_no_args() -> Result<()> {
    let mut cmd = Command::cargo_bin("echor").unwrap();
    cmd.assert().failure().stderr(predicate::str::contains("Usage"));
    Ok(())
}


fn run_test(args: &[&str], expected_file:&str) -> Result<()>
{
    let expected = fs::read_to_string(expected_file)?;
    let output = Command::cargo_bin("echor")?.args(args).output().expect("fail");
    //Attempt to convert the program's STDOUT to a string
    let stdout = String::from_utf8(output.stdout).expect("invalid UTF8");
    assert_eq!(stdout, expected);
    Ok(())
}

#[test]
fn hello1() ->Result<()>
{
    run_test(&["Hello there"], "tests/expected/hello1.txt")
}

#[test]
fn hello2()-> Result<()>
{
    run_test(&["Hello", "there"], "tests/expected/hello2.txt")
}

#[test]
fn hello1_no_newline() -> Result<()>
{
    run_test(&["Hello  there", "-n"], "tests/expected/hello1.n.txt")
}

#[test]
fn hello2_no_newline() -> Result<()>
{
    run_test(&["-n", "Hello", "there"], "tests/expected/hello2n.txt")
}