[KOVAN](../README.md) / [Documentation](../README.md#documentation)

# Your first session

Use this guide if you already run coding tools in a terminal or want to try KOVAN with no agent account. Start in a regular terminal outside tmux. The demo needs neither a repository nor a model connection.

## Build a matching pair

Use Rust 1.89 or later, Cargo, a C compiler, Git, Make, pkg-config, bison and the libevent and ncurses development files. On Ubuntu, the native packages include `build-essential`, `pkg-config`, `bison`, `libevent-dev` and `libncurses-dev`. Linux has been exercised locally. macOS is awaiting verification.

```sh
git clone https://github.com/umitkacar/KOVAN.git
cd KOVAN
cargo fetch --locked
make
export PATH="$PWD/target/release:$PATH"
kovan --version
./target/core/tmux -V
```

For the exact 0.7 candidate before it lands on the default branch, fetch the [workflow PR](https://github.com/umitkacar/KOVAN/pull/2) in the new clone **before** the build. Run `git fetch origin refs/pull/2/head` and `git switch --detach 805ff94b24e031951c8f044e561b84165115845d`. This pins the example commands to the reviewed version. Skip that step when using a newer release.

The initial fetch may use the network. After that, Make uses cached crates and the bundled tmux source. If you set `CARGO_TARGET_DIR`, replace `target` in the paths above with that directory. Keep the actual executables together with this layout when moving them.

```text
target/
  core/tmux
  release/kovan
```

## Try a decision in one minute

1. Run `kovan demo`. The three examples start in their own session. Do not put real work in it.
2. In the example pane press **Enter** once. The example state changes. Press **Tab** to enter the sidebar.
3. Type **/api** and press **Enter** to apply the filter. Press **Enter** again to focus the test pane.
4. From a second shell with the same PATH, run `kovan -L kovan-demo -t demo inbox`. Look for blocked or finished examples. This command leaves keyboard focus alone.
5. Press **q** in an example to close the demonstration. In the sidebar **q** closes only that sidebar.

## Pick a real workspace

| You want | Command | What owns your input |
| --- | --- | --- |
| Inspect before opening | `kovan home`, then **p** | Read-only preview |
| Open an existing pane | Select a pane in Home, then **Enter** | The attached terminal |
| Keep a list beside an existing workspace | `kovan -L default -t studio desk` | Live right pane, **F9** for the rail, **F10** to return |
| Start a managed shell | `kovan start studio` | A session named studio on the kovan socket |
| Add a sidebar to the current window | `kovan open` inside that tmux window | Your existing pane keeps focus |

The desk requires at least 60 columns. Give it a wider window if the list disappears. In GNOME Terminal, **Ctrl + plus**, **Ctrl + minus** and **Ctrl + 0** resize or reset the text. **Ctrl-b z** is tmux pane zoom. When attached through the default tmux binding, **Ctrl-b d** detaches without stopping the source session.

Next, [organize work and pass a task](workflows.md). If you cannot type, start with the [focus checks](troubleshooting.md).
