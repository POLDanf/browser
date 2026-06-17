mod parser;
mod files;
use parser::tokenizer::{Tokenizer, Token};

fn main() {
    /* 
    cxx_build::bridge("src/ffi.rs")
        .file("ui/ui_bridge.cpp")
        .flag_if_supported("-std=c++17")
        .compile("browser-ui");

    println!("cargo:rerun-if-changed=src/ffi.rs");
    println!("cargo:rerun-if-changed=ui/ui_bridge.cpp");
    println!("cargo:rerun-if-changed=ui/ui_bridge.hpp");
    */
    let html_content = files::file_utils::read_file("./temp/home.html").expect("Failed to read file");
    let mut my_tokenizer = Tokenizer::new(&html_content);
    while let Some(token) = my_tokenizer.next_token() {
        println!("Successfully parsed: {:?}", token);
    } 
}