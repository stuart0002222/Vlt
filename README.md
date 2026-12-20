# Vlt

A private, self-hosted archive for personal documents and projects. One Rust binary in one small container.

**Status: build step 1 of 10 (skeleton).** The Home page, sidebar and database are in place. Documents, Projects, Inbox and Search are placeholder pages until their build steps land. There is **no login yet** (that's step 2), so don't expose it beyond your LAN or Tailscale.

## What's in here

| Path | What it is |
|---|---|
| `src/main.rs` | Startup, shutdown, and the `vlt healthcheck` command Docker uses |
| `src/config.rs` | Settings from `VLT_*` environment variables |
| `src/db.rs` | SQLite connection and migrations |
| `src/storage.rs` | Creates the folder layout on the data drive |
| `src/web/` | Routes, pages, static files, security headers |
| `templates/` | HTML pages (askama) |
| `static/` | CSS, fonts and icon, compiled into the binary |
| `migrations/` | Database schema |
| `Dockerfile`, `compose.yaml`, `.env.example` | Container build and Dockge stack |
| `.github/workflows/docker.yml` | Builds and publishes the image to GHCR |

## Settings

| Variable | Default | Meaning |
|---|---|---|
| `VLT_DATA_DIR` | `./dev-data/data` (`/data` in Docker) | Documents and projects as normal files |
| `VLT_STATE_DIR` | `./dev-data/state` (`/state` in Docker) | SQLite database, later the search index |
| `VLT_BIND` | `0.0.0.0:8020` | Listen address |
| `VLT_OWNER_NAME` | `there` | Name in the Home greeting |
| `VLT_LOG` | `vlt=info,tower_http=warn` | Log filter |
| `TZ` | `Europe/London` | Time zone for the greeting |

---

## 1. Set up WSL for development (once)

Run these in your WSL (Ubuntu) terminal.

Install the build tools:

```
sudo apt update && sudo apt install -y build-essential pkg-config curl unzip rsync
```

Install Rust with rustup, then load it into the current terminal:

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y && source ~/.cargo/env
```

Check it worked (should print 1.97 or newer):

```
rustc --version && cargo --version
```

## 2. Get the code into WSL

Keep the code inside the WSL file system (`~/code`), not under `/mnt/c`. Builds there are much faster.

```
mkdir -p ~/code && cd ~/code && unzip /mnt/c/Users/365-p/Downloads/vlt.zip
```

Change the path if the zip saved somewhere else.

## 3. Run it in WSL

```
cd ~/code/vlt && VLT_OWNER_NAME=Stuart cargo run
```

The first build downloads and compiles dependencies, which takes a few minutes. Later builds take seconds. When the log says `Vlt 0.1.0 is running`, open **http://localhost:8020** in your Windows browser. Press `Ctrl+C` to stop it.

It stores its test data in `~/code/vlt/dev-data`. Delete that folder any time to start fresh.

Run the tests:

```
cargo test
```

## 4. Deploy to the server

GitHub Actions builds the image on every push to `master` and publishes it as `ghcr.io/stuart0002222/vlt:latest` (linux/amd64). The server only pulls it, so nothing is compiled there. Check the **Actions** tab shows a green run before deploying.

**a. Create the data folders.** Check `id -u stuart` prints 1000 first. If not, use that number here and in `PUID`/`PGID`.

```
sudo mkdir -p /mnt/Vault/Vlt /appdata/vlt && sudo chown 1000:1000 /mnt/Vault/Vlt /appdata/vlt
```

**b. Log the server in to GHCR (once).** The repo is private, so the image is too. Create a GitHub classic personal access token with only the `read:packages` scope, then run this as the user Dockge's Docker runs as (usually root):

```
sudo docker login ghcr.io -u stuart0002222
```

Paste the token when it asks for a password.

**c. Create the stack in Dockge.** Click **+ Compose**, name it `vlt`, paste `compose.yaml` into the compose box and `.env.example` into the `.env` box, then **Deploy**.

**d. Check it's healthy:**

```
docker ps --filter name=vlt --format "{{.Names}}: {{.Status}}" && docker logs vlt --tail 5
```

It should say `(healthy)` and `Vlt 0.1.0 is running`. Open **http://192.168.0.67:8020**.

**e. NPM proxy host:** `vlt.spaghetservo.uk` → `http://192.168.0.67:8020`. Keep it on AdGuard and Tailscale only. Never add it to the Cloudflare tunnel.

### Updating later

Push to `master`, wait for the Actions run to go green, then press **Update** on the `vlt` stack in Dockge. Your `.env` and data are left alone.

## Container hardening

- The runtime image is distroless: the binary only, no shell or package manager (about 14 MB).
- It runs as `PUID:PGID` with a read-only root filesystem, all capabilities dropped and `no-new-privileges`.
- The health check is `vlt healthcheck`, built into the binary.
- Pages send a strict Content Security Policy, `X-Frame-Options: DENY`, `nosniff` and `no-referrer`.

## Fonts

Inter and JetBrains Mono are bundled under the SIL Open Font License 1.1. See `static/FONTS-LICENSE.txt`.
