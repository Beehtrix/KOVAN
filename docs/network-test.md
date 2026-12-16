[Machine desk](machines.md) · [Verification checklist](testing.md) · [Comparison](comparison.md)

# Three-endpoint network test

Use [tests/network.py](../tests/network.py) to check the live machine desk on a Linux workstation with two distinct SSH server endpoints. It types five short printable markers into a disposable desk and reads back every source. The test is opt-in and leaves your configured accounts and source sessions intact.

## Lab prerequisites

Use Python 3.11 or newer, GNU timeout, OpenSSH and the same KOVAN candidate on all three endpoints. Use an existing trusted SSH configuration with batch login, known host keys and PTY access for both remote aliases. Each alias must be a plain hostname or SSH alias. Put the SSH user in the configuration file. Check which physical hosts, guests or containers those aliases actually reach. Record that topology separately. Two names alone cannot establish that two computers were used.

Use three fresh private tmux servers. Never point this test at an existing workspace. Each server must have exactly one session named `studio`, one pane `%0`, an empty screen, no other clients and no task title. Run `/bin/cat -u` directly with normal terminal echo, or use a raw terminal with echo disabled and then exec the same command. The markers contain no newline. A shell, an editor or an agent is unsuitable. Assign the pane option `@kovan-name` as shown below.

| Endpoint | Address | Pane label |
| --- | --- | --- |
| local | A dedicated absolute socket path | kv-local |
| east | SSH alias with a private named server | kv-east |
| west | A separate named server, optionally on the same SSH host | kv-west |

Example fixture setup on the workstation, from the source checkout:

```sh
export PATH="$PWD/target/core:$PATH"
lab=$(mktemp -d)
tmux -S "$lab/local.sock" -f /dev/null new-session -d -s studio -x 120 -y 30 /bin/cat -u
tmux -S "$lab/local.sock" set-option -pt %0 @kovan-name kv-local
printf '%s\n' "$lab/local.sock"
```

On each remote lab endpoint, choose a fresh server name and the matching remote tmux binary. For example, for east:

```sh
tmux -L qa-east-01 -f /dev/null new-session -d -s studio -x 120 -y 30 /bin/cat -u
tmux -L qa-east-01 set-option -pt %0 @kovan-name kv-east
```

Replace the example values in a dedicated TOML file. Point each optional `program` at the absolute path of the candidate when KOVAN is outside the remote account's non-interactive PATH.

```toml
[[machine]]
input = true
name = "local"
socket = "/absolute/path/to/local.sock"

[[machine]]
input = true
name = "east"
ssh = "lab-east"
server = "qa-east-01"
program = "/opt/lab/bin/kovan"

[[machine]]
input = true
name = "west"
ssh = "lab-west"
server = "qa-west-01"
program = "/opt/lab/bin/kovan"
```

## Run and interpret

Use short paths for the temporary directory and sockets. Give the verifier the exact remote tmux binaries that own the two named servers. Omit a tmux flag if the matching client is already on PATH. The SSH configuration path must be absolute and contain no spaces.

```sh
KOVAN_BIN="$PWD/target/release/kovan" \
KOVAN_SSH_CONFIG=/absolute/path/to/lab.conf \
python3 -IB tests/network.py /absolute/path/to/hosts.toml --run \
  --east-tmux /opt/lab/lib/kovan/tmux --west-tmux /opt/lab/lib/kovan/tmux
```

1. The verifier checks all three inventories and the process, client count, label and content of each private pane. It opens one KOVAN desk through a private terminal display.
2. It chooses west, then local. After each selection it checks the attached client, types one marker into the display and compares the cumulative text on all three sources.
3. A temporary SSH configuration blocks new west connections from this desk. The verifier uses the original route to keep checking the west source. The desk must show it offline, while east and local each receive one more marker.
4. The test restores the temporary route, selects west again and verifies that the fifth marker appends to the original text. The inventory pins must match the initial server, session, window, pane and process. All source clients must detach when the desk exits.

The interruption covers a failed SSH route while the west client is detached. It does not exercise an active TCP session dropping mid-keystroke, host power loss, agent execution, mobile pairing or a second operating system. Only the final PASS and exit code zero count as a successful run. Report the exact candidate and endpoint topology alongside it.

The test never modifies the supplied SSH configuration or source setup. On failure the private display has a ten-minute timeout. Inspect the disposable fixtures before retrying with new ones. Retire only the lab sessions and files you created.

## Manual application outage

With the normal SSH configuration, add `--manual-outage` to the invocation and omit KOVAN_SSH_CONFIG. The test pauses for the operator twice. While west is detached, make only its disposable KOVAN executable unavailable, keeping the direct readback client available. Restore the original executable at the second pause. If both endpoints share a physical computer, use distinct server names and independent application paths. Keep the direct tmux readback binary available throughout. Restore the test executable even if a check fails. This mode tests application loss and recovery with SSH still up.

[Trial observations](competition.md#two-computer-trial)
