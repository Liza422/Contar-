use enigo::{Enigo, Key, Keyboard, Direction};
use sysinfo::System;
use std::path::Path;
use std::process::Command;
use std::os::windows::process::CommandExt;

pub fn cmd(is: bool, args: &[&str]) -> String {
    let mut c_args: Vec<&str> = Vec::new();
    c_args.push("/c");

    for i in 0..args.len() {
        let arg: &str = args[i];

        c_args.push(arg);
    }

    if is {
        let exec = Command::new("cmd")
            .args(c_args)
            .creation_flags(0x08000000)
            .spawn();
        if let Ok(child) = exec {
            return "Sucess".to_string();
        }
        else if let Err(err) = exec {
            return err.to_string();            
        }
    } else {
        let exec = Command::new("cmd")
            .args(c_args)
            .spawn();
        if let Ok(child) = exec {
            return "Sucess".to_string();
        }
        else if let Err(err) = exec {
            return err.to_string();
        }
    }

    return "".to_string();
}
pub fn ps(is: bool, args: &[&str]) -> String {
    let mut c_args: Vec<&str> = Vec::new();
    c_args.push("-Command");

    for i in 0..args.len() {
        let arg: &str = args[i];

        c_args.push(arg);
    }

    if is {
        let exec = Command::new("powershell")
            .args(c_args)
            .creation_flags(0x08000000)
            .spawn();
        if let Ok(child) = exec {
            return "Sucess".to_string();
        }
        else if let Err(err) = exec {
            return err.to_string();            
        }
    } else {
        let exec = Command::new("cmd")
            .args(c_args)
            .spawn();
        if let Ok(child) = exec {
            return "Sucess".to_string();
        }
        else if let Err(err) = exec {
            return err.to_string();
        }
    }

    return "".to_string();
}
pub fn off_screen() {
    ps(true, &["(Add-Type '[DllImport(\"user32.dll\")]public static extern int SendMessage(int hWnd,int hMsg,int wParam,int lParam);' -Name User32 -PassThru)::SendMessage(-1,0x0112,0xF170,2)"]);
}