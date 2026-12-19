# Set up Windows for development

These steps check the tools for a 64-bit Windows PC. Carrick is still
in planning. The test below builds a small Rust program in your temporary
folder so you can check the compiler before the project is ready to build.

## Install the tools

1. Install [Git for Windows](https://git-scm.com/download/win) to get
   the source. [GitHub CLI](https://cli.github.com/) is optional. It lets
   you work with issues and pull requests from PowerShell.
2. On the [Visual Studio downloads page](https://visualstudio.microsoft.com/downloads/),
   find **Build Tools for Visual Studio** and run the installer.
   Select **Desktop development with C++**. Check that the x64/x86 MSVC
   tools and a Windows SDK are selected. Rust uses the Microsoft linker
   to turn compiled code into an executable. You can keep using RustRover.
3. Install [Rust with rustup](https://rust-lang.org/tools/install/).
   Keep the stable MSVC toolchain. Cargo builds Rust packages, rustfmt
   formats the code and Clippy flags common mistakes.
4. For the proposed web interface, install [Node.js LTS](https://nodejs.org/en/download)
   with npm. Look for Microsoft Edge WebView2 Runtime in **Settings > Apps**,
   under **Installed apps** on Windows 11 or **Apps & features** on Windows 10.
   If it's missing, install the
   [Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).
   WebView2 displays the interface on Windows.

## Check the installation

Restart RustRover after installing tools so its terminal can find them.
Open the terminal with Alt+F12 or open a new PowerShell window.

```powershell
git --version
rustup show active-toolchain
rustc -vV
cargo --version
cargo fmt --version
cargo clippy --version
node --version
npm.cmd --version
```

Look for `host: x86_64-pc-windows-msvc` in the Rust output. If either
rustfmt or Clippy is missing, run `rustup component add rustfmt clippy`.
If you installed GitHub CLI, check it with `gh --version`. You don't
need to sign in to build locally.

## Check that Rust can build and run a program

Run these commands in the same terminal. Stop at the first error.
The random folder name keeps repeated checks separate.

```powershell
$folder = Join-Path $env:TEMP ("carrick-check-" + [guid]::NewGuid().ToString("N"))
cargo new --vcs none --name carrick_check --bin $folder
cargo run --offline --manifest-path "$folder\Cargo.toml"
cargo clippy --offline --manifest-path "$folder\Cargo.toml" -- -D warnings
```

Expect `Hello, world!` and a clean Clippy run. If Rust reports that
`link.exe` or `kernel32.lib` is missing, open Visual Studio Installer,
choose **Modify** for Build Tools and check the C++ tools and SDK in
step 2. Restart the terminal and try again.

You can remove the temporary folder afterwards. Run `Write-Output $folder`
to see its exact location. This check doesn't test the desktop interface.
