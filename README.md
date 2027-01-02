# 🎄 Xmasfetch
Yet another system information fetching tool written in Rust ☃️.

<img alt="screenshot" src="https://github.com/user-attachments/assets/6f9cb330-d6ed-45b1-af80-4e3982626869" />

## 📦 Installation

### Cargo

You need [Rust](https://rustup.rs) 1.88 or newer. Install the latest release from [crates.io](https://crates.io/crates/xmasfetch):

```sh
cargo install xmasfetch
```

Then run it:

```sh
xmasfetch
```

If the command is not found, make sure that Cargo's bin directory (`~/.cargo/bin`, or `%USERPROFILE%\.cargo\bin` on Windows) is in your `PATH`.

To update, run the install command again. To uninstall:

```sh
cargo uninstall xmasfetch
```

### Prebuilt binaries for Linux or Windows

Download an archive for Windows or Linux from the [releases page](https://github.com/michaldziuba03/xmasfetch/releases), unpack it and put the `xmasfetch` binary in a directory from your `PATH`. The Linux binaries are static, so they work on any distribution.

## 🔍 Troubleshooting

If something is missing or looks wrong, run command below to print logs to stderr.

```sh
xmasfetch --verbose
```

## 🛡️ License

This program is licensed under the GPLv3 License.
