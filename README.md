# NeoCode

A code editor with a file tree, tabs, syntax highlighting and optional Vim or Helix keys. Opens a folder from the Explorer, with Cmd/Ctrl+O, by dropping it on the window, or as a command-line argument. Where a language server is found for a file, resting the mouse on a word shows what the server says about it, with any problem reported there first; Cmd/Ctrl+I does the same at the caret, and code in the answer is coloured. Cmd/Ctrl-click a word to go to where it is defined, in this folder, another package or the language's own library; the file opens in a tab with the same server looking after it, and Go ▸ Back (Cmd/Ctrl+[) returns to where the jump was made. What a server offers to do to a function shows as buttons above it, as in VS Code: Run and Test run the command (`cargo test …` for Rust, `meadow test … --exact` for Meadow) and show what it prints in a panel under the editor, with Stop and Run Again. Debug starts a debugger: Meadow's own (`meadow dap`), asking first for a function's arguments, or `lldb-dap` for Rust, after building with cargo. Click the margin or press F9 for a breakpoint; F5 continues, F10 steps over, F11 into and Shift+F11 out, Shift+F5 stops. While the program is stopped its line is marked, and a panel under the editor shows the call stack, the variables (open one to see inside it) and what the program has printed. A strip down the left edge switches the side pane between pages: the Explorer, and Source Control, which shows the branch and what has changed since the last commit, stages and unstages files, commits with a message, and pulls and pushes. The button before the tabs, or Cmd/Ctrl+B, puts the side pane away. Ctrl+Tab brings up a terminal under the editor, in the folder that is open, and Ctrl+Tab again puts it away with the shell still running. Cmd/Ctrl+L opens the Agent panel, which asks Claude Code (when it is installed) about the open folder, told of the file in front: it may only read, may edit files, or may do anything, as chosen at the top of the panel, and files it changes are read again in their tabs. NeoCode comes back to the folder it had open, with the same files in the same tabs and the caret where it was in each; File lists the folders opened lately. Settings are `apps/neo-code.toml` in Neo's settings folder (File ▸ Open Settings; saving it, here or in any editor, applies it), with VS Code's names where there is one, each under its table (`tabSize` under `[editor]`): `editor.keymap`, `editor.fontSize`, `editor.tabSize`, `editor.hover.enabled`, `editor.hover.delay`, `editor.codeLens`, `workbench.colorTheme`, `window.restoreWorkspace`, and `editor.colorScheme` (`meadow`, the default, or `monokai`). Meadow colours code as the Meadow REPL does, with a colour for each kind of name: keywords, types, constructors, modules, functions, other names, numbers and strings, mostly in the shades Neo's terminal gives the REPL's own, with types in peach and module paths in orchid. A project's own `.neocode/settings.toml` wins for that project.

Part of [Neo](https://github.com/neo-desk/toolkit), whose toolkit and shared parts it takes at the revision named in `Cargo.toml`.

```sh
cargo run                         # run it from here
cargo xtask install               # build it and add it to this computer's app launcher, following stable
cargo xtask install --from stable # or install the newest release (or --from nightly)
cargo xtask uninstall
cargo test
```

## Releases and updates

A tag `vX.Y.Z` matching the version in `Cargo.toml` releases that version on the **stable** channel; `main` is released every night it changes on the **nightly** channel, as the pre-release tagged `nightly` (`.github/workflows/release.yml`). An installed NeoCode looks at its channel when it starts, and installs anything newer to run from the next time it opens; while it runs, a notification says when something new is out. Its settings (⌘, or Ctrl+,) choose the channel, or Settings ▸ Updates does for every Neo app. A restart asked for from NeoToolbox, or after an update, waits until nothing would be lost: until changed files are saved, and until a command run from a lens, a debugging session, Claude's answer, a commit, push or pull, and a command in the terminal (on Linux and macOS) are over.

## Language servers in NeoCode

NeoCode looks for a language server for each file it opens and starts it for the folder that is open. Servers work on files on disk, so the built-in sample project has none, and the status bar says so. NeoCode reopens the folder from last time, and `neo-code path/to/file` opens a file with its project around it. There is nothing to configure: it searches your `PATH`, the `PATH` your login shell sets up (an app started from a dock or launcher gets a bare one), and the usual install folders such as `~/.cargo/bin`, `~/.local/bin`, Homebrew and Mason. If a copy will not start, such as a rustup proxy without the component behind it, it tries the next. **Settings…** lists what was found.

| Files | Server looked for |
|---|---|
| Rust | `rust-analyzer` |
| C, C++, Objective-C | `clangd` |
| Go | `gopls` |
| Python | `basedpyright-langserver`, `pyright-langserver`, `pylsp`, `ruff server` |
| TypeScript, JavaScript | `typescript-language-server`, `vtsls`, `deno lsp` |
| Haskell | `haskell-language-server-wrapper`, `haskell-language-server` |
| Koka | `koka --language-server` |
| Java, Kotlin, C#, Swift | `jdtls`, `kotlin-language-server`, `csharp-ls` or `OmniSharp`, `sourcekit-lsp` |
| Ruby, PHP, Elixir, Dart | `ruby-lsp` or `solargraph`, `intelephense` or `phpactor`, `elixir-ls` or `expert`, `dart language-server` |
| OCaml, Zig, Lua, Nix | `ocamllsp`, `zls`, `lua-language-server`, `nixd` or `nil` |
| TOML, Markdown, JSON, YAML, HTML, CSS, shell | `taplo`, `marksman`, the `vscode-*-language-server` programs, `yaml-language-server`, `bash-language-server` |

To use a server that is not listed, or a different one for a listed language, list it in `apps/neo-code.toml` in Neo's settings folder, giving the file extensions and the command:

```toml
[[servers]]
extensions = ["hs", "lhs"]
command = "haskell-language-server-wrapper --lsp"

[[servers]]
extensions = ["vue:vue"]   # extension:language ID
command = "vue-language-server --stdio"
```

If a server will not start, the status bar passes on what it said, such as a compiler version it has no build for.

With a server running:

- **Problems** are underlined as you type, counted in the status bar, and described there for the line the caret is on.
- **Colours** come from the server (semantic tokens) on top of the built-in highlighter, so languages Neo does not colour itself are coloured too.
- **Completions** appear as you type a word or one of the server's trigger characters: Up and Down choose, Enter or Tab accepts, Escape dismisses. **Go ▸ Complete** (Cmd/Ctrl+.) asks for them.
- **Go ▸ Show Hover** (Cmd/Ctrl+I) shows what is under the caret, and **Go ▸ Go to Definition** (Cmd/Ctrl+G) jumps to where it is defined, when that is in the open folder.
- **Edit ▸ Format Document** (Shift+Cmd/Ctrl+L) formats the file as one undo step.

The text editor widget does the drawing through `TextEditor::marks`, `tokens` and `popup`; the protocol client and the search live in `apps/code/src/lsp`.


## The Meadow colours in VS Code

`dist/vscode/neo-meadow` is a VS Code extension with the same colour scheme, as **Neo Meadow Dark** and **Neo Meadow Light**. `dist/vscode/package.sh` packs it as a `.vsix` under `target/`, to install with `code --install-extension`. Its colours are a copy of the ones in `crates/neo/src/widgets/highlight.rs` and `neo-theme`, to be brought up to date by hand if those change.

