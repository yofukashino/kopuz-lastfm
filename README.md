# kopuz-lastfm 

Kopuz plugin which adds support for scrobbling to last.fm (again).
This feature was removed from the app due to api restrictions. 

API Keys are not provided and users shall get it themselves, refer to setup instructions below.

## Setup

- Get API key and shared secret from https://www.last.fm/api/account/create. 
- Set a password for account if it doesn't exist already.
- Under Connectivity enter API key, shared secret, username and password. Accounts without a last.fm password cannot use this.

## Building

```
rustup target add wasm32-wasip2
make bundle
```

This makes a dist folder with the required `plugin.wasm` and `kopuz-plugin.toml`
You can copy the contents of dist to `.../plugins/kopuz-lastfm` and kopuz would pick it up. 

### Plugin locations

- `~/.var/app/moe.kopuz.kopuz/config/kopuz/plugins`
- `~/.config/kopuz/plugins/`
- And if it's not linux so I don't know. 