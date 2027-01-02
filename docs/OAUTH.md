---
title: "Sign-in with Google"
created: 2026-05-13
updated: 2027-01-02
---

# Sign-in with Google

With this, people sign in to rtailscale with their Google account instead of sharing one
password. If only you use rtailscale, on one computer, you don't need it: use
`rtailscale mcp`.

## Set it up

1. Give rtailscale an `https://` address through a reverse proxy, such as
   `https://ts.example.com`.
2. Create an OAuth client at Google, of the type "Web application". Register exactly the
   return address that rtailscale uses: your address followed by `/auth/google/callback`.
3. Set these as environment variables or in `~/.tailscale-mcp/.env`:

   ```bash
   TAILSCALE_MCP_AUTH_MODE=oauth
   TAILSCALE_MCP_PUBLIC_URL=https://ts.example.com
   TAILSCALE_MCP_GOOGLE_CLIENT_ID=...
   TAILSCALE_MCP_GOOGLE_CLIENT_SECRET=...
   TAILSCALE_MCP_AUTH_ADMIN_EMAIL=admin@example.com
   TAILSCALE_MCP_TOKEN_ENCRYPTION_KEY=...
   ```

   Make the last one with `openssl rand -hex 32`. Store it with your secrets and don't
   change it later.
4. Choose where sign-ins are kept. The defaults are right for Docker. Anywhere else, set
   paths you can write to:

   ```bash
   TAILSCALE_MCP_AUTH_SQLITE_PATH=/home/you/.tailscale-mcp/auth.db
   TAILSCALE_MCP_AUTH_KEY_PATH=/home/you/.tailscale-mcp/auth-jwt.pem
   ```

   Keep both files when you update, or everyone has to sign in again.
5. Start `rtailscale serve` and connect a test app before you rely on it.

All but the encryption key can also go in `config.toml`, under `[mcp.auth]`.
[Settings](CONFIG.md#sign-in-with-google) lists every value and its default.

## Who gets in

- The Google account in `TAILSCALE_MCP_AUTH_ADMIN_EMAIL` may sign in.
- `TAILSCALE_MCP_TOKEN` stops working when sign-in is on. To allow both, set
  `disable_static_token_with_oauth = false` under `[mcp.auth]` in `config.toml`.
- Looking needs the permission `tailscale:read`. The tools that change your network need
  `tailscale:admin`, and they only work if you also turned changes on.
- `TAILSCALE_MCP_HOST=127.0.0.1` and `TAILSCALE_MCP_NO_AUTH=true` turn sign-in off.

## Addresses

Apps find the sign-in pages by themselves. rtailscale describes them at the standard
addresses, and also under `/mcp`:

```text
/mcp/.well-known/oauth-authorization-server
/mcp/.well-known/openid-configuration
/mcp/.well-known/oauth-protected-resource
```

The address your app connects to is your public address followed by `/mcp`.

The sign-in itself comes from the `labby-auth` library, at a fixed version. It has more
settings. They all start with `TAILSCALE_MCP_` too.
