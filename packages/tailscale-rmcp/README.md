![Rtailscale](https://raw.githubusercontent.com/dinglebear-ai/rtailscale/main/assets/brand/banner.png)

# rtailscale

Lets your AI app look after your Tailscale network: devices, routes, DNS, keys, users and rules.

Ask your assistant "which of my devices are offline?", "whose key runs out soon?" or "who
can reach my server?". It looks the answer up in your Tailscale account. You can ask the
same things by hand with the `rtailscale` command.

rtailscale is an MCP server: a program that gives an AI app new tools. MCP is the standard
that apps such as Claude and Codex use to talk to them.

**It can also change your network, but only if you turn that on.** 44 of its 81 tools
change something, such as removing a device or replacing your access rules. They refuse to
work until you allow it. Read [Keep it safe](#keep-it-safe) first.

You need a Tailscale account and an API key for it. rtailscale does not replace
Tailscale's own program or its web page. It looks after one Tailscale network, which
Tailscale calls a tailnet.

## Contents

- [Install it](#install-it)
- [Try it](#try-it)
- [Connect it to your AI app](#connect-it-to-your-ai-app)
- [What it can do](#what-it-can-do)
- [Use the command line](#use-the-command-line)
- [Settings](#settings)
- [Who can use it](#who-can-use-it)
- [Keep it safe](#keep-it-safe)
- [Run it with Docker](#run-it-with-docker)
- [When something goes wrong](#when-something-goes-wrong)
- [How it works](#how-it-works)
- [Work on the code](#work-on-the-code)
- [Names](#names)
- [Related servers](#related-servers)
- [More docs](#more-docs)
- [License](#license)

## Install it

Pick one way. If you have Node.js, `npx` is the quickest: it downloads rtailscale and
runs it.

| Way | Command | Good for |
|---|---|---|
| npx | `npx -y @dinglebear/rtailscale --help` | Trying it out, and AI apps on your own computer |
| Install script | `curl -fsSL https://raw.githubusercontent.com/dinglebear-ai/rtailscale/main/scripts/install.sh \| bash` | A computer without Node.js |
| Docker | `docker compose -f docker-compose.prod.yml up -d` | One server that several apps share. See [Run it with Docker](#run-it-with-docker) |
| From source | `cargo build --release` | Working on the code |
| Claude Code plugin | `claude --plugin-dir ./plugins/tailscale` | Trying the plugin from a copy of this repo. See [Use the plugin](#use-the-plugin) |

The ready-made downloads work on Linux (x64), Windows (x64) and Macs with Apple Silicon.

The install script puts `rtailscale` in `~/.local/bin`. Set `INSTALL_DIR` to use another
folder, and `TAILSCALE_RMCP_VERSION` to pick a release, such as `v0.2.0`. On Windows it
needs a Unix shell such as Git Bash. Both the script and npx compare the download with its
checksum.

### Build it from source

You need Rust 1.99.1 or newer.

```bash
git clone https://github.com/dinglebear-ai/rtailscale
cd rtailscale
cargo build --release
./target/release/rtailscale --help
```

To use it from anywhere, run `./target/release/rtailscale setup install`. It copies
rtailscale into `~/.local/bin`.

## Try it

### 1. Create an API key

Open [Keys](https://login.tailscale.com/admin/settings/keys) in Tailscale's admin console
and create an API access token. It starts with `tskey-api-`. Whoever has it can do what you
can do in Tailscale, so keep it secret.

### 2. Give it to rtailscale

```bash
export TAILSCALE_API_KEY="tskey-api-..."
```

Without more, rtailscale uses the network that the key belongs to. To name it, set
`TAILSCALE_TAILNET`, for example to `example.com`.

### 3. Ask for your devices

```bash
npx -y @dinglebear/rtailscale devices
npx -y @dinglebear/rtailscale users
```

Both only read.

## Connect it to your AI app

There are 2 ways to connect:

- **On the same computer (stdio).** The app starts rtailscale itself and talks to it
  directly. This is the simplest way.
- **Over the network (HTTP).** You start rtailscale once, and one or more apps connect to
  its address.

### Claude Code, on the same computer

```bash
claude mcp add tailscale \
  -e TAILSCALE_API_KEY=tskey-api-... \
  -- npx -y @dinglebear/rtailscale mcp
```

Or put it in a project's `.mcp.json`. Don't commit that file with a real key in it:

```json
{
  "mcpServers": {
    "tailscale": {
      "command": "npx",
      "args": ["-y", "@dinglebear/rtailscale", "mcp"],
      "env": {
        "TAILSCALE_API_KEY": "tskey-api-...",
        "TAILSCALE_TAILNET": "-"
      }
    }
  }
}
```

### Claude Code, over the network

Start rtailscale first. This version only answers apps on the same computer, and needs no
password:

```bash
TAILSCALE_MCP_HOST=127.0.0.1 npx -y @dinglebear/rtailscale serve
```

Check that it runs, then connect to it:

```bash
curl -sf http://127.0.0.1:40040/health
claude mcp add --transport http tailscale http://127.0.0.1:40040/mcp
```

If rtailscale asks for a password, send it along:

```json
{
  "mcpServers": {
    "tailscale": {
      "type": "http",
      "url": "http://127.0.0.1:40040/mcp",
      "headers": {
        "Authorization": "Bearer ${TAILSCALE_MCP_TOKEN}"
      }
    }
  }
}
```

### Codex

```bash
codex mcp add tailscale -- npx -y @dinglebear/rtailscale mcp
```

Or in Codex's `config.toml`:

```toml
[mcp_servers.tailscale]
command = "npx"
args = ["-y", "@dinglebear/rtailscale", "mcp"]
```

Codex doesn't pass all your environment variables on. The simplest way is to put
`TAILSCALE_API_KEY` in `~/.tailscale-mcp/.env`, which rtailscale reads itself.

### Other apps

Most apps accept settings like these, with rtailscale installed on your computer:

```json
{
  "command": "rtailscale",
  "args": ["mcp"],
  "env": {
    "TAILSCALE_API_KEY": "tskey-api-...",
    "TAILSCALE_TAILNET": "-"
  }
}
```

To share one rtailscale between several apps, you can also add it to
[Labby](https://github.com/dinglebear-ai/labby) as an HTTP server.

### Use the plugin

The plugin adds the tools, and a skill that teaches your assistant to use them well. It
needs `rtailscale` on your `PATH`.

From a copy of this repo, `claude --plugin-dir ./plugins/tailscale` starts Claude Code with
it. Use the plugin or add the server by hand, not both, or you get every tool twice. The
[plugin's README](https://github.com/dinglebear-ai/rtailscale/blob/main/plugins/tailscale/README.md) has more.

### Without an app

You can call a tool by hand to see what it returns:

```bash
curl -s -X POST http://127.0.0.1:40040/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"tailscale_list_tailnet_devices","arguments":{}}}'
```

## What it can do

There is one tool for each thing Tailscale can do, 81 in all. 37 only read, or show what a
change to your access rules would do. 44 change something.

| About | You can see | You can change, once you allow it |
|---|---|---|
| Devices | All devices, one device, its routes | Name, tags, routes, address and key. Approve or remove a device |
| Security checks (posture) | What is known about a device, and the services that supply it | Your own details about a device. Remove a service |
| DNS | Name servers, search domains, MagicDNS, split DNS | All of these |
| Access rules | The policy file, and who a rule would let in | The policy file, after a test |
| Users and invites | Users and open invites | Roles. Approve, suspend, restore or remove users. Send, resend or delete invites |
| Keys and apps | The keys and OAuth apps in your network, without their secrets | Edit or delete them |
| Services, webhooks, contacts, settings | Everything, without webhook secrets | Edit them. Delete services and webhooks |
| Logs | Who changed what, network traffic, log streaming | Stop log streaming |

[The full list](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/api-coverage.md)
names every tool and what it needs.

### Tools you will use most

| Tool | What you get | What it needs |
|---|---|---|
| `tailscale_list_tailnet_devices` | All devices in your network | |
| `tailscale_get_device` | One device | `deviceId`. Add `"fields":"all"` for everything |
| `tailscale_list_device_routes` | The routes a device offers to others | `deviceId` |
| `tailscale_list_users` | The people in your network | Can take `role` and more |
| `tailscale_get_dns_configuration` | All DNS settings | |
| `tailscale_get_policy_file` | Your access rules, and their `etag` | |
| `tailscale_list_tailnet_keys` | The keys in your network | `all`: `true` for everyone's keys, `false` for only yours |

Each tool tells your app what it needs. A call looks like this:

```json
{"name":"tailscale_get_device","arguments":{"deviceId":"n1234abc","fields":"all"}}
```

You find a `deviceId` in the list of devices. Both the newer IDs, such as `n1234abc`, and
the older ones, which are only digits, work.

### Change something

Three things must be true before a tool changes your network:

1. rtailscale runs with `TAILSCALE_ALLOW_DESTRUCTIVE=true`.
2. The call says `confirm: true`.
3. With a password or sign-in, the app has the permission `tailscale:admin`.

What you want to change goes in `body`:

```json
{"name":"tailscale_set_device_name","arguments":{"deviceId":"n1234abc","body":{"name":"media-server"},"confirm":true}}
```

To change your access rules, read them with `tailscale_get_policy_file` first. Pass the
`etag` you got as `ifMatch`, so that you can't overwrite a change someone else made in the
meantime. Write the rules as plain JSON, not as HuJSON, the kind with comments. Try them
with `tailscale_validate_and_test_policy_file` before you save them.

**If you update from an older version:** `TAILSCALE_ALLOW_DESTRUCTIVE=true` used to allow
only removing a device. It now turns on all 44 tools that change something. Check where you
have set it before you update.

### What it leaves out

12 things can only be done in Tailscale's admin console, such as creating keys or deleting
a whole network. They would give secrets to your AI app, need secrets from it, or can't be
undone. [The list](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/api-coverage.md#console-only-operations)
says why for each one.

rtailscale also doesn't start, stop or set up Tailscale on your computer. Tailscale's own
`tailscale` command does that.

### Also there

rtailscale offers a ready-made prompt, `network_status`, that asks for an overview of your
network. Apps can read the description of every tool at `tailscale://schema/mcp-tool`.

The older tool `tailscale` takes the name of an action. It still works for apps that were
set up with it, but it is no longer listed. Use the separate tools for anything new. [Older
calls](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/mcp/TOOLS.md#the-older-tailscale-tool) has its actions.

## Use the command line

```bash
rtailscale devices                      # all devices
rtailscale device <id>                  # one device
rtailscale routes <device-id>           # the routes a device offers
rtailscale users                        # people in your network
rtailscale keys                         # keys in your network
rtailscale acl                          # your access rules
rtailscale dns                          # DNS settings
rtailscale authorize <device-id>        # approve a device. Works at once, without asking
rtailscale delete-device <device-id> --confirm   # remove a device for good

rtailscale serve                        # start the server on port 40040
rtailscale mcp                          # for an app that starts rtailscale itself (stdio)
rtailscale doctor [--json]              # check your settings and the connection
rtailscale setup check [--json]         # look only: is everything in place?
rtailscale setup repair [--json]        # create the settings folder and file
rtailscale setup install                # copy rtailscale into ~/.local/bin
rtailscale setup plugin-hook [--no-repair] [--json]
```

`delete-device` also needs `TAILSCALE_ALLOW_DESTRUCTIVE=true`. `rtailscale` without a
command starts the server too.

You can run every tool by its name, with what it needs as JSON:

```bash
rtailscale api tailscale_get_dns_configuration '{}'
rtailscale api tailscale_get_device '{"deviceId":"n1234abc"}'
```

The answers are always JSON. You can add `--json`, but it changes nothing, except for
`doctor` and `setup`.

`setup plugin-hook` is left from an older plugin. It copies rtailscale into `~/.local/bin`,
runs the check, and repairs if that is needed. With `--no-repair` it only looks.

## Settings

rtailscale reads its settings from environment variables. To keep them in a file, put them
in `~/.tailscale-mcp/.env`, or `/data/.env` in a container, one `NAME=value` per line. A
variable that is already set wins over that file.

Settings can also go in a `config.toml` in the folder you start rtailscale from.
Environment variables and the `.env` file win over it. See
[`config.example.toml`](https://github.com/dinglebear-ai/rtailscale/blob/main/config.example.toml) and [the settings page](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/CONFIG.md).

### Tailscale

| Setting | Default | What it is |
|---|---|---|
| `TAILSCALE_API_KEY` | empty | The API key from step 1 |
| `TAILSCALE_TAILNET` | `-` | Your network's name, such as `example.com`. `-` is the one your key belongs to |
| `TAILSCALE_ALLOW_DESTRUCTIVE` | `false` | `true` lets tools change your network, and remove devices |

### The server

These matter when you run `rtailscale serve`.

| Setting | Default | What it is |
|---|---|---|
| `TAILSCALE_MCP_HOST` | `0.0.0.0` | Where it listens. `0.0.0.0` is every network, `127.0.0.1` is only this computer |
| `TAILSCALE_MCP_PORT` | `40040` | The port it listens on |
| `TAILSCALE_MCP_TOKEN` | empty | The password apps must send to use rtailscale |
| `TAILSCALE_MCP_NO_AUTH` | `false` | `true` turns the password check off |
| `TAILSCALE_NOAUTH` | `false` | `true` lets rtailscale start on a network without a password. See [Who can use it](#who-can-use-it) |
| `TAILSCALE_MCP_ALLOWED_HOSTS` | empty | The names or addresses other computers use to reach rtailscale, separated by commas, such as `192.168.1.5,myserver`. Without it only `localhost` and the public address work |
| `TAILSCALE_MCP_ALLOWED_ORIGINS` | empty | Extra websites that may call rtailscale from a browser, separated by commas |
| `TAILSCALE_MCP_SERVER_NAME` | `tailscale-rmcp` | The name it gives to apps and in its log |
| `TAILSCALE_MCP_HOME` | `~/.tailscale-mcp` | Another settings folder. Only `rtailscale setup` reads it |
| `RUST_LOG` | `info` for the server, `warn` otherwise | How much rtailscale writes to its log |

### Sign-in with Google

These matter when you set `TAILSCALE_MCP_AUTH_MODE=oauth`. The
[sign-in page](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/OAUTH.md) has the steps and more settings.

| Setting | Default | What it is |
|---|---|---|
| `TAILSCALE_MCP_AUTH_MODE` | `bearer` | `oauth` turns on sign-in with Google |
| `TAILSCALE_MCP_PUBLIC_URL` | empty | The address people use to reach rtailscale |
| `TAILSCALE_MCP_GOOGLE_CLIENT_ID` | empty | The client ID from Google |
| `TAILSCALE_MCP_GOOGLE_CLIENT_SECRET` | empty | The client secret from Google |
| `TAILSCALE_MCP_TOKEN_ENCRYPTION_KEY` | empty | Required. 64 hex digits: create them with `openssl rand -hex 32`, store them with your secrets and don't change them |
| `TAILSCALE_MCP_AUTH_ADMIN_EMAIL` | empty | The first Google account that may sign in |
| `TAILSCALE_MCP_AUTH_SQLITE_PATH` | `auth.db` in `~/.tailscale-mcp`, or `/data` in Docker | Where sign-ins are stored |
| `TAILSCALE_MCP_AUTH_KEY_PATH` | `auth-jwt.pem` in the same folder | The key that signs them |

### npm package

You only need these to test the package itself.

| Setting | What it does |
|---|---|
| `TAILSCALE_RMCP_SKIP_DOWNLOAD=1` | Skips the download during install |
| `TAILSCALE_RMCP_VERSION` or `TAILSCALE_RMCP_BINARY_VERSION` | Picks the release to download |
| `TAILSCALE_RMCP_REPO` | Downloads from another GitHub repo |
| `TAILSCALE_RMCP_RELEASE_BASE_URL` | Downloads from another address |

## Who can use it

Anyone who can reach rtailscale can see your network, and change it if you allowed that.
Decide who that is:

| How you run it | Who gets in |
|---|---|
| `rtailscale mcp` | The app that started it. It runs as you |
| `TAILSCALE_MCP_HOST=127.0.0.1` | Any program on this computer, without a password. This is so even if you set `TAILSCALE_MCP_TOKEN` |
| `TAILSCALE_MCP_TOKEN` is set | Apps that send the header `Authorization: Bearer <token>` |
| `TAILSCALE_MCP_AUTH_MODE=oauth` | People who sign in with an allowed Google account. `TAILSCALE_MCP_TOKEN` no longer works then |
| `TAILSCALE_NOAUTH=true` and `TAILSCALE_MCP_NO_AUTH=true` | Everyone who can reach it. Only do this behind a proxy that asks for a password itself |

rtailscale listens on every network unless you set `TAILSCALE_MCP_HOST`. It won't start
that way without a password or sign-in. `TAILSCALE_NOAUTH=true` lets it start without one,
but every call is then refused until you also set `TAILSCALE_MCP_NO_AUTH=true`.

With a password or sign-in there are 2 permissions. `tailscale:read` is enough to look.
The tools that change your network need `tailscale:admin`, which also allows looking.
`TAILSCALE_MCP_TOKEN` gives both, so treat it like an admin password. On your own computer
without a password, permissions are not checked.

## Keep it safe

- Leave `TAILSCALE_ALLOW_DESTRUCTIVE` off unless you need it. Without it, none of the 44
  tools that change something work.
- There is no undo. A wrong change to your access rules, DNS or routes can lock you out of
  your own devices. Check the device and the change before you say yes.
- Two older ways to approve a device work even when changes are off: the command
  `rtailscale authorize`, and the action `authorize_device` of the older `tailscale` tool.
- Keep API keys and passwords in environment variables, the `.env` file or your AI app's
  secret storage. Never pass them as input to a tool.
- Tailscale decides what the API key may do. rtailscale can't make a key safer than it is.
- Before you open rtailscale to other computers, set a password and put a reverse proxy
  with TLS (an `https://` address) in front of it. Never put a proxy in front of an
  rtailscale that listens on `127.0.0.1`: everyone who reaches the proxy gets in without a
  password.

Use one rtailscale for one network. It doesn't keep several people's networks apart.

## Run it with Docker

You need the files of this repo and Docker, on a Linux computer with an x64 processor.

1. Copy `.env.example` to `.env`. Set `TAILSCALE_API_KEY` and a long random
   `TAILSCALE_MCP_TOKEN`: `openssl rand -hex 32` makes one.
2. Choose who can reach it. At first that is only this computer. To let other computers
   in, put this computer's own address in `.env`, such as:

   ```bash
   TAILSCALE_MCP_BIND_ADDRESS=192.168.1.5
   TAILSCALE_MCP_ALLOWED_HOSTS=192.168.1.5
   ```

   The first opens the port at that address. Without the second, rtailscale refuses them.
3. Create the Docker network once, and the folder for its data. The container runs as user
   and group 1000, so they must be able to write to it. It never changes the owner of your
   files.

   ```bash
   docker network create tailscale-rmcp
   install -d -m 700 "$HOME/.tailscale-mcp"
   ```

4. Start it, and check it at the address you chose:

   ```bash
   docker compose -f docker-compose.prod.yml up -d
   curl -sf http://127.0.0.1:40040/health
   ```

In `.env`, `TAILSCALE_MCP_PORT` changes the port on your computer.

To stay on one version, set `TAILSCALE_IMAGE`, for example to
`ghcr.io/dinglebear-ai/rtailscale:0.2.0`. `latest` moves with each release.

`/health` says that rtailscale runs. It doesn't ask Tailscale. Use `rtailscale devices` or
a tool for that.

The image holds only rtailscale, a small health check and the certificates it needs. It has
no shell and none of your keys.

`docker compose up -d` builds the image from your copy of the code instead. It uses the
same `ports`.

## When something goes wrong

Start with `rtailscale doctor`. It checks your settings and the connection, and says what
to fix.

| What you see | Why | What to do |
|---|---|---|
| `TAILSCALE_API_KEY` is missing | rtailscale doesn't have your key | Set it as an environment variable or in `~/.tailscale-mcp/.env` |
| Tailscale refuses the key | It has run out, was deleted or may not do this | Create a new one in Tailscale's admin console |
| `could not reach Tailscale` | The connection to Tailscale failed | Check your internet connection |
| `Refusing to bind MCP server...` | rtailscale won't start without a password | Set `TAILSCALE_MCP_TOKEN`, or `TAILSCALE_MCP_HOST=127.0.0.1` for this computer only |
| `missing bearer token` or `invalid bearer token` from `/mcp` | The password is missing or wrong | Compare `TAILSCALE_MCP_TOKEN` with the header your app sends |
| `Host header is not allowed` | You use a name or address that rtailscale doesn't know | Add it to `TAILSCALE_MCP_ALLOWED_HOSTS` |
| `mutations disabled` | Changes are off | Set `TAILSCALE_ALLOW_DESTRUCTIVE=true` and restart, if you want to allow all changes |
| `confirm=true is required` | The call didn't confirm the change | Check what will change, then add `confirm: true` |
| Your app hangs or reports broken JSON | It started the HTTP server instead | Make the app run `rtailscale mcp`, not `rtailscale` |
| The port is in use | Something else listens on `40040` | Stop it, or set `TAILSCALE_MCP_PORT` |

## How it works

```text
Catalog           (src/catalog.json)    every tool, what it needs, and whether it changes something
      |
TailscaleClient   (src/tailscale.rs)    calls to Tailscale's web API, and its errors
      |
TailscaleService  (src/app.rs)          what each call does, and the checks before a change
      |
MCP shim          (src/mcp/tools.rs)    JSON args -> service -> Value
CLI shim          (src/cli.rs)          argv -> service -> stdout
```

The app and the command line use the same `TailscaleService`, so they follow the same
rules. It always calls `https://api.tailscale.com/api/v2`.

The server answers at `/mcp`, where AI apps connect, and `/health`, which never needs a
password. Tailscale already has a web page and a web API, so rtailscale adds neither.

## Work on the code

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build --release
npm --prefix packages/tailscale-rmcp run check
just validate-plugin
```

None of these need a Tailscale account.

### Files that change together

- `Cargo.toml`, `Cargo.lock`, `packages/tailscale-rmcp/package.json`,
  `.release-please-manifest.json` and `server.json` must have the same version.
- A GitHub release holds the program that the npm package downloads.
- Docker images are at `ghcr.io/dinglebear-ai/rtailscale:<version>`. An image is only
  published after it has started on its own, its libraries have no known security problem
  and a scan found no weak spots or secrets.
- The plugin must start `rtailscale mcp`, not the HTTP server.
- `plugins/tailscale/` has no hooks. `scripts/validate-plugin-layout.sh` fails if a
  `hooks/` folder comes back.
- This README is written by hand and copied into the npm package: run
  `node packages/tailscale-rmcp/scripts/sync-readme.js` after you change it.

## Names

The project has a few names, on purpose:

| What | Name |
|---|---|
| Repository | `dinglebear-ai/rtailscale` |
| Command | `rtailscale`, so that it doesn't clash with Tailscale's own `tailscale` |
| npm package | `@dinglebear/rtailscale`, with the commands `rtailscale` and `tailscale-rmcp` |
| Rust package | `tailscale-rmcp` |
| MCP registry | `ai.dinglebear/rtailscale` |
| Tools | `tailscale_*` |
| Settings folder | `~/.tailscale-mcp`, or `/data` in containers |
| Settings | `TAILSCALE_*`, `TAILSCALE_MCP_*`, and `TAILSCALE_RMCP_*` for the npm package |

## Related servers

More MCP servers from Dinglebear:

- [labby](https://github.com/dinglebear-ai/labby): puts all your MCP servers behind one address.
- [rapprise](https://github.com/dinglebear-ai/rapprise): sends notifications through Apprise, to Slack, email, Telegram and many more.
- [rgotify](https://github.com/dinglebear-ai/rgotify): sends push notifications through Gotify.
- [runifi](https://github.com/dinglebear-ai/runifi): looks after a UniFi network.
- [unraid](https://github.com/dinglebear-ai/unraid): looks after an Unraid server.
- [rarcane](https://github.com/dinglebear-ai/rarcane): manages Docker containers through Arcane.
- [synapse](https://github.com/dinglebear-ai/synapse): looks after Docker and files on several computers over SSH.
- [yarr](https://github.com/dinglebear-ai/yarr): works with Sonarr, Radarr, Prowlarr, Plex and other media apps.
- [ytdl-rmcp](https://github.com/dinglebear-ai/rytdl): downloads videos and their details.
- [cortex](https://github.com/dinglebear-ai/cortex): collects and searches the logs of your computers.
- [axon](https://github.com/dinglebear-ai/axon): reads websites and searches what it found.
- [lumen](https://github.com/dinglebear-ai/lumen): searches code by meaning, on your own computer.
- [soma](https://github.com/dinglebear-ai/soma): the base for building servers like these.

## More docs

- [All docs](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/README.md)
- [Setup](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/SETUP.md), step by step.
- [Sign-in with Google](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/OAUTH.md).
- [Every tool](https://github.com/dinglebear-ai/rtailscale/blob/main/docs/api-coverage.md), and what rtailscale leaves out.
- [The skill](https://github.com/dinglebear-ai/rtailscale/blob/main/plugins/tailscale/skills/tailscale/SKILL.md) that teaches an assistant to use it.

## License

The parts written by Dinglebear are licensed under [AGPL-3.0-only](https://github.com/dinglebear-ai/rtailscale/blob/main/LICENSE). If your
organization needs other terms, you can get a separate commercial license. Code from
others keeps its own license. See
[LICENSING.md](https://github.com/dinglebear-ai/rtailscale/blob/main/LICENSING.md).
