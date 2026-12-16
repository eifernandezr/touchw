# touchw

A fast and lightweight `touch`-like utility for Windows written in Rust. Creates new empty files or updates the access and modification timestamp of existing files without PowerShell.

# Build from Source

Requires the [Rust toolchain](https://rust-lang.org).

```powershell
git clone https://github.com/eifernandezr/touchw/touchw.git
cd touchw
cargo build --release
```

Copy or move the executable to a PATH directory

# How to use
* Create a single file or update its timestamp:
```powershell
touchw file.txt
```
* Create or update multiple files at once:
```powershell
touchw file1.txt file2.txt file3.txt notes.md
```

# License
This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.