## minigrep - project - rust

This is a simple version of cmd tool: grep, you may pull this repo and test how it works with simple command and cargo.

----

### how install

1. Install Rust and Cargo on your device (Win\MacOS\Linux)

For Win: go to https://www.rust-lang.org/tools/install and follow the instructions for installing Rust. 

For MacOS\Linux

```
$    curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
```
In Shell:

```
$    cargo --version
```

2. Clone this repo

```
$   git clone https://asurahago/minigrep.git
$   cd minigrep
```

3. Run the program

How it works?

Use 'cargo' and '--', '--' - needed for ignore flag. And create a simple OR not simple file, when you place your text. (.txt). 

In shell enter 2 arguments: "Word" "path_to_file"

Example:
```
$   cargo run -- Billy List_of_Friend.txt
```
If this not working, check where you placed your file, and write path.

-----


## result

This is project on Rust, i learn a new concept of programming.