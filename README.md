# iloader-next

A combined web and desktop app for sideloading iOS apps. The next generation of iloader. Track progress on [trello](https://trello.com/b/hAe1LHTj/iloader).

## Architecture

To make maintainability easier (though it may actually make it harder...) this repo is a single codebase that serves both the web and desktop versions of the app.

Layout:

```
- frontend
  - src # React frontend code, shared between both apps
    - lib/client.ts # Definitions for what an iloader backend needs to be able to do
    - lib/tauriClient.ts, lib/wasmClient.ts # Bridge from web frontend to the respective apps' backends.
  - src-tauri # Tauri desktop app code, exposes tauri commands for iloader-core
- rust
  - iloader-core # Core rust code powering both apps
  - wasm # WASM bindings for iloader-core
- worker # Cloudflare worker to forward requests
```

All the sideloading logic is actually in a separate crate, [isideload](https://github.com/nab138/isideload). That crate can be used by any rust project, and is what powers both the web and desktop versions of iloader. The `iloader-core` crate is just a thin wrapper around `isideload` and `idevice` that provides some additional functionality and makes it easier to use in the context of iloader.

### Development

For your convenience, a `dev` script is available to handle compiling the wasm, running the Tauri desktop app, and starting the web server. It will watch for changes and automatically rebuild as needed. It's very janky though.

This guide assumes you have [bun](https://bun.sh) and [rust](https://rust-lang.org/learn/get-started/) installed. On windows, you will also need [llvm](https://github.com/llvm/llvm-project/releases) installed (the version from the visual studio installer is NOT sufficient).

Clone Repository:

```
git clone --recurse-submodules https://github.com/nab138/iloader-next.git
```

Install dependencies:

```
bun i && cd frontend && bun i && cd ..
```

Install wasm-pack:

```
cargo install wasm-pack
```

Start dev server:

```
RUSTFLAGS="--cfg=web_sys_unstable_apis" bun dev
```

Alternatively, to run just the tauri app: `bun dev:runtauri` or just the web app: `RUSTFLAGS="--cfg=web_sys_unstable_apis" bun dev:runweb`

You can also add the rustflags to your global cargo config to avoid having to specify it manually.

## Credits

- Icon made by [Transistor](https://github.com/transistor-exe)
- [Sideloader](https://github.com/Dadoum/Sideloader) was used as a reference for how apple private developer endpoints work
- [nythepegasus](https://github.com/nythepegasus) provided guidance on apple's API's and other technical details, provided [PyDunk](https://github.com/nythepegasus/PyDunk) as a reference implementation for GrandSlam
- [jkcoxson](https://github.com/jkcoxson) offered a lot of advice and help during this project, and created:
  - [idevice](https://github.com/jkcoxson/idevice) which is used to communicate with the device
  - [netmuxd](https://github.com/jkcoxson/netmuxd) which allows the browser to communicate with the device over usb, and
  - [idevice_pair](https://github.com/jkcoxson/idevice_pair) which is used for pairing file management
- [apple-codesign-quick](https://github.com/Dadoum/apple-codesign-quick) by [Dadoum](https://github.com/Dadoum) for codesigning and entitlements
- [Impactor](https://github.com/claration/Impactor) by [claration](https://github.com/claration) was used as a reference for some cryptography operations (converting certs to p12, etc.).
- App made with [tauri](https://tauri.app)

**AI Usage** - iloader-next was developed primarily by hand. I used GitHub copilot's in-line suggestions in a limited capacity and occasionally used the chat feature. I did not make use of any agentic or autonomous AI systems or tools like claude code or similar and have no plans to adopt these. Please refer to the [contribution policy](./CONTRIBUTING.md) for my opinion on these

## License

Copyright (C) 2026 nab138

The source code of this repository is licensed under the AGPL License. See the [LICENSE](/LICENSE) file for the full text.

Branding, logos, media assets, and the name “iloader” are not licensed under AGPL and are subject to separate restrictions. See [LICENSE-BRANDING](/LICENSE-BRANDING) for full details.
