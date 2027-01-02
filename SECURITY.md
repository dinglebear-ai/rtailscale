# Security

Found a security problem? Report it in private through
[GitHub Security Advisories](https://github.com/dinglebear-ai/rtailscale/security/advisories/new).

We most want to hear about these:

- Someone can get Tailscale API keys, auth keys, sign-in details or passwords.
- Someone can use the server without the password or permission it asks for.
- A device can be removed, or something else changed for good, without a confirmation.
- Input can smuggle in a command, address, header, network, device ID or request.
- The command line or a tool can get around the checks in `TailscaleService`.
- A release, installer, npm package, plugin or registry entry can contain something that
  wasn't checked.

Don't open a public issue that contains real keys or passwords, or that shows how to
steal them, get past a permission check or publish something unchecked.
