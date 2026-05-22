#![windows_subsystem = "windows"]
use msgbox::IconType;
use reqwest::blocking::multipart;
use sysinfo::System;
#[warn(unused_imports)]
#[warn(dead_code)]

use std::any::Any;
use std::io::Error;
use std::os::windows::process::CommandExt;
use std::sync::{Arc, Mutex};
use std::{env, vec};
use std::{process::Command, process::exit};
use enigo::{Enigo, Keyboard, Direction, Key, Settings};
use std::{fmt::format, fs, path::{self, Path}, thread::{self, sleep}, time::Duration};
use local_ip_address::local_ip;
use reqwest;
use screenshots::Screen;
use screenshots::image::RgbaImage;

use crate::extra::{off_screen};

#[path = "assets/extra.rs"]
mod extra;

const NO_WINDOW: u32 = 0x08000000;

static mut running: bool = true;

fn main() {
    let mut client = reqwest::blocking::Client::new();
    let mut en = Enigo::new(&Settings::default()).unwrap();
    let mut sys = System::new_all();
    sys.refresh_all();

    // code

    die();
}
fn die() {
    unsafe {
        running = false;
        exit(0);
    }
}