# 🎄 Xmasfetch
Yet another system information fetching tool written in Rust ☃️.

<img alt="xmasfetch" src="https://github.com/user-attachments/assets/6f905e33-2f12-417d-963b-7fbf20be493f" />

## 📦 Installation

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

## 🔍 Troubleshooting

If something is missing or looks wrong, run command below to print logs to stderr.

```sh
xmasfetch --verbose
```

## 🛡️ License

This program is licensed under the GPLv3 License.
