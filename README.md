<div align="center">

<h3 align="center">mkcd</h3>

  <p align="center">
    <code>mkdir</code> + <code>cd</code> in one command — create a directory and jump right into it.
    <br />
    <a href="#usage"><strong>See usage »</strong></a>
    <br />
    <br />
    <a href="https://github.com/ToB213/mkcd/issues/new?labels=bug">Report a Bug</a>
    &middot;
    <a href="https://github.com/ToB213/mkcd/issues/new?labels=enhancement">Request a Feature</a>
  </p>

[![MIT License][license-badge]][license-url]
[![Rust][rust-badge]][rust-url]

</div>

---

## Table of Contents

- [About](#about)
- [Built With](#built-with)
- [Installation](#installation)
- [Usage](#usage)
- [How It Works](#how-it-works)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)
- [Contact](#contact)

---

## About

```
$ mkcd projects/rust/new-tool
# → creates ~/projects/rust/new-tool and cd's into it
```

Tired of typing `mkdir -p foo/bar && cd foo/bar`? `mkcd` collapses that into a single command. It supports nested paths, absolute paths, and bash / zsh / fish.

**Highlights:**

- Creates nested directories in one shot (`mkdir -p` equivalent)
- Automatically `cd`s into the created directory
- Works with both absolute and relative paths
- Can `cd` into directories that already exist
- Supports permission flags (`-m`)
- Integrates with [zoxide](https://github.com/ajeetdsouza/zoxide) automatically

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

## Built With

[![Rust][rust-badge]][rust-url]

| Crate | Purpose |
|---|---|
| [clap](https://github.com/clap-rs/clap) | CLI argument parsing |
| [anyhow](https://github.com/dtolnay/anyhow) | Error handling |

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

## Installation

### Prerequisites

A Rust toolchain is required.

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 1. Build and install the binary

```sh
cargo install --git https://github.com/ToB213/mkcd
```

### 2. Set up shell integration

Add one line to your shell's config file.

**bash** (`~/.bashrc`):

```bash
eval "$(mkcd-bin --init bash)"
```

**zsh** (`~/.zshrc`):

```zsh
eval "$(mkcd-bin --init zsh)"
```

**fish** (`~/.config/fish/config.fish`):

```fish
mkcd-bin --init fish | source
```

Reload your shell and `mkcd` is ready to use.

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

## Usage

```bash
# Create a nested directory and cd into it
mkcd foo/bar/baz

# Works with absolute paths too
mkcd /tmp/work/session

# cd into an existing directory
mkcd path/that/already/exists

# Create with specific permissions
mkcd -m 700 secret/dir
```

### Options

| Option | Description |
|---|---|
| `-p`, `--parents` | Create parent directories as needed (enabled by default) |
| `-m`, `--mode <MODE>` | Set permissions in octal (e.g. `700`) |
| `--init <SHELL>` | Print the shell integration function (`bash` / `zsh` / `fish`) |

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

## How It Works

`cd` is a shell builtin — a child process cannot change the working directory of its parent shell. `mkcd` works around this with a two-layer design:

```
mkcd foo/bar
  └─ shell function mkcd()
       └─ mkcd-bin foo/bar  →  creates the directory, prints absolute path to stdout
            └─ cd /abs/path/foo/bar
```

The binary (`mkcd-bin`) is responsible only for creating the directory and printing the absolute path. The shell function receives that path and calls `cd`.

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

## Roadmap

- [ ] Publish to crates.io
- [ ] Windows support
- [ ] Snapshot tests for `--init` output
- [ ] Expand integration test coverage

Open an [issue](https://github.com/ToB213/mkcd/issues) to report bugs or suggest features.

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

## Contributing

Contributions are welcome!

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

## License

Distributed under the MIT License. See [`LICENSE`](LICENSE) for details.

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

## Contact

Project Link: [https://github.com/ToB213/mkcd](https://github.com/ToB213/mkcd)

<p align="right">(<a href="#table-of-contents">back to top</a>)</p>

---

<!-- MARKDOWN LINKS & BADGES -->
[license-badge]: https://img.shields.io/badge/license-MIT-blue
[license-url]: https://github.com/ToB213/mkcd/blob/main/LICENSE
[rust-badge]: https://img.shields.io/badge/Rust-stable-orange?logo=rust
[rust-url]: https://www.rust-lang.org/
