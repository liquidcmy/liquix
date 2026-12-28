# LIQUID

LIQUID is a Windows desktop application foundation for per-application network policies and gaming connectivity diagnostics.

## Current implementation

- Tauri 2 + Rust desktop shell
- Vite-powered vanilla JavaScript interface
- Dark glass UI with LIQUID cyan accent (#19A7CE)
- Native runtime health reporting
- Local persistence for per-app DNS provider preferences
- Honest connection state: traffic routing is not implemented yet, so Connect reports that the routing core is unavailable instead of simulating a tunnel

## Requirements

- Windows 10/11
- Node.js 20+
- Rust stable toolchain
- Tauri 2 Windows prerequisites (Microsoft C++ Build Tools and WebView2)

## Development

    cd apps/desktop
    npm install
    npm run tauri:dev

## Production build

    npm run tauri:build

Installer output is generated under src-tauri/target/release/bundle/.

## Current limitations

No Windows network service, WFP traffic interception, DNS proxy, traffic-forwarding Edge server, central authentication/subscriptions, or real FPS optimizer exists yet. DNS preferences are stored locally only and are not applied to Windows or game traffic. No ping, packet-loss, route-quality, or connection-success values are fabricated.

See docs/ROADMAP.md for the implementation sequence.
